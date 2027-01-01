// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-math/src/stretch.rs

use crate::frame::Frame;
use crate::rotation::Rotation;
use crate::solver3x3;
use crate::translation::Translation;
use nalgebra::{Matrix3, RealField, Vector3};
use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};

/// Symmetric positive-definite stretch component `S = U * diag(scale) * U^T`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Stretch<T: RealField + Copy> {
    pub scale: Vector3<T>,
    pub rotation: Rotation<T>,
}

impl<T: RealField + Copy> Default for Stretch<T> {
    fn default() -> Self {
        Self::identity()
    }
}

impl<T: RealField + Copy> Stretch<T> {
    pub fn identity() -> Self {
        Self {
            scale: Vector3::new(T::one(), T::one(), T::one()),
            rotation: Rotation::identity(),
        }
    }

    pub fn new(sx: T, sy: T, sz: T) -> Self {
        Self {
            scale: Vector3::new(sx, sy, sz),
            rotation: Rotation::identity(),
        }
    }

    /// Extracts `Stretch` from a symmetric positive-definite 3x3 matrix via polar decomposition.
    pub fn from_symmetric_matrix(m: &Matrix3<T>) -> Self {
        let (_, stretch) = solver3x3::polar_decompose(m);
        stretch
    }

    /// Constructs a volume-preserving symmetric pure shear (`det(S) = 1`) from off-diagonal
    /// shear parameters `(xy, xz, yz)`. Returns `None` if the shear exceeds positive-definite bounds.
    pub fn from_pure_shear(xy: T, xz: T, yz: T) -> Option<Self> {
        let one = T::one();
        let eps = T::from_f64(1e-9).unwrap();
        let m = Matrix3::new(one, xy, xz, xy, one, yz, xz, yz, one);

        // Sylvester's criterion for positive definiteness
        let d2 = one - xy * xy;
        let det = m.determinant();
        if d2 <= eps || det <= eps {
            return None;
        }

        // Normalize by det^(-1/3) so det(S) == 1 (volume-preserving)
        let third = one / T::from_f64(3.0).unwrap();
        let norm_factor = one / det.powf(third);
        let vol_preserving = m * norm_factor;

        Some(Self::from_symmetric_matrix(&vol_preserving))
    }

    /// Constructs a volume-preserving simple shear `H = I + k * (dir * normal^T)` where `dir ⊥ normal`.
    /// Because simple shear is asymmetric, polar decomposition yields both `Rotation` and `Stretch` (`Frame`).
    pub fn from_simple_shear(dir: Vector3<T>, normal: Vector3<T>, amount: T) -> Option<Frame<T>> {
        let eps = T::from_f64(1e-9).unwrap();
        let d_norm = dir.norm();
        let n_norm = normal.norm();
        if d_norm <= eps || n_norm <= eps {
            return None;
        }
        let d = dir / d_norm;
        let n = normal / n_norm;

        // Require orthogonality so det(I + k * d * n^T) == 1
        if d.dot(&n).abs() > eps {
            return None;
        }

        let h = Matrix3::identity() + (d * n.transpose()) * amount;
        let (orientation, stretch) = solver3x3::polar_decompose(&h);
        Some(Frame {
            position: Translation::identity(),
            orientation,
            stretch,
        })
    }

    pub fn inverse(&self) -> Self {
        Self {
            scale: Vector3::new(
                T::one() / self.scale.x,
                T::one() / self.scale.y,
                T::one() / self.scale.z,
            ),
            rotation: self.rotation,
        }
    }

    pub fn transform_dir(&self, v: Vector3<T>) -> Vector3<T> {
        let local = self.rotation.inverse().transform_dir(v);
        let scaled = Vector3::new(
            local.x * self.scale.x,
            local.y * self.scale.y,
            local.z * self.scale.z,
        );
        self.rotation.transform_dir(scaled)
    }

