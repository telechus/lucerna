// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-cli/src/sink/png_sink.rs

use std::path::PathBuf;

use super::tone_map::{ToneMapper, linear_to_srgb_u8};
use crate::Framebuffer;
use crate::sink::SinkError;
use crate::sink::output_sink_trait::OutputSink;
use image::{ImageBuffer, Rgb};

pub struct PngSink {
    pub path: PathBuf,
    pub tone_mapper: ToneMapper,
}

impl OutputSink for PngSink {
    type Error = SinkError;

    fn write(&self, fb: &Framebuffer) -> Result<(), Self::Error> {
        let max_lum = if self.tone_mapper == ToneMapper::MaxWhite {
            fb.color
                .iter()
                .zip(fb.weights.iter())
                .map(|(&c, &w)| {
                    let resolved = if w > 0.0 { c / w } else { c };
                    resolved.max_element()
                })
                .fold(0.0f32, f32::max)
        } else {
            1.0
        };

        let mut img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::new(fb.width, fb.height);

        for (idx, pixel) in img.pixels_mut().enumerate() {
            let w = fb.weights[idx];
            let linear = if w > 0.0 {
                fb.color[idx] / w
            } else {
                fb.color[idx]
            };
            let mapped = self.tone_mapper.map(linear, max_lum);
            *pixel = Rgb([
                linear_to_srgb_u8(mapped.x),
                linear_to_srgb_u8(mapped.y),
                linear_to_srgb_u8(mapped.z),
            ]);
        }

        img.save(&self.path)?;

        Ok(())
    }
}
