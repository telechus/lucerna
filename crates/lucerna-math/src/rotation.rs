// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-math/src/rotation.rs

use crate::translation::Translation;
use nalgebra::{Quaternion, RealField, UnitQuaternion, Vector3};
use serde::{Deserialize, Deserializer, Serialize, de::Error as DeError};

/// Pure orientation component `R` represented as a unit quaternion.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Rotation<T: RealField + Copy> {
    pub quat: UnitQuaternion<T>,
}

impl<T: RealField + Copy> Default for Rotation<T> {
    fn default() -> Self {
        Self::identity()
    }
}

impl<T: RealField + Copy> Rotation<T> {
    pub fn identity() -> Self {
        Self {
            quat: UnitQuaternion::identity(),
        }
    }

    /// Shortest-arc rotation aligning direction `from` with `to` (handles anti-parallel axes).
    pub fn from_to(from: Vector3<T>, to: Vector3<T>) -> Self {
        let quat = UnitQuaternion::rotation_between(&from, &to).unwrap_or_else(|| {
            let u = from.normalize();
            let ax = u.x.abs();
            let ay = u.y.abs();
            let az = u.z.abs();
            let axis = if ax <= ay && ax <= az {
                Vector3::x_axis()
            } else if ay <= az {
                Vector3::y_axis()
            } else {
                Vector3::z_axis()
            };
            let ortho = nalgebra::Unit::new_normalize(axis.cross(&u));
            UnitQuaternion::from_axis_angle(&ortho, T::pi())
        });
        Self { quat }
    }

    pub fn inverse(&self) -> Self {
        Self {
            quat: self.quat.inverse(),
        }
    }

    pub fn transform_dir(&self, v: Vector3<T>) -> Vector3<T> {
        self.quat * v
    }

    /// Mathematical composition: `other` applies first, then `self` (`self * other`).
    pub fn compose(&self, other: &Self) -> Self {
        Self {
            quat: self.quat * other.quat,
        }
    }

    /// Commutes `Translation` past `Rotation`: `R * T = T' * R` where `T' = R(T)`.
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
enum RotationRepr<T> {
    AxisAngleDeg {
        axis: [T; 3],
        angle_deg: T,
    },
    AxisAngleRad {
        axis: [T; 3],
        angle_rad: T,
    },
    Quaternion {
        /// `[x, y, z, w]` scalar-last convention
        quat: [T; 4],
    },
}

impl<'de, T: RealField + Copy + Deserialize<'de>> Deserialize<'de> for Rotation<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let repr = RotationRepr::<T>::deserialize(deserializer)?;
        let eps = T::from_f64(1e-12).unwrap();

        match repr {
            RotationRepr::AxisAngleDeg { axis, angle_deg } => {
                let v = Vector3::new(axis[0], axis[1], axis[2]);
                let norm = v.norm();
                if norm <= eps {
                    return Err(D::Error::custom("rotation axis cannot be the zero vector"));
                }
                let unit_axis = nalgebra::Unit::new_unchecked(v / norm);
                let rad = angle_deg * (T::pi() / T::from_f64(180.0).unwrap());
                Ok(Self {
                    quat: UnitQuaternion::from_axis_angle(&unit_axis, rad),
                })
            }
            RotationRepr::AxisAngleRad { axis, angle_rad } => {
                let v = Vector3::new(axis[0], axis[1], axis[2]);
                let norm = v.norm();
                if norm <= eps {
                    return Err(D::Error::custom("rotation axis cannot be the zero vector"));
                }
                let unit_axis = nalgebra::Unit::new_unchecked(v / norm);
                Ok(Self {
                    quat: UnitQuaternion::from_axis_angle(&unit_axis, angle_rad),
                })
            }
            RotationRepr::Quaternion { quat } => {
                let q = Quaternion::new(quat[3], quat[0], quat[1], quat[2]);
                let norm = q.norm();
                if norm <= eps {
                    return Err(D::Error::custom(
                        "rotation quaternion cannot have zero norm",
                    ));
                }
                Ok(Self {
                    quat: UnitQuaternion::new_unchecked(q / norm),
                })
            }
        }
    }
}
