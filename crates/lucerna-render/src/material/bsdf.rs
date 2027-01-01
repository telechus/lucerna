// SPDX-License-Identifier: GPL-3.0-or-later

use core::f32::consts::PI;
use glam::{Vec2, Vec3};
use lucerna_math::Spectrum;

use super::{Lambertian, LambertianDef, Mirror, MirrorDef};
use crate::geometry::SurfacePoint;
use crate::material::emissive::{Emissive, EmissiveDef};
use crate::media::homogenous_media::HomogeneousMedium;
use crate::media::media_stack::{MediumId, MediumStack};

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

/// Zero-allocation return type for deterministic Whitted impulse branches.
#[derive(Copy, Clone, Debug)]
pub enum DeltaBranches<S: Spectrum> {
    None,
    One(BsdfSample<S>),
    Two(BsdfSample<S>, BsdfSample<S>),
}

#[derive(Copy, Clone, Debug)]
pub struct BsdfSample<S: Spectrum> {
    pub wi: Vec3,
    pub f: S,
    pub pdf: f32,
    pub flags: BxdfFlags,
    pub eta: f32,
    pub(crate) medium_transition: Option<(MediumId, bool)>,
}

pub trait Bsdf<S: Spectrum>: Send + Sync {
    fn flags(&self) -> BxdfFlags;

    #[inline]
    fn emit(&self, _hit: &SurfacePoint, _wo: Vec3) -> S {
        S::ZERO
    }

    /// Evaluates continuous BSDF `f(wo, wi) * |cos(theta_i)|` for non-delta lobes.
    fn eval(&self, hit: &SurfacePoint, wo: Vec3, wi: Vec3) -> S;

    /// Evaluates discrete Dirac delta impulses (ideal mirror, ideal dielectric) for Whitted tracing.
    fn eval_delta(&self, _hit: &SurfacePoint, _wo: Vec3) -> Option<BsdfSample<S>> {
        None
    }

    /// Evaluates deterministic delta branches (e.g., mirror = One, dielectric = Two).
    /// Integrators stay agnostic of concrete BSDF types.
    #[inline]
    fn eval_delta_branches(
        &self,
        hit: &SurfacePoint,
        wo: Vec3,
        _media_stack: &MediumStack,
        _media_table: &[HomogeneousMedium<S>],
    ) -> DeltaBranches<S> {
        match self.eval_delta(hit, wo) {
            Some(s) => DeltaBranches::One(s),
            None => DeltaBranches::None,
        }
    }

    /// Importance-samples an incident direction `wi` given uniform sample `u` in `[0, 1)^2`.
    fn sample(&self, hit: &SurfacePoint, wo: Vec3, u: Vec2) -> Option<BsdfSample<S>>;

    /// Evaluates directional PDF for Multiple Importance Sampling (MIS).
    fn pdf(&self, hit: &SurfacePoint, wo: Vec3, wi: Vec3) -> f32;
}

/// Builds a right-handed orthonormal tangent basis `(tangent, bitangent, normal)` around unit vector `n`.
#[inline]
pub(crate) fn orthonormal_basis(n: Vec3) -> (Vec3, Vec3) {
    let sign = if n.z >= 0.0 { 1.0 } else { -1.0 };
    let a = -1.0 / (sign + n.z);
    let b = n.x * n.y * a;
    let tangent = Vec3::new(1.0 + sign * n.x * n.x * a, sign * b, -sign * n.x);
    let bitangent = Vec3::new(b, sign + n.y * n.y * a, -n.y);
    (tangent, bitangent)
}

/// Cosine-weighted hemisphere sampling around `n` (`pdf = cos(theta) / PI`).
#[inline]
pub(crate) fn sample_cosine_hemisphere(n: Vec3, u: Vec2) -> (Vec3, f32) {
    let r = u.x.sqrt();
    let phi = 2.0 * PI * u.y;
    let (sin_phi, cos_phi) = phi.sin_cos();
    let x = r * cos_phi;
    let y = r * sin_phi;
    let z = (1.0 - u.x).max(0.0).sqrt();

    let (t, b) = orthonormal_basis(n);
    let wi = (t * x + b * y + n * z).normalize();
    let pdf = z / PI;
    (wi, pdf)
}

macro_rules! define_material_defs {
  ( $( $variant:ident ( $def_ty:ty => $bsdf_ty:ident ) ),* $(,)? ) => {
    #[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum MaterialDef {
      $( $variant($def_ty), )*
    }

    impl<S: lucerna_math::Spectrum + 'static> From<&MaterialDef> for Box<dyn Bsdf<S>> {
      fn from(def: &MaterialDef) -> Self {
        match def {
          $( MaterialDef::$variant(inner) => Box::new(<$bsdf_ty<S>>::from(inner)), )*
        }
      }
    }
  };
}

define_material_defs! {
  Lambertian(LambertianDef => Lambertian),
  Mirror(MirrorDef => Mirror),
  Emissive(EmissiveDef => Emissive),
}
