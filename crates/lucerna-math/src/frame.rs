// SPDX-License-Identifier: GPL-3.0-or-later

use crate::rotation::Rotation;
use crate::stretch::Stretch;
use crate::translation::Translation;
use nalgebra::{Matrix4, Point3, RealField, Vector3};
use serde::{Deserialize, Serialize};

/// Canonical polar affine transformation `Frame = Translation ∘ Rotation ∘ Stretch`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frame<T: RealField + Copy> {
    pub position: Translation<T>,
    pub orientation: Rotation<T>,
    pub stretch: Stretch<T>,
}

impl<T: RealField + Copy> Default for Frame<T> {
    fn default() -> Self {
        Self::identity()
    }
}

impl<T: RealField + Copy> Frame<T> {
    pub fn identity() -> Self {
        Self {
            position: Translation::identity(),
            orientation: Rotation::identity(),
            stretch: Stretch::identity(),
        }
    }

    /// Folds `other` outside `self` (`other ∘ self`).
    pub fn fold_stretch(&self, other: &Stretch<T>) -> Self {
        let (p, s1) = other.swap_translation(self.position);
        let (o, s2) = s1.swap_rotation(self.orientation);
        let stretch_comp = s2.compose(&self.stretch);
        Self {
            position: p,
            orientation: o.compose(&stretch_comp.orientation),
            stretch: stretch_comp.stretch,
        }
    }

    pub fn fold_rotation(&self, other: &Rotation<T>) -> Self {
        let (p, r) = other.swap_translation(self.position);
        Self {
            position: p,
            orientation: r.compose(&self.orientation),
            stretch: self.stretch,
        }
    }

    pub fn fold_translation(&self, other: &Translation<T>) -> Self {
        Self {
            position: other.compose(&self.position),
            orientation: self.orientation,
            stretch: self.stretch,
        }
    }

    /// Mathematical composition: `other` applies first, then `self` (`self ∘ other`).
    pub fn compose(&self, other: &Self) -> Self {
        other
            .fold_stretch(&self.stretch)
            .fold_rotation(&self.orientation)
            .fold_translation(&self.position)
    }

    /// Pipeline chaining: `self` applies first, then `other` (`other ∘ self`).
    pub fn and_then(&self, other: &Self) -> Self {
        other.compose(self)
    }

    /// Algebraic inverse: `(P ∘ O ∘ S)^-1 = S^-1 ∘ O^-1 ∘ P^-1`.
    pub fn inverse(&self) -> Self {
        Self::identity()
            .fold_translation(&self.position.inverse())
            .fold_rotation(&self.orientation.inverse())
            .fold_stretch(&self.stretch.inverse())
    }

    pub fn transform_point(&self, p: Point3<T>) -> Point3<T> {
        let s = self.stretch.transform_dir(p.coords);
        let r = self.orientation.transform_dir(s);
        Point3::from(r + self.position.offset)
    }

    pub fn transform_dir(&self, v: Vector3<T>) -> Vector3<T> {
        self.orientation
            .transform_dir(self.stretch.transform_dir(v))
    }

    /// Transforms a surface normal algebraically (`O * S^-1 * n`) without matrix inversion.
    pub fn transform_normal(&self, n: Vector3<T>) -> Vector3<T> {
        self.orientation
            .transform_dir(self.stretch.inverse().transform_dir(n))
            .normalize()
    }

    pub fn to_matrix(&self) -> Matrix4<T> {
        let c0 = self.transform_dir(Vector3::x());
        let c1 = self.transform_dir(Vector3::y());
        let c2 = self.transform_dir(Vector3::z());
        let p = self.position.offset;

        Matrix4::new(
            c0.x,
            c1.x,
            c2.x,
            p.x,
            c0.y,
            c1.y,
            c2.y,
            p.y,
            c0.z,
            c1.z,
            c2.z,
            p.z,
            T::zero(),
            T::zero(),
            T::zero(),
            T::one(),
        )
    }

    /// Interpolates position/stretch linearly and orientation via shortest-arc quaternion SLERP.
    pub fn lerp_slerp(&self, other: &Self, t: T) -> Self {
        let one_minus_t = T::one() - t;
        let stretch_rot = self
            .stretch
            .rotation
            .quat
            .slerp(&other.stretch.rotation.quat, t);
        Self {
            position: Translation {
                offset: self.position.offset * one_minus_t + other.position.offset * t,
            },
            orientation: Rotation {
                quat: self.orientation.quat.slerp(&other.orientation.quat, t),
            },
            stretch: Stretch {
                scale: self.stretch.scale * one_minus_t + other.stretch.scale * t,
                rotation: Rotation { quat: stretch_rot },
            },
        }
    }
}
