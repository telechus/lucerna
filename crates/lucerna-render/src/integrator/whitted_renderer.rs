// SPDX-License-Identifier: GPL-3.0-or-later

use super::integrator_trait::Integrator;
use super::sampler::{PixelSampler, hash_u32};
use crate::BsdfSample;
use crate::framebuffer::Framebuffer;
use crate::geometry::Ray;
use crate::material::bsdf::DeltaBranches;
use crate::media::media_stack::{MediumStack, apply_segment_transmittance};
use crate::render_snapshot::RenderSnapshot;
use glam::{DVec3, Vec2};
use lucerna_math::Spectrum;
use rayon::prelude::*;

/// Small geometric bias to prevent self-intersection ("shadow acne") along new rays.
const RAY_EPSILON: f64 = 1e-4;

#[inline]
fn light_sample_uv(px: u32, py: u32, sample_idx: u32, depth: u32, seed: u32) -> (f32, Vec2) {
    let base = hash_u32(
        px.wrapping_mul(0x9E37_79B1)
            ^ py.wrapping_mul(0x85EB_CA77)
            ^ sample_idx.wrapping_mul(0xC2B2_AE3D)
            ^ depth.wrapping_mul(0x27D4_EB2F)
            ^ seed,
    );
    let h_sel = hash_u32(base ^ 0x68BC_21EB);
    let h_u = hash_u32(base ^ 0x02E5_BE93);
    let h_v = hash_u32(base ^ 0x967A_889B);

    let u_select = (h_sel & 0x00FF_FFFF) as f32 / 16_777_216.0;
    let u_surf = Vec2::new(
        (h_u & 0x00FF_FFFF) as f32 / 16_777_216.0,
        (h_v & 0x00FF_FFFF) as f32 / 16_777_216.0,
    );
    (u_select, u_surf)
}

#[derive(Copy, Clone, Debug)]
pub struct WhittedRenderer {
    pub max_depth: u32,
    pub sampler: PixelSampler,
    /// Number of `EmittanceSampler` draws evaluated per surface hit.
    pub direct_light_samples: u32,
    pub ray_epsilon: f32,
}

impl Default for WhittedRenderer {
    fn default() -> Self {
        Self {
            max_depth: 5,
            sampler: PixelSampler::default(),
            direct_light_samples: 1,
            ray_epsilon: 1e-4,
        }
    }
}

impl WhittedRenderer {
    fn trace_branch<S: Spectrum>(
        &self,
        snapshot: &RenderSnapshot<S>,
        hit_pos: glam::Vec3,
        normal: glam::Vec3,
        sample: BsdfSample<S>,
        media_stack: &MediumStack,
        depth: u32,
        px: u32,
        py: u32,
        sample_idx: u32,
    ) -> S {
        let mut next_stack = *media_stack;
        if let Some((medium_id, entering)) = sample.medium_transition {
            next_stack.apply_transmission(medium_id, entering);
        }

        let offset = if sample.wi.dot(normal) >= 0.0 {
            normal * self.ray_epsilon
        } else {
            -normal * self.ray_epsilon
        };
        let sub_ray = Ray {
            origin: hit_pos + offset,
            direction: sample.wi,
            t_min: self.ray_epsilon,
            t_max: f32::INFINITY,
        };

        sample.f
            * self.trace(
                snapshot,
                &sub_ray,
                &next_stack,
                depth + 1,
                px,
                py,
                sample_idx,
            )
    }
    fn trace<S: Spectrum>(
        &self,
        snapshot: &RenderSnapshot<S>,
        ray: &Ray,
        media_stack: &MediumStack,
        depth: u32,
        px: u32,
        py: u32,
        sample_idx: u32,
    ) -> S {
        if depth >= self.max_depth {
            return S::ZERO;
        }

        let Some(hit) = snapshot.intersect(ray) else {
            return snapshot.environment;
        };

        let wo = -ray.direction;
        let bsdf = &snapshot.materials[hit.material_id as usize];
        let mut color = bsdf.emit(&hit.surface_point, wo);

        // Specular / delta branches (mirrors, dielectrics) handled uniformly via trait.
        match bsdf.eval_delta_branches(&hit.surface_point, wo, media_stack, &snapshot.media) {
            DeltaBranches::None => {}
            DeltaBranches::One(s) => {
                color += self.trace_branch(
                    snapshot,
                    hit.surface_point.position,
                    hit.surface_point.normal,
                    s,
                    media_stack,
                    depth,
                    px,
                    py,
                    sample_idx,
                );
            }
            DeltaBranches::Two(s0, s1) => {
                color += self.trace_branch(
                    snapshot,
                    hit.surface_point.position,
                    hit.surface_point.normal,
                    s0,
                    media_stack,
                    depth,
                    px,
                    py,
                    sample_idx,
                );
                color += self.trace_branch(
                    snapshot,
                    hit.surface_point.position,
                    hit.surface_point.normal,
                    s1,
                    media_stack,
                    depth,
                    px,
                    py,
                    sample_idx,
                );
            }
        }

        apply_segment_transmittance(
            color,
            hit.surface_point.t as f64,
            media_stack,
            &snapshot.media,
        )
    }
}

impl<S: Spectrum> Integrator<S> for WhittedRenderer {
    fn render(&self, snapshot: &RenderSnapshot<S>, fb: &mut Framebuffer) {
        let width = fb.width;
        let height = fb.height;
        let spp = self.sampler.samples_per_pixel.max(1);
        let inv_spp = 1.0 / (spp as f32);

        fb.color
            .par_chunks_mut(width as usize)
            .zip(fb.weights.par_chunks_mut(width as usize))
            .enumerate()
            .for_each(|(py, (color_row, weight_row))| {
                let py_u32 = py as u32;
                for px in 0..width {
                    let mut accum = S::ZERO;
                    for s in 0..spp {
                        let cam_sample = self.sampler.sample(px, py_u32, s);
                        let cam_ray = snapshot
                            .camera
                            .generate_ray(px, py_u32, width, height, cam_sample);
                        let media_stack = MediumStack::from_initial(&snapshot.initial_media);
                        accum += self.trace(snapshot, &cam_ray.ray, &media_stack, 0, px, py_u32, s)
                            * cam_ray.weight;
                    }
                    let idx = px as usize;
                    color_row[idx] = (accum * inv_spp).to_linear_rgb();
                    weight_row[idx] = 1.0;
                }
            });
    }
}
