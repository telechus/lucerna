// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/material/mirror.rs

use glam::{Vec2, Vec3};
use lucerna_math::Spectrum;
use serde::{Deserialize, Serialize};

use super::bsdf::{Bsdf, BsdfSample, BxdfFlags};
use crate::geometry::SurfacePoint;

fn default_reflectance() -> [f32; 3] {
    [0.95, 0.95, 0.95]
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MirrorDef {
    #[serde(default = "default_reflectance")]
    pub reflectance: [f32; 3],
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mirror<S: Spectrum> {
    pub reflectance: S,
}

impl<S: Spectrum> From<&MirrorDef> for Mirror<S> {
    fn from(def: &MirrorDef) -> Self {
        Self {
            reflectance: S::from_linear_rgb(Vec3::from_array(def.reflectance)),
        }
    }
}

impl<S: Spectrum> Bsdf<S> for Mirror<S> {
    #[inline]
    fn flags(&self) -> BxdfFlags {
        BxdfFlags::SPECULAR | BxdfFlags::REFLECTION
    }

    #[inline]
    fn eval(&self, _hit: &SurfacePoint, _wo: Vec3, _wi: Vec3) -> S {
        S::ZERO
    }

    #[inline]
    fn eval_delta(&self, hit: &SurfacePoint, wo: Vec3) -> Option<BsdfSample<S>> {
        let n = hit.normal;
        let cos_o = n.dot(wo);
        if cos_o <= 0.0 {
            return None;
        }
        let wi = (2.0 * cos_o * n - wo).normalize();
        Some(BsdfSample {
            wi,
            f: self.reflectance,
            pdf: 1.0,
            flags: self.flags(),
            eta: 1.0,
        })
    }

    #[inline]
    fn sample(&self, hit: &SurfacePoint, wo: Vec3, _u: Vec2) -> Option<BsdfSample<S>> {
        self.eval_delta(hit, wo)
    }

    #[inline]
    fn pdf(&self, _hit: &SurfacePoint, _wo: Vec3, _wi: Vec3) -> f32 {
        0.0
    }
}
