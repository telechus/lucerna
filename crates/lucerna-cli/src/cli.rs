// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-cli/src/cli.rs

use std::fmt;
use std::path::PathBuf;

use clap::Parser;
use lucerna_job::{JobError, prepare_job};
use lucerna_math::RgbSpectrum;
use lucerna_scene::{LoadError, SceneDef};

#[derive(Debug)]
pub enum CliError {
    Load(LoadError),
    Job(JobError),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load(e) => write!(f, "{e}"),
            Self::Job(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for CliError {}

impl From<LoadError> for CliError {
    fn from(e: LoadError) -> Self {
        Self::Load(e)
    }
}

impl From<JobError> for CliError {
    fn from(e: JobError) -> Self {
        Self::Job(e)
    }
}

#[derive(Debug, Parser)]
#[command(name = "lucerna", about = "Polar-affine ray tracer")]
pub struct Cli {
    /// Path to input scene file (.toml, .json, or .bson). Uses built-in proof scene if omitted.
    #[arg(short, long)]
    pub scene: Option<PathBuf>,

    /// Overrides `render_config.output` from the scene file.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Overrides `render_config.width` from the scene file.
    #[arg(long)]
    pub width: Option<u32>,

    /// Overrides `render_config.height` from the scene file.
    #[arg(long)]
    pub height: Option<u32>,

    /// Overrides `render_config.spp` from the scene file.
    #[arg(long)]
    pub spp: Option<u32>,
}

pub fn run() -> Result<(), CliError> {
    let cli = Cli::parse();

    let mut scene = match &cli.scene {
        Some(path) => SceneDef::load(path)?,
        None => SceneDef::default(),
    };

    if let Some(output) = cli.output {
        scene.render_config.output = output;
    }
    if let Some(width) = cli.width {
        scene.render_config.width = width;
    }
    if let Some(height) = cli.height {
        scene.render_config.height = height;
    }
    if let Some(spp) = cli.spp {
        scene.render_config.spp = spp;
    }

    prepare_job::<RgbSpectrum>(&scene, 0.0)?.execute()?;

    Ok(())
}
