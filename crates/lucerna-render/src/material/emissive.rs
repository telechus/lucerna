// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/material/emissive.rs

use glam::{Vec2, Vec3};
use lucerna_math::Spectrum;
use serde::{Deserialize, Serialize};

use super::bsdf::{Bsdf, BsdfSample, BxdfFlags};
use crate::geometry::SurfacePoint;

fn default_radiance() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmissiveDef {
    #[serde(default = "default_radiance")]
    pub radiance: [f32; 3],
    #[serde(default)]
    pub two_sided: bool,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Emissive<S: Spectrum> {
    pub radiance: S,
    pub two_sided: bool,
}

impl<S: Spectrum> From<&EmissiveDef> for Emissive<S> {
    fn from(def: &EmissiveDef) -> Self {
        Self {
            radiance: S::from_linear_rgb(Vec3::from_array(def.radiance)),
            two_sided: def.two_sided,
        }
    }
}

impl<S: Spectrum> Bsdf<S> for Emissive<S> {
    #[inline]
    fn flags(&self) -> BxdfFlags {
        BxdfFlags::empty()
    }

    #[inline]
    fn emit(&self, hit: &SurfacePoint, wo: Vec3) -> S {
        if self.two_sided || hit.normal.dot(wo) > 0.0 {
            self.radiance
        } else {
            S::ZERO
        }
    }

    #[inline]
    fn eval(&self, _hit: &SurfacePoint, _wo: Vec3, _wi: Vec3) -> S {
        S::ZERO
    }

    #[inline]
    fn sample(&self, _hit: &SurfacePoint, _wo: Vec3, _u: Vec2) -> Option<BsdfSample<S>> {
        None
    }

    #[inline]
    fn pdf(&self, _hit: &SurfacePoint, _wo: Vec3, _wi: Vec3) -> f32 {
        0.0
    }
}
