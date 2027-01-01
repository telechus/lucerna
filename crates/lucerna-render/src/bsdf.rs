// SPDX-License-Identifier: GPL-3.0-or-later
// lucerna-render/src/bsdf.rs

use crate::geometry::SurfacePoint;
use glam::Vec2;
use lucerna_math::Spectrum;

bitflags::bitflags! {
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub struct BxdfFlags: u8 {
        const DIFFUSE      = 1 << 0;
        const GLOSSY       = 1 << 1;
        const SPECULAR     = 1 << 2;
        const REFLECTION   = 1 << 3;
        const TRANSMISSION = 1 << 4;
    }
}

#[derive(Copy, Clone, Debug)]
pub struct BsdfSample<S: Spectrum> {
    pub wi: glam::Vec3,
    pub f: S,
    pub pdf: f32,
    pub flags: BxdfFlags,
    pub eta: f32,
}

pub trait Bsdf<S: Spectrum>: Send + Sync {
    fn flags(&self) -> BxdfFlags;

    /// Evaluates continuous BSDF f(wo, wi) * |cos(theta_i)| for non-delta lobes.
    fn eval(&self, hit: &SurfacePoint, wo: glam::Vec3, wi: glam::Vec3) -> S;

    /// Evaluates discrete Dirac delta impulses (ideal mirror, ideal dielectric) for Whitted tracing.
    fn eval_delta(&self, _hit: &SurfacePoint, _wo: glam::Vec3) -> Option<BsdfSample<S>> {
        None
    }

    /// Importance-samples an incident direction wi given uniform random sample u in [0, 1)^2.
    fn sample(&self, _hit: &SurfacePoint, wo: glam::Vec3, u: Vec2) -> Option<BsdfSample<S>>;

    /// Evaluates directional PDF for Multiple Importance Sampling (MIS).
    fn pdf(&self, hit: &SurfacePoint, wo: glam::Vec3, wi: glam::Vec3) -> f32;
}
