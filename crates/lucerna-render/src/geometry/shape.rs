// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/geometry/shape.rs

use glam::Vec2;

use super::{Aabb, Plane, Point, Ray, Sphere, SurfacePoint};

#[derive(Copy, Clone, Debug)]
pub struct SurfaceSample {
    pub point: SurfacePoint,
    /// Probability density with respect to canonical local surface area (`1.0 / area`).
    pub pdf_area: f32,
}

pub trait Shape: Send + Sync {
    /// Local-space ray intersection test within `[ray.t_min, ray.t_max]`.
    fn intersect(&self, ray: &Ray) -> Option<SurfacePoint>;

    /// Fast boolean shadow-ray occlusion test.
    #[inline]
    fn occluded(&self, ray: &Ray) -> bool {
        self.intersect(ray).is_some()
    }

    /// Local-space axis-aligned bounding box. Returns `None` for unbounded shapes (e.g., `Plane`).
    fn bounds(&self) -> Option<Aabb>;

    /// Total surface area in canonical local space (`0.0` for unbounded or 0D shapes).
    #[inline]
    fn area(&self) -> f32 {
        0.0
    }

    /// Uniformly samples a point on the canonical local surface given `u` in `[0, 1)^2`.
    #[inline]
    fn sample_surface(&self, _u: Vec2) -> Option<SurfaceSample> {
        None
    }
}

macro_rules! define_shape_defs {
  ( $( $variant:ident ( $ty:ty ) ),* $(,)? ) => {
    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ShapeDef {
      $( $variant($ty), )*
    }

    impl From<ShapeDef> for Box<dyn Shape> {
      fn from(def: ShapeDef) -> Self {
        match def {
          $( ShapeDef::$variant(inner) => Box::new(inner), )*
        }
      }
    }
  };
}

define_shape_defs! {
  Sphere(Sphere),
  Plane(Plane),
  Point(Point),
}
