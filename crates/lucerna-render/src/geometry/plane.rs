// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/geometry/plane.rs

use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

use super::{Aabb, Ray, Shape, SurfacePoint};

#[derive(Copy, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plane {}

impl Shape for Plane {
    #[inline]
    fn intersect(&self, ray: &Ray) -> Option<SurfacePoint> {
        const EPS: f32 = 1e-7;
        if ray.direction.y.abs() < EPS {
            return None;
        }

        let t = -ray.origin.y / ray.direction.y;
        if t < ray.t_min || t > ray.t_max {
            return None;
        }

        let position = ray.at(t);
        Some(SurfacePoint {
            t,
            position,
            normal: Vec3::Y,
            uv: Vec2::new(position.x, position.z),
            dp_du: Vec3::X,
            dp_dv: Vec3::Z,
            face_id: 0,
        })
    }

    #[inline]
    fn bounds(&self) -> Option<Aabb> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_intersection_and_parallel_miss() {
        let p = Plane {};
        let ray = Ray {
            origin: Vec3::new(2.0, 3.0, -4.0),
            direction: Vec3::new(0.0, -1.0, 0.0),
            t_min: 1e-4,
            t_max: 100.0,
        };
        let hit = p.intersect(&ray).expect("expected plane hit");
        assert!((hit.t - 3.0).abs() < 1e-5);
        assert_eq!(hit.uv, Vec2::new(2.0, -4.0));

        let parallel = Ray {
            origin: Vec3::new(0.0, 1.0, 0.0),
            direction: Vec3::new(1.0, 0.0, 0.0),
            t_min: 1e-4,
            t_max: 100.0,
        };
        assert!(p.intersect(&parallel).is_none());
    }
}
