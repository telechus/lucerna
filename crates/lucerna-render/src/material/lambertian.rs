// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/material/lambertian.rs

use core::f32::consts::FRAC_1_PI;
use glam::{Vec2, Vec3};
use lucerna_math::Spectrum;
use serde::{Deserialize, Serialize};

use super::bsdf::{Bsdf, BsdfSample, BxdfFlags, sample_cosine_hemisphere};
use crate::geometry::SurfacePoint;

fn default_albedo() -> [f32; 3] {
    [0.8, 0.8, 0.8]
}
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LambertianDef {
    #[serde(default = "default_albedo")]
    pub albedo: [f32; 3],
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Lambertian<S: Spectrum> {
    pub albedo: S,
}

impl<S: Spectrum> From<&LambertianDef> for Lambertian<S> {
    fn from(def: &LambertianDef) -> Self {
        Self {
            albedo: S::from_linear_rgb(Vec3::from_array(def.albedo)),
        }
    }
}

impl<S: Spectrum> Bsdf<S> for Lambertian<S> {
    #[inline]
    fn flags(&self) -> BxdfFlags {
        BxdfFlags::DIFFUSE | BxdfFlags::REFLECTION
    }

    #[inline]
    fn eval(&self, hit: &SurfacePoint, wo: Vec3, wi: Vec3) -> S {
        let n = hit.normal;
        if n.dot(wo) <= 0.0 || n.dot(wi) <= 0.0 {
            return S::ZERO;
        }
        let cos_theta_i = n.dot(wi).max(0.0);
        self.albedo * (FRAC_1_PI * cos_theta_i)
    }

    #[inline]
    fn sample(&self, hit: &SurfacePoint, wo: Vec3, u: Vec2) -> Option<BsdfSample<S>> {
        let n = hit.normal;
        if n.dot(wo) <= 0.0 {
            return None;
        }
        let (wi, pdf) = sample_cosine_hemisphere(n, u);
        if pdf <= 0.0 {
            return None;
        }
        let cos_theta_i = n.dot(wi).max(0.0);
        Some(BsdfSample {
            wi,
            f: self.albedo * (FRAC_1_PI * cos_theta_i),
            pdf,
            flags: self.flags(),
            eta: 1.0,
        })
    }

    #[inline]
    fn pdf(&self, hit: &SurfacePoint, wo: Vec3, wi: Vec3) -> f32 {
        let n = hit.normal;
        if n.dot(wo) <= 0.0 || n.dot(wi) <= 0.0 {
            return 0.0;
        }
        n.dot(wi).max(0.0) * FRAC_1_PI
    }
}
