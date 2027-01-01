// SPDX-License-Identifier: GPL-3.0-or-later
// lucerna-render/src/framebuffer.rs

use crate::RenderSnapshot;
use glam::Vec3;
use lucerna_math::Spectrum;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum AovChannel {
    Albedo,
    WorldNormal,
    Depth,
    Uv,
    ObjectFaceId,
    BvhTraversalCount,
}

pub struct Framebuffer {
    pub width: u32,
    pub height: u32,
    pub color: Vec<Vec3>, // Linear RGB radiance
    pub weights: Vec<f32>,
    // Optional diagnostic planes allocated on demand
    pub normal: Option<Vec<Vec3>>,
    pub albedo: Option<Vec<Vec3>>,
    pub depth: Option<Vec<f32>>,
}

impl Framebuffer {
    pub fn new(width: u32, height: u32, enable_aovs: bool) -> Self {
        let len = (width as usize) * (height as usize);
        Self {
            width,
            height,
            color: vec![Vec3::ZERO; len],
            weights: vec![0.0; len],
            normal: enable_aovs.then(|| vec![Vec3::ZERO; len]),
            albedo: enable_aovs.then(|| vec![Vec3::ZERO; len]),
            depth: enable_aovs.then(|| vec![f32::INFINITY; len]),
        }
    }

    #[inline]
    pub fn splat_sample<S: Spectrum>(&mut self, x: u32, y: u32, radiance: S, weight: f32) {
        let idx = (y as usize) * (self.width as usize) + (x as usize);
        self.color[idx] += radiance.to_linear_rgb() * weight;
        self.weights[idx] += weight;
    }
}

pub trait Integrator<S: Spectrum>: Send + Sync {
    fn render(&self, snapshot: &RenderSnapshot<S>, fb: &mut Framebuffer);
}
