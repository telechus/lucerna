// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-cli/src/sink/tone_map.rs

use glam::Vec3;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ToneMapper {
    MaxWhite,
    Reinhard,
    AcesFilmic,
}

impl ToneMapper {
    #[inline]
    pub fn map(&self, c: Vec3, max_luminance: f32) -> Vec3 {
        let c = c.max(Vec3::ZERO);
        match self {
            Self::MaxWhite => {
                if max_luminance > 0.0 {
                    c / max_luminance
                } else {
                    c
                }
            }
            Self::Reinhard => c / (Vec3::ONE + c),
            Self::AcesFilmic => {
                // Narkowicz ACES fitted curve
                let a = 2.51;
                let b = 0.03;
                let d = 2.43;
                let e = 0.59;
                let f = 0.14;
                ((c * (a * c + b)) / (c * (d * c + e) + f)).clamp(Vec3::ZERO, Vec3::ONE)
            }
        }
    }
}

#[inline]
pub fn linear_to_srgb_u8(x: f32) -> u8 {
    let clamped = x.clamp(0.0, 1.0);
    let srgb = if clamped <= 0.003_130_8 {
        12.92 * clamped
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0 + 0.5) as u8
}
