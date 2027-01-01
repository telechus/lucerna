// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/geometry/sphere.rs

use super::{Aabb, Ray, Shape, SurfacePoint, SurfaceSample};
use core::f32::consts::{PI, TAU};
use glam::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

fn default_radius() -> f32 {
    1.0
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sphere {
    #[serde(default = "default_radius")]
    pub radius: f32,
}

impl Default for Sphere {
    fn default() -> Self {
        Self { radius: 1.0 }
    }
}

impl Sphere {
    #[inline]
    fn surface_point_from_normal(&self, t: f32, position: Vec3, normal: Vec3) -> SurfacePoint {
        let phi = normal.z.atan2(normal.x).rem_euclid(TAU);
        let theta = normal.y.clamp(-1.0, 1.0).acos();
        let uv = Vec2::new(phi / TAU, 1.0 - theta / PI);

        let sin_theta = theta.sin();
        let cos_theta = normal.y.clamp(-1.0, 1.0);
        let (sin_phi, cos_phi) = phi.sin_cos();

        let dp_du = Vec3::new(
            -TAU * self.radius * sin_theta * sin_phi,
            0.0,
            TAU * self.radius * sin_theta * cos_phi,
        );
        let dp_dv = Vec3::new(
            -PI * self.radius * cos_theta * cos_phi,
            PI * self.radius * sin_theta,
            -PI * self.radius * cos_theta * sin_phi,
        );

        SurfacePoint {
            t,
            position,
            normal,
            uv,
            dp_du,
            dp_dv,
            face_id: 0,
        }
    }
}

impl Shape for Sphere {
    fn intersect(&self, ray: &Ray) -> Option<SurfacePoint> {
        let a = ray.direction.length_squared();
        if a <= 0.0 {
            return None;
        }
        let half_b = ray.origin.dot(ray.direction);
        let c = ray.origin.length_squared() - self.radius * self.radius;

        let disc = half_b * half_b - a * c;
        if disc < 0.0 {
            return None;
        }

        let sqrt_disc = disc.sqrt();
        let inv_a = 1.0 / a;

        let mut t = (-half_b - sqrt_disc) * inv_a;
        if t < ray.t_min || t > ray.t_max {
            t = (-half_b + sqrt_disc) * inv_a;
            if t < ray.t_min || t > ray.t_max {
                return None;
            }
        }

        let position = ray.at(t);
        let normal = if self.radius > 0.0 {
            position / self.radius
        } else {
            Vec3::Y
        };

        Some(self.surface_point_from_normal(t, position, normal))
    }

    #[inline]
    fn bounds(&self) -> Option<Aabb> {
        let r = self.radius.abs();
        Some(Aabb {
            min: Vec3::splat(-r),
            max: Vec3::splat(r),
        })
    }

    #[inline]
    fn area(&self) -> f32 {
        2.0 * TAU * self.radius * self.radius
    }

    #[inline]
    fn sample_surface(&self, u: Vec2) -> Option<SurfaceSample> {
        let area = self.area();
        if area <= 0.0 {
            return None;
        }

        let y = 1.0 - 2.0 * u.x;
        let r_xz = (1.0 - y * y).max(0.0).sqrt();
        let phi = TAU * u.y;
        let (sin_phi, cos_phi) = phi.sin_cos();

        let normal = Vec3::new(r_xz * cos_phi, y, r_xz * sin_phi);
        let position = normal * self.radius;

        Some(SurfaceSample {
            point: self.surface_point_from_normal(0.0, position, normal),
            pdf_area: 1.0 / area,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_front_and_interior_hits() {
        let s = Sphere { radius: 1.0 };
        let ray = Ray {
            origin: Vec3::new(0.0, 0.0, 5.0),
            direction: Vec3::new(0.0, 0.0, -1.0),
            t_min: 1e-4,
            t_max: 100.0,
        };
        let hit = s.intersect(&ray).expect("expected sphere hit");
        assert!((hit.t - 4.0).abs() < 1e-5);
        assert!((hit.normal - Vec3::Z).length() < 1e-5);

        let inner_ray = Ray {
            origin: Vec3::ZERO,
            direction: Vec3::X,
            t_min: 1e-4,
            t_max: 100.0,
        };
        let inner_hit = s.intersect(&inner_ray).expect("expected exit hit");
        assert!((inner_hit.t - 1.0).abs() < 1e-5);
        assert!((inner_hit.normal - Vec3::X).length() < 1e-5);
    }

    #[test]
    fn sphere_surface_sample_lies_on_radius() {
        let s = Sphere { radius: 2.5 };
        let sample = s
            .sample_surface(Vec2::new(0.25, 0.75))
            .expect("valid sample");
        assert!((sample.point.position.length() - 2.5).abs() < 1e-5);
        assert!((sample.point.normal.length() - 1.0).abs() < 1e-5);
        assert!((sample.pdf_area - 1.0 / (4.0 * PI * 6.25)).abs() < 1e-6);
    }
}
