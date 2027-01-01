// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/integrator/sampler.rs

use glam::Vec2;

use crate::camera::CameraSample;

/// Zero-allocation deterministic sub-pixel sampler using a Cranley-Patterson rotated R2 sequence.
#[derive(Copy, Clone, Debug)]
pub struct PixelSampler {
    pub samples_per_pixel: u32,
    pub seed: u32,
}

impl Default for PixelSampler {
    fn default() -> Self {
        Self {
            samples_per_pixel: 1,
            seed: 0,
        }
    }
}

impl PixelSampler {
    #[inline]
    pub fn sample(&self, px: u32, py: u32, sample_index: u32) -> CameraSample {
        if self.samples_per_pixel <= 1 {
            return CameraSample {
                film_uv: Vec2::splat(0.5),
                lens_uv: Vec2::splat(0.5),
                time: 0.5,
            };
        }

        const G: f32 = 1.324_718;
        const A1: f32 = 1.0 / G;
        const A2: f32 = 1.0 / (G * G);

        let jitter = hash_pixel_vec2(px, py, self.seed);
        let n = (sample_index + 1) as f32;
        let u = (jitter.x + n * A1).fract();
        let v = (jitter.y + n * A2).fract();

        CameraSample {
            film_uv: Vec2::new(u, v),
            lens_uv: Vec2::splat(0.5),
            time: ((sample_index as f32) + 0.5) / (self.samples_per_pixel as f32),
        }
    }
}

#[inline]
pub(crate) fn hash_u32(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x27D4_EB2F);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 16;
    x
}

#[inline]
fn hash_pixel_vec2(px: u32, py: u32, seed: u32) -> Vec2 {
    let h1 = hash_u32(
        px.wrapping_mul(0x9E37_79B1)
            ^ py.wrapping_mul(0x85EB_CA77)
            ^ seed.wrapping_mul(0xC2B2_AE3D),
    );
    let h2 = hash_u32(h1 ^ 0x1656_67B1);
    Vec2::new(
        (h1 & 0x00FF_FFFF) as f32 / 16_777_216.0,
        (h2 & 0x00FF_FFFF) as f32 / 16_777_216.0,
    )
}
