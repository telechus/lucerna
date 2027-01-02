// SPDX-License-Identifier: GPL-3.0-or-later

//! Pluggable light/emitter abstraction mirroring `Bsdf<S>`.

use glam::{Vec2, Vec3};
use lucerna_math::Spectrum;

/// Sampled direct-lighting contribution toward a shading point.
#[derive(Copy, Clone, Debug)]
pub struct LightSample<S: Spectrum> {
    /// Unit direction from the shading point toward the light.
    pub wi: Vec3,
    /// Incoming radiance (already attenuated by `1/r^2` for point lights).
    pub li: S,
    /// Distance to the light for shadow rays (`f32::INFINITY` for directional/infinite lights).
    pub distance: f32,
    /// Sampling PDF (`1.0` for delta lights).
    pub pdf: f32,
    /// True for Dirac delta lights (point, directional) that cannot be hit by BSDF rays.
    pub is_delta: bool,
}

/// Pluggable light source interface.
///
/// Mirrors `Bsdf<S>`:
/// - Deterministic delta lights (point, directional) return `Some(...)` from `sample_li`
///   regardless of `u`.
/// - Area / infinite lights (added later for Milestone 4) importance-sample using `u`.
pub trait Light<S: Spectrum>: Send + Sync {
    /// True if this light is a Dirac delta source (zero solid angle).
    fn is_delta(&self) -> bool {
        false
    }

    /// Samples incoming radiance toward `origin` given uniform `u` in `[0, 1)^2`.
    fn sample_li(&self, origin: Vec3, u: Vec2) -> Option<LightSample<S>>;
}

/// Isotropic point light with inverse-square falloff.
#[derive(Copy, Clone, Debug)]
pub struct PointLight<S: Spectrum> {
    pub position: Vec3,
    pub intensity: S,
}

impl<S: Spectrum> Light<S> for PointLight<S> {
    #[inline]
    fn is_delta(&self) -> bool {
        true
    }

    #[inline]
    fn sample_li(&self, origin: Vec3, _u: Vec2) -> Option<LightSample<S>> {
        let to_light = self.position - origin;
        let dist_sq = to_light.length_squared();
        if dist_sq <= 1e-12 {
            return None;
        }
        let distance = dist_sq.sqrt();
        Some(LightSample {
            wi: to_light / distance,
            li: self.intensity * (1.0 / dist_sq),
            distance,
            pdf: 1.0,
            is_delta: true,
        })
    }
}

/// Infinite directional light (e.g., distant sun).
#[derive(Copy, Clone, Debug)]
pub struct DirectionalLight<S: Spectrum> {
    /// Unit direction *toward* the light source.
    pub direction: Vec3,
    pub irradiance: S,
}

impl<S: Spectrum> Light<S> for DirectionalLight<S> {
    #[inline]
    fn is_delta(&self) -> bool {
        true
    }

    #[inline]
    fn sample_li(&self, _origin: Vec3, _u: Vec2) -> Option<LightSample<S>> {
        Some(LightSample {
            wi: self.direction,
            li: self.irradiance,
            distance: f32::INFINITY,
            pdf: 1.0,
            is_delta: true,
        })
    }
}

/// Uniform container over scene lights, mirroring `RenderSnapshot::materials`.
#[derive(Default)]
pub struct EmittanceSampler<S: Spectrum> {
    pub lights: Vec<Box<dyn Light<S>>>,
}

impl<S: Spectrum> EmittanceSampler<S> {
    pub fn new(lights: Vec<Box<dyn Light<S>>>) -> Self {
        Self { lights }
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.lights.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.lights.is_empty()
    }
}
