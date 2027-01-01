// SPDX-License-Identifier: GPL-3.0-or-later

//! Refractive media stack and homogeneous Beer-Lambert absorption.

use lucerna_math::Spectrum;

/// Homogeneous participating medium using Beer-Lambert absorption.
#[derive(Debug, Clone, Copy)]
pub struct HomogeneousMedium<S: Spectrum> {
    /// Real index of refraction (eta).
    /// Milestone 8 will generalize this to `eta + i*kappa` / negative IoR.
    pub ior: f64,
    /// Absorption coefficient sigma_a (per unit world distance).
    /// Transmittance over distance `d` is `exp(-sigma_a * d)`.
    pub sigma_a: S,
    /// Priority for nested dielectric interfaces (higher wins when overlapping).
    pub priority: u8,
}

impl<S: Spectrum> HomogeneousMedium<S> {
    /// Evaluates Beer-Lambert transmittance over segment length `distance`.
    #[inline]
    pub fn transmittance(&self, distance: f64) -> S {
        if distance <= 0.0 || !distance.is_finite() {
            return S::ONE;
        }
        (self.sigma_a * -distance as f32).exp()
    }
}
