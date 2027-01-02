// SPDX-License-Identifier: GPL-3.0-or-later

use super::integrator_trait::Integrator;
use super::sampler::{PixelSampler, hash_u32};
use crate::BsdfSample;
use crate::framebuffer::Framebuffer;
use crate::geometry::Ray;
use crate::material::bsdf::DeltaBranches;
use crate::media::media_stack::{MediumStack, apply_segment_transmittance};
use crate::render_snapshot::RenderSnapshot;
use glam::Vec2;
use lucerna_math::Spectrum;
use rayon::prelude::*;

#[derive(Clone, Copy)]
struct TraceCtx<'a, S: Spectrum> {
    snapshot: &'a RenderSnapshot<S>,
    media_stack: &'a MediumStack,
    depth: u32,
    px: u32,
    py: u32,
    sample_idx: u32,
}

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
        ctx: TraceCtx<S>,
        hit_pos: glam::Vec3,
        normal: glam::Vec3,
        sample: BsdfSample<S>,
    ) -> S {
        let mut next_stack = *ctx.media_stack;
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

        let next_ctx = TraceCtx {
            snapshot: ctx.snapshot,
            media_stack: &next_stack,
            depth: ctx.depth + 1,
            px: ctx.px,
            py: ctx.py,
            sample_idx: ctx.sample_idx,
        };
        sample.f * self.trace(next_ctx, &sub_ray)
    }
    fn trace<S: Spectrum>(&self, ctx: TraceCtx<'_, S>, ray: &Ray) -> S {
        if ctx.depth >= self.max_depth {
            return S::ZERO;
        }

        let Some(hit) = ctx.snapshot.intersect(ray) else {
            return ctx.snapshot.environment.eval(ray.direction);
        };

        let wo = -ray.direction;
        let bsdf = &ctx.snapshot.materials[hit.material_id as usize];
        let mut color = bsdf.emit(&hit.surface_point, wo);

        // Direct lighting via the pluggable Light<S> trait.
        let n = hit.surface_point.normal;
        let (_, light_u) = light_sample_uv(ctx.px, ctx.py, ctx.sample_idx, ctx.depth, 0);
        for light in &ctx.snapshot.emittance.lights {
            let Some(ls) = light.sample_li(hit.surface_point.position, light_u) else {
                continue;
            };
            let n_dot_l = ls.wi.dot(n);
            if n_dot_l <= 0.0 {
                continue;
            }
            let shadow_ray = Ray {
                origin: hit.surface_point.position + n * self.ray_epsilon,
                direction: ls.wi,
                t_min: self.ray_epsilon,
                t_max: (ls.distance - self.ray_epsilon).max(self.ray_epsilon),
            };
            if ctx.snapshot.occluded(&shadow_ray) {
                continue;
            }
            let f = bsdf.eval(&hit.surface_point, wo, ls.wi);
            color += f * ls.li * (n_dot_l / ls.pdf);
        }

        // Specular / delta branches (mirrors, dielectrics) handled uniformly via trait.
        match bsdf.eval_delta_branches(&hit.surface_point, wo, ctx.media_stack, &ctx.snapshot.media)
        {
            DeltaBranches::None => {}
            DeltaBranches::One(s) => {
                color +=
                    self.trace_branch(ctx, hit.surface_point.position, hit.surface_point.normal, s);
            }
            DeltaBranches::Two(s0, s1) => {
                color += self.trace_branch(
                    ctx,
                    hit.surface_point.position,
                    hit.surface_point.normal,
                    s0,
                );
                color += self.trace_branch(
                    ctx,
                    hit.surface_point.position,
                    hit.surface_point.normal,
                    s1,
                );
            }
        }

        apply_segment_transmittance(
            color,
            hit.surface_point.t as f64,
            ctx.media_stack,
            &ctx.snapshot.media,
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
                        let ctx = TraceCtx {
                            snapshot,
                            media_stack: &media_stack,
                            depth: 0,
                            px,
                            py: py_u32,
                            sample_idx: s,
                        };
                        accum += self.trace(ctx, &cam_ray.ray) * cam_ray.weight;
                    }
                    let idx = px as usize;
                    color_row[idx] = (accum * inv_spp).to_linear_rgb();
                    weight_row[idx] = 1.0;
                }
            });
    }
}
