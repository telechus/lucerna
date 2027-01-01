// SPDX-License-Identifier: GPL-3.0-or-later

use nalgebra::{Point3, RealField, Vector3};
use serde::{Deserialize, Deserializer, Serialize};

/// Pure translation component `T`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
pub struct Translation<T: RealField + Copy> {
    pub offset: Vector3<T>,
}

impl<'de, T: RealField + Copy + Deserialize<'de>> Deserialize<'de> for Translation<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let [x, y, z] = <[T; 3]>::deserialize(deserializer)?;
        Ok(Self {
            offset: Vector3::new(x, y, z),
        })
    }
}

impl<T: RealField + Copy> Translation<T> {
    pub fn identity() -> Self {
        Self {
            offset: Vector3::zeros(),
        }
    }

    pub fn new(x: T, y: T, z: T) -> Self {
        Self {
            offset: Vector3::new(x, y, z),
        }
    }

    pub fn inverse(&self) -> Self {
        Self {
            offset: -self.offset,
        }
    }

    pub fn transform_point(&self, p: Point3<T>) -> Point3<T> {
        p + self.offset
    }

    pub fn compose(&self, other: &Self) -> Self {
        Self {
            offset: self.offset + other.offset,
        }
    }
}
