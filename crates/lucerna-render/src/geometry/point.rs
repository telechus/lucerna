// SPDX-License-Identifier: GPL-3.0-or-later

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::{Aabb, Ray, Shape, SurfacePoint};

#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Point {}

impl Shape for Point {
    #[inline]
    fn intersect(&self, _ray: &Ray) -> Option<SurfacePoint> {
        None
    }

    #[inline]
    fn bounds(&self) -> Option<Aabb> {
        Some(Aabb {
            min: Vec3::ZERO,
            max: Vec3::ZERO,
        })
    }
}
