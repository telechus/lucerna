// SPDX-License-Identifier: GPL-3.0-or-later

//! Dielectric Fresnel reflectance and Snell refraction helpers.

use glam::DVec3;

/// Exact unpolarized dielectric Fresnel reflectance `F_r` in `[0, 1]`.
///
/// Returns `1.0` when Total Internal Reflection (TIR) occurs.
pub fn fresnel_dielectric(mut cos_theta_i: f64, mut eta_i: f64, mut eta_t: f64) -> f64 {
    cos_theta_i = cos_theta_i.clamp(-1.0, 1.0);

    // Ensure cos_theta_i is positive and swap IoRs if coming from the back side.
    if cos_theta_i < 0.0 {
        std::mem::swap(&mut eta_i, &mut eta_t);
        cos_theta_i = cos_theta_i.abs();
    }

    let sin_theta_i = (1.0 - cos_theta_i * cos_theta_i).max(0.0).sqrt();
    let sin_theta_t = (eta_i / eta_t) * sin_theta_i;

    // Total Internal Reflection (TIR)
    if sin_theta_t >= 1.0 {
        return 1.0;
    }

    let cos_theta_t = (1.0 - sin_theta_t * sin_theta_t).max(0.0).sqrt();

    let r_parl = ((eta_t * cos_theta_i) - (eta_i * cos_theta_t))
        / ((eta_t * cos_theta_i) + (eta_i * cos_theta_t));
    let r_perp = ((eta_i * cos_theta_i) - (eta_t * cos_theta_t))
        / ((eta_i * cos_theta_i) + (eta_t * cos_theta_t));

    0.5 * (r_parl * r_parl + r_perp * r_perp)
}

/// Computes the refracted unit direction via Snell's law, or `None` on TIR.
///
/// Expects `wo` pointing away from the surface (towards the incoming ray origin),
/// and `n` pointing into the same hemisphere as `wo`.
pub fn refract(wo: DVec3, n: DVec3, eta_ratio: f64) -> Option<DVec3> {
    let cos_theta_i = n.dot(wo).clamp(0.0, 1.0);
    let sin2_theta_i = (1.0 - cos_theta_i * cos_theta_i).max(0.0);
    let sin2_theta_t = eta_ratio * eta_ratio * sin2_theta_i;

    if sin2_theta_t >= 1.0 {
        return None; // Total Internal Reflection
    }

    let cos_theta_t = (1.0 - sin2_theta_t).sqrt();
    let wt = -eta_ratio * wo + (eta_ratio * cos_theta_i - cos_theta_t) * n;
    Some(wt.normalize())
}
