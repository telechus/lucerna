// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/geometry/mod.rs

pub mod aabb;
pub mod plane;
pub mod point;
pub mod ray;
pub mod sphere;
pub mod surface_point;
pub mod shape;

pub use aabb::Aabb;
pub use plane::Plane;
pub use point::Point;
pub use ray::Ray;
pub use shape::{Shape, ShapeDef, SurfaceSample};
pub use sphere::Sphere;
pub use surface_point::SurfacePoint;
