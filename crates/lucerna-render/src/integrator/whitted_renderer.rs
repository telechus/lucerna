// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/integrator/whitted.rs

use glam::Vec2;
use lucerna_math::Spectrum;
use rayon::prelude::*;

use super::integrator_trait::Integrator;
use super::sampler::{PixelSampler, hash_u32};
use crate::framebuffer::Framebuffer;
use crate::geometry::Ray;
use crate::render_snapshot::RenderSnapshot;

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
    fn trace<S: Spectrum>(
        &self,
        snapshot: &RenderSnapshot<S>,
        ray: &Ray,
        depth: u32,
        px: u32,
        py: u32,
        sample_idx: u32,
    ) -> S {
        if depth >= self.max_depth {
            return S::ZERO;
        }

        let Some(world_hit) = snapshot.intersect(ray) else {
            return snapshot.background;
        };

        let hit = &world_hit.hit;
        let bsdf = &snapshot.materials[world_hit.material_id as usize];
        let wo = (-ray.direction).normalize();

        let shading_normal = if hit.normal.dot(wo) >= 0.0 {
            hit.normal
        } else {
            -hit.normal
        };
        let mut oriented_hit = *hit;
        oriented_hit.normal = shading_normal;

        // 1. Self-emission if this surface is an area light source
        let mut radiance = bsdf.emit(&oriented_hit, wo);

        // 2. Direct illumination via unified EmittanceSampler (point, directional, & area lights)
        let n_light_samples = self.direct_light_samples.max(1);
        if snapshot.emittance.total_lights() > 0 {
            let mut direct = S::ZERO;
            for ls_idx in 0..n_light_samples {
                let sub_idx = sample_idx
                    .wrapping_mul(n_light_samples)
                    .wrapping_add(ls_idx);
                let (u_select, u_surface) =
                    light_sample_uv(px, py, sub_idx, depth, self.sampler.seed);

                if let Some(sample) =
                    snapshot
                        .emittance
                        .sample_li(snapshot, hit.position, u_select, u_surface)
                {
                    if sample.pdf_omega <= 0.0 || sample.li.is_black() {
                        continue;
                    }
                    if shading_normal.dot(sample.wi) <= 0.0 {
                        continue;
                    }

                    let f = bsdf.eval(&oriented_hit, wo, sample.wi);
                    if f.is_black() {
                        continue;
                    }

                    let max_dist = if sample.distance.is_finite() {
                        (sample.distance - self.ray_epsilon).max(self.ray_epsilon)
                    } else {
                        f32::INFINITY
                    };

                    let shadow_ray = Ray::new(
                        hit.position + shading_normal * self.ray_epsilon,
                        sample.wi,
                        self.ray_epsilon,
                        max_dist,
                    );

                    if !snapshot.occluded(&shadow_ray) {
                        direct += (f * sample.li) / sample.pdf_omega;
                    }
                }
            }
            radiance += direct / (n_light_samples as f32);
        }

        // 3. Recursive Dirac specular reflection / transmission
        if let Some(delta) = bsdf.eval_delta(&oriented_hit, wo) {
            if !delta.f.is_black() {
                let offset_sign = if delta.wi.dot(shading_normal) >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                let bounce_ray = Ray::new(
                    hit.position + shading_normal * (offset_sign * self.ray_epsilon),
                    delta.wi,
                    self.ray_epsilon,
                    f32::INFINITY,
                );
                radiance +=
                    delta.f * self.trace(snapshot, &bounce_ray, depth + 1, px, py, sample_idx);
            }
        }

        radiance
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
                        accum +=
                            self.trace(snapshot, &cam_ray.ray, 0, px, py_u32, s) * cam_ray.weight;
                    }
                    let idx = px as usize;
                    color_row[idx] = (accum * inv_spp).to_linear_rgb();
                    weight_row[idx] = 1.0;
                }
            });
    }
}
