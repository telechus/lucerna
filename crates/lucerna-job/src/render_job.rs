// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-job/src/render_job.rs

use std::fmt;

use lucerna_math::Spectrum;
use lucerna_render::{
    Framebuffer, Integrator, OutputSink, PixelSampler, RenderSnapshot, ResolvedSink, SinkError,
    SinkSpec, WhittedRenderer,
};
use lucerna_scene::{BakeError, SceneDef, bake_scene};

#[derive(Debug)]
pub enum JobError {
    Bake(BakeError),
    Sink(SinkError),
}

impl fmt::Display for JobError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bake(e) => write!(f, "{e}"),
            Self::Sink(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for JobError {}

impl From<BakeError> for JobError {
    fn from(e: BakeError) -> Self {
        Self::Bake(e)
    }
}

impl From<SinkError> for JobError {
    fn from(e: SinkError) -> Self {
        Self::Sink(e)
    }
}

/// Validated, self-contained render execution plan.
pub struct RenderJob<S: Spectrum> {
    pub snapshot: RenderSnapshot<S>,
    pub integrator: Box<dyn Integrator<S>>,
    pub framebuffer: Framebuffer,
    pub sink: ResolvedSink,
}

impl<S: Spectrum> RenderJob<S> {
    /// Executes the integrator and persists the resulting framebuffer to the validated sink.
    pub fn execute(mut self) -> Result<(), JobError> {
        self.integrator
            .render(&self.snapshot, &mut self.framebuffer);
        self.sink.write(&self.framebuffer)?;
        Ok(())
    }
}

/// Stage 2: Validates the output sink upfront, bakes the scene graph at `frame_time`,
/// and assembles an executable `RenderJob<S>`.
pub fn prepare_job<S: Spectrum + 'static>(
    scene: &SceneDef,
    frame_time: f64,
) -> Result<RenderJob<S>, JobError> {
    // 1. Fail-fast output sink validation before baking or tracing rays
    let sink_spec = SinkSpec::from(&scene.render_config);
    let sink = ResolvedSink::try_from(&sink_spec)?;

    // 2. Bake scene graph
    let snapshot = bake_scene::<S>(scene, frame_time)?;

    // 3. Assemble integrator & framebuffer from RenderConfig
    let integrator: Box<dyn Integrator<S>> = Box::new(WhittedRenderer {
        max_depth: 5,
        sampler: PixelSampler {
            samples_per_pixel: scene.render_config.spp.max(1),
            seed: 0,
        },
        direct_light_samples: 4,
        ray_epsilon: 1e-4,
    });

    let framebuffer =
        Framebuffer::new(scene.render_config.width, scene.render_config.height, false);

    Ok(RenderJob {
        snapshot,
        integrator,
        framebuffer,
        sink,
    })
}
