// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/sink/mod.rs
pub mod exr_sink;
pub mod output_sink_trait;
pub mod png_sink;
pub mod sink_resolver;
pub mod tone_map;

pub use exr_sink::ExrSink;
pub use output_sink_trait::OutputSink;
pub use png_sink::PngSink;
pub use sink_resolver::{ResolvedSink, SinkError, SinkSpec};
pub use tone_map::ToneMapper;