    /// Mathematical composition: `other` applies first, then `self` (`self * other`).
    /// Promotes to `Frame` because two non-coaxial stretches generate a residual rotation.
    pub fn compose(&self, other: &Self) -> Frame<T> {
        if self.rotation == other.rotation {
            Frame {
                position: Translation::identity(),
                orientation: Rotation::identity(),
                stretch: Stretch {
                    scale: Vector3::new(
                        self.scale.x * other.scale.x,
                        self.scale.y * other.scale.y,
                        self.scale.z * other.scale.z,
                    ),
                    rotation: self.rotation,
                },
            }
        } else {
            let c0 = self.transform_dir(other.transform_dir(Vector3::x()));
            let c1 = self.transform_dir(other.transform_dir(Vector3::y()));
            let c2 = self.transform_dir(other.transform_dir(Vector3::z()));
            let m = Matrix3::from_columns(&[c0, c1, c2]);

            let (orientation, stretch) = solver3x3::polar_decompose(&m);
            Frame {
                position: Translation::identity(),
                orientation,
                stretch,
            }
        }
    }

    /// Commutes `Rotation` past `Stretch`: `S * R = R * S'`.
    pub fn swap_rotation(&self, r: Rotation<T>) -> (Rotation<T>, Self) {
        let new_rot = Rotation {
            quat: r.quat.inverse() * self.rotation.quat,
        };
        (
            r,
            Self {
                scale: self.scale,
                rotation: new_rot,
            },
        )
    }

    /// Commutes `Translation` past `Stretch`: `S * T = T' * S` where `T' = S(T)`.
    pub fn swap_translation(&self, t: Translation<T>) -> (Translation<T>, Self) {
        (
            Translation {
                offset: self.transform_dir(t.offset),
            },
            *self,
        )
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StretchRepr<T> {
    Uniform(T),
    Scale {
        scale: [T; 3],
    },
    Diagonal([T; 3]),
    PureShear {
        /// Off-diagonal symmetric shear parameters `[xy, xz, yz]` (volume-preserving)
        shear: [T; 3],
    },
    SymmetricMatrix {
        /// Row-major 3x3 symmetric positive-definite matrix
        matrix: [T; 9],
    },
}

impl<'de, T: RealField + Copy + Deserialize<'de>> Deserialize<'de> for Stretch<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let repr = StretchRepr::<T>::deserialize(deserializer)?;
        let eps = T::from_f64(1e-9).unwrap();

        match repr {
            StretchRepr::Uniform(s) => {
                if s <= eps {
                    return Err(D::Error::custom(
                        "uniform stretch factor must be strictly positive",
                    ));
                }
                Ok(Self::new(s, s, s))
            }
            StretchRepr::Scale { scale } | StretchRepr::Diagonal(scale) => {
                if scale[0] <= eps || scale[1] <= eps || scale[2] <= eps {
                    return Err(D::Error::custom(
                        "stretch scale components must be strictly positive",
                    ));
                }
                Ok(Self::new(scale[0], scale[1], scale[2]))
            }
            StretchRepr::PureShear { shear } => Self::from_pure_shear(shear[0], shear[1], shear[2])
                .ok_or_else(|| {
                    D::Error::custom("pure shear parameters violate positive-definiteness")
                }),
            StretchRepr::SymmetricMatrix { matrix: m } => {
                let mat = Matrix3::new(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]);

                // 1. Verify symmetry: M == M^T
                let sym_err = (mat[(0, 1)] - mat[(1, 0)]).abs()
                    + (mat[(0, 2)] - mat[(2, 0)]).abs()
                    + (mat[(1, 2)] - mat[(2, 1)]).abs();
                if sym_err > eps {
                    return Err(D::Error::custom(
                        "stretch matrix must be symmetric (S = S^T)",
                    ));
                }

                // 2. Verify positive definiteness via Sylvester's criterion
                let d1 = mat[(0, 0)];
                let d2 = mat[(0, 0)] * mat[(1, 1)] - mat[(0, 1)] * mat[(1, 0)];
                let d3 = mat.determinant();

                if d1 <= eps || d2 <= eps || d3 <= eps {
                    return Err(D::Error::custom(
                        "stretch matrix must be symmetric positive-definite (all eigenvalues > 0)",
                    ));
                }

                Ok(Self::from_symmetric_matrix(&mat))
            }
        }
    }
}
