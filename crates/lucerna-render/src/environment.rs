// SPDX-License-Identifier: GPL-3.0-or-later

//! Miss-ray environment evaluation (solid background, sky gradient, future HDRI).

use glam::Vec3;
use lucerna_math::Spectrum;

/// Pluggable miss-ray environment evaluated when a ray exits the scene.
pub trait Environment<S: Spectrum>: Send + Sync {
    /// Returns incoming radiance along world-space unit direction `dir`.
    fn eval(&self, dir: Vec3) -> S;
}

/// Uniform constant background radiance.
#[derive(Copy, Clone, Debug)]
pub struct SolidEnvironment<S: Spectrum> {
    pub color: S,
}

impl<S: Spectrum> SolidEnvironment<S> {
    pub fn new(color: S) -> Self {
        Self { color }
    }
}

impl<S: Spectrum> Environment<S> for SolidEnvironment<S> {
    #[inline]
    fn eval(&self, _dir: Vec3) -> S {
        self.color
    }
}

/// Vertical sky gradient blending from `horizon` (y = 0) to `zenith` (y = +1).
#[derive(Copy, Clone, Debug)]
pub struct GradientEnvironment<S: Spectrum> {
    pub horizon: S,
    pub zenith: S,
}

impl<S: Spectrum> GradientEnvironment<S> {
    pub fn new(horizon: S, zenith: S) -> Self {
        Self { horizon, zenith }
    }
}

impl<S: Spectrum> Environment<S> for GradientEnvironment<S> {
    #[inline]
    fn eval(&self, dir: Vec3) -> S {
        let t = (0.5 * (dir.normalize().y + 1.0)).clamp(0.0, 1.0);
        self.horizon * (1.0 - t) + self.zenith * t
    }
}
