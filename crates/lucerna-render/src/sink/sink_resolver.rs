// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/sink/resolver.rs

use std::fmt;
use std::path::PathBuf;

use super::{ExrSink, PngSink, ToneMapper};
use crate::framebuffer::Framebuffer;
use crate::sink::output_sink_trait::OutputSink;

#[derive(Clone, Debug)]
pub struct SinkSpec {
    pub path: PathBuf,
    pub tone_mapper: ToneMapper,
}

#[derive(Debug)]
pub enum SinkError {
    Image(image::ImageError),
    UnsupportedExtension(String),
    MissingParentDirectory(PathBuf),
}

impl fmt::Display for SinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Image(e) => write!(f, "failed to write output image: {e}"),
            Self::UnsupportedExtension(ext) => {
                write!(
                    f,
                    "unsupported output extension '{ext}' (expected .png or .exr)"
                )
            }
            Self::MissingParentDirectory(dir) => {
                write!(f, "output directory does not exist: '{}'", dir.display())
            }
        }
    }
}

impl std::error::Error for SinkError {}

impl From<image::ImageError> for SinkError {
    fn from(e: image::ImageError) -> Self {
        Self::Image(e)
    }
}

/// Validated, ready-to-write output sink constructed prior to rendering.
pub enum ResolvedSink {
    Png(PngSink),
    Exr(ExrSink),
}

impl OutputSink for ResolvedSink {
    type Error = SinkError;

    fn write(&self, fb: &Framebuffer) -> Result<(), Self::Error> {
        match self {
            Self::Png(sink) => sink.write(fb),
            Self::Exr(sink) => sink.write(fb),
        }
    }
}

impl TryFrom<&SinkSpec> for ResolvedSink {
    type Error = SinkError;

    fn try_from(spec: &SinkSpec) -> Result<Self, Self::Error> {
        // 1. Validate parent directory exists before starting expensive rendering
        if let Some(parent) = spec.path.parent() {
            if !parent.as_os_str().is_empty() && !parent.exists() {
                return Err(SinkError::MissingParentDirectory(parent.to_path_buf()));
            }
        }

        // 2. Validate output format / extension
        let ext = spec
            .path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "png" => Ok(Self::Png(PngSink {
                path: spec.path.clone(),
                tone_mapper: spec.tone_mapper,
            })),
            "exr" => Ok(Self::Exr(ExrSink {
                path: spec.path.clone(),
            })),
            other => Err(SinkError::UnsupportedExtension(other.to_string())),
        }
    }
}
