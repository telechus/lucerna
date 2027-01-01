// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/lib.rs
mod bsdf;
pub mod camera;
pub mod framebuffer;
pub mod geometry;
pub mod integrator;
pub mod material;
pub mod render_snapshot;
pub mod emittance;
pub mod sink;


pub use camera::{Camera, CameraRay, CameraSample, PinHoleCamera};
pub use emittance::{
  DirectionalLight, EmissiveInstance, EmittanceSampler, LightSample, PointLight,
};
pub use framebuffer::{AovChannel, Framebuffer};
pub use geometry::{Aabb, Plane, Point, Ray, Shape, ShapeDef, Sphere, SurfacePoint};
pub use integrator::{Integrator, PixelSampler, WhittedRenderer};
pub use material::{
  Bsdf, BsdfSample, BxdfFlags, Lambertian, LambertianDef, MaterialDef, Mirror, MirrorDef,
};
pub use render_snapshot::{Instance, RenderSnapshot, RenderTransform, WorldHit};
pub use sink::{
  ExrSink, OutputSink, PngSink, ResolvedSink, SinkError, SinkSpec, ToneMapper,
};
