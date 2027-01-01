// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-scene/src/lib.rs

pub mod bake;
pub mod scene_def;

pub use bake::{bake_scene, BakeError};
pub use scene_def::{
  CameraDef, InstanceDef, LightDef, LoadError, MaterialRef, RenderConfig, SceneDef,
  ToneMapKind,
};
