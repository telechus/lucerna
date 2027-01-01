// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-cli/src/sink/exr_sink.rs

use std::path::PathBuf;

use crate::Framebuffer;
use crate::sink::SinkError;
use crate::sink::output_sink_trait::OutputSink;
use image::{ImageBuffer, Rgb};

pub struct ExrSink {
    pub path: PathBuf,
}

impl OutputSink for ExrSink {
    type Error = SinkError;

    fn write(&self, fb: &Framebuffer) -> Result<(), Self::Error> {
        let mut img: ImageBuffer<Rgb<f32>, Vec<f32>> = ImageBuffer::new(fb.width, fb.height);

        for (idx, pixel) in img.pixels_mut().enumerate() {
            let w = fb.weights[idx];
            let linear = if w > 0.0 {
                fb.color[idx] / w
            } else {
                fb.color[idx]
            };
            *pixel = Rgb([linear.x, linear.y, linear.z]);
        }

        img.save(&self.path)?;

        Ok(())
    }
}
