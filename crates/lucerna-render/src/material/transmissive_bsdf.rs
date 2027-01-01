// SPDX-License-Identifier: GPL-3.0-or-later

//! Smooth specular transmissive BSDF (glass, water, crystal).

use glam::DVec3;
use lucerna_math::Spectrum;

use crate::material::fresnel::{fresnel_dielectric, refract};
use crate::media::homogenous_media::HomogeneousMedium;
use crate::media::media_stack::{MediumId, MediumStack};

/// Result of splitting a smooth dielectric interaction into reflection and transmission rays.
#[derive(Debug, Clone, Copy)]
pub struct DielectricSplit {
    /// Fresnel reflectance weight `F_r` in `[0, 1]`.
    pub fresnel: f64,
    /// Perfect mirror reflection direction.
    pub reflect_dir: DVec3,
    /// Refracted direction, or `None` if Total Internal Reflection occurred.
    pub refract_dir: Option<DVec3>,
    /// True if the transmitted ray is entering `surface_medium`.
    pub entering: bool,
}

/// Smooth specular transmissive BSDF (glass, water, crystal).
///
/// Supports both:
/// - **Whitted mode:** `evaluate_split()` returns both branches weighted by `F` and `1 - F`.
/// - **Path tracing mode:** `sample_stochastic()` picks one branch using a random `u in [0, 1)`.
#[derive(Debug, Clone, Copy)]
pub struct TransmissiveBsdf<S: Spectrum> {
    /// Surface tint / interface transmittance multiplier (usually `Spectrum::one()`).
    pub tint: S,
    /// Interior medium attached to the closed volume of this surface.
    pub interior_medium: MediumId,
}

impl<S: Spectrum> TransmissiveBsdf<S> {
    pub fn new(tint: S, interior_medium: MediumId) -> Self {
        Self {
            tint,
            interior_medium,
        }
    }

    /// Deterministic evaluation for `WhittedRenderer`: returns both reflected and
    /// refracted rays along with the exact Fresnel reflectance.
    pub fn evaluate_split(
        &self,
        wo: DVec3,
        shading_normal: DVec3,
        front_face: bool,
        media_stack: &MediumStack,
        media_table: &[HomogeneousMedium<S>],
    ) -> DielectricSplit {
        let (eta_i, eta_t, entering) =
            media_stack.interface_ior(media_table, self.interior_medium, front_face);
        let eta_ratio = eta_i / eta_t;

        let n = if front_face {
            shading_normal
        } else {
            -shading_normal
        };

        let cos_theta_i = n.dot(wo).max(0.0);
        let fresnel = fresnel_dielectric(cos_theta_i, eta_i, eta_t);
        let reflect_dir = (2.0 * cos_theta_i * n - wo).normalize();
        let refract_dir = if fresnel < 1.0 {
            refract(wo, n, eta_ratio)
        } else {
            None
        };

        DielectricSplit {
            fresnel,
            reflect_dir,
            refract_dir,
            entering,
        }
    }

    /// Stochastic importance-sampled evaluation for Milestone 4's `PathTracer`.
    /// Returns `(wi, weight, did_transmit, entering)`.
    pub fn sample_stochastic(
        &self,
        wo: DVec3,
        shading_normal: DVec3,
        front_face: bool,
        media_stack: &MediumStack,
        media_table: &[HomogeneousMedium<S>],
        u: f64,
    ) -> (DVec3, S, bool, bool) {
        let split = self.evaluate_split(wo, shading_normal, front_face, media_stack, media_table);
        if let Some(wt) = split.refract_dir {
            if u >= split.fresnel {
                // Transmitted: PDF is (1 - F), cancels with (1 - F) Fresnel factor.
                return (wt, self.tint, true, split.entering);
            }
        }
        // Reflected (either by Fresnel roll or Total Internal Reflection).
        (split.reflect_dir, self.tint, false, split.entering)
    }
}
