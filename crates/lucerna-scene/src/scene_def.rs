// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-scene/src/scene_def.rs

use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use lucerna_math::{Frame, Rotation, Stretch, Translation};
use lucerna_render::material::EmissiveDef;
use lucerna_render::{
    LambertianDef, MaterialDef, MirrorDef, Plane, ShapeDef, SinkSpec, Sphere, ToneMapper,
};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToneMapKind {
    MaxWhite,
    Reinhard,
    #[default]
    AcesFilmic,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RenderConfig {
    #[serde(default = "default_output_path")]
    pub output: PathBuf,
    #[serde(default = "default_width")]
    pub width: u32,
    #[serde(default = "default_height")]
    pub height: u32,
    #[serde(default = "default_spp")]
    pub spp: u32,
    #[serde(default)]
    pub tone_mapper: ToneMapKind,
}

fn default_output_path() -> PathBuf {
    PathBuf::from("render.png")
}
fn default_width() -> u32 {
    800
}
fn default_height() -> u32 {
    600
}
fn default_spp() -> u32 {
    4
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            output: default_output_path(),
            width: default_width(),
            height: default_height(),
            spp: default_spp(),
            tone_mapper: ToneMapKind::default(),
        }
    }
}

impl From<&RenderConfig> for SinkSpec {
    fn from(cfg: &RenderConfig) -> Self {
        let tone_mapper = match cfg.tone_mapper {
            ToneMapKind::MaxWhite => ToneMapper::MaxWhite,
            ToneMapKind::Reinhard => ToneMapper::Reinhard,
            ToneMapKind::AcesFilmic => ToneMapper::AcesFilmic,
        };
        Self {
            path: cfg.output.clone(),
            tone_mapper,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CameraDef {
    PinHole {
        #[serde(default)]
        transform: Frame<f64>,
        #[serde(default = "default_fov_deg")]
        vertical_fov_deg: f32,
        #[serde(default = "default_near")]
        near: f32,
        #[serde(default = "default_far")]
        far: f32,
    },
}

fn default_fov_deg() -> f32 {
    45.0
}
fn default_near() -> f32 {
    1e-4
}
fn default_far() -> f32 {
    1e6
}

fn default_camera() -> CameraDef {
    CameraDef::PinHole {
        transform: Frame {
            position: Translation {
                offset: Vector3::new(0.0, 1.5, 5.0),
            },
            orientation: Rotation::identity(),
            stretch: Stretch::identity(),
        },
        vertical_fov_deg: default_fov_deg(),
        near: default_near(),
        far: default_far(),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MaterialRef {
    /// Reference to a key in `SceneDef::materials` (e.g., `material = "chrome"`).
    Named { material: String },
    /// One-off inline material definition directly on the instance.
    Inline(MaterialDef),
}

impl Default for MaterialRef {
    fn default() -> Self {
        Self::Inline(MaterialDef::Lambertian(LambertianDef {
            albedo: [0.8, 0.8, 0.8],
        }))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InstanceDef {
    #[serde(flatten)]
    pub shape: ShapeDef,
    #[serde(flatten, default)]
    pub material: MaterialRef,
    #[serde(default)]
    pub transform: Frame<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LightDef {
    Point {
        position: [f64; 3],
        intensity: [f32; 3],
    },
    Directional {
        direction: [f64; 3],
        irradiance: [f32; 3],
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneDef {
    #[serde(default)]
    pub render_config: RenderConfig,
    #[serde(default = "default_camera")]
    pub camera: CameraDef,
    #[serde(default = "default_background")]
    pub background: [f32; 3],
    #[serde(default)]
    pub materials: BTreeMap<String, MaterialDef>,
    #[serde(default)]
    pub instances: Vec<InstanceDef>,
    #[serde(default)]
    pub lights: Vec<LightDef>,
}

fn default_background() -> [f32; 3] {
    [0.0, 0.0, 0.0]
}

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    UnsupportedExtension(String),
    Toml(toml::de::Error),
    Json(serde_json::Error),
    Bson(bson::error::Error),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "failed to read scene file: {e}"),
            Self::UnsupportedExtension(ext) => {
                write!(f, "unsupported scene file extension: '{ext}'")
            }
            Self::Toml(e) => write!(f, "TOML parse error: {e}"),
            Self::Json(e) => write!(f, "JSON parse error: {e}"),
            Self::Bson(e) => write!(f, "BSON decode error: {e}"),
        }
    }
}

impl std::error::Error for LoadError {}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

impl SceneDef {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, LoadError> {
        let path = path.as_ref();
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        match ext.as_str() {
            "toml" => {
                let text = fs::read_to_string(path)?;
                toml::from_str(&text).map_err(LoadError::Toml)
            }
            "json" => {
                let text = fs::read_to_string(path)?;
                serde_json::from_str(&text).map_err(LoadError::Json)
            }
            "bson" => {
                let bytes = fs::read(path)?;
                bson::deserialize_from_slice(&bytes).map_err(LoadError::Bson)
            }
            other => Err(LoadError::UnsupportedExtension(other.to_string())),
        }
    }
}

impl Default for SceneDef {
    fn default() -> Self {
        let mut materials = BTreeMap::new();
        materials.insert(
            "floor".to_string(),
            MaterialDef::Lambertian(LambertianDef {
                albedo: [0.75, 0.75, 0.78],
            }),
        );
        materials.insert(
            "terracotta".to_string(),
            MaterialDef::Lambertian(LambertianDef {
                albedo: [0.85, 0.32, 0.22],
            }),
        );
        materials.insert(
            "chrome".to_string(),
            MaterialDef::Mirror(MirrorDef {
                reflectance: [0.92, 0.94, 0.96],
            }),
        );

        Self {
            render_config: RenderConfig::default(),
            camera: default_camera(),
            background: [0.04, 0.06, 0.10],
            materials,
            instances: vec![
                InstanceDef {
                    shape: ShapeDef::Plane(Plane {}),
                    material: MaterialRef::Named {
                        material: "floor".to_string(),
                    },
                    transform: Frame::identity(),
                },
                InstanceDef {
                    shape: ShapeDef::Sphere(Sphere { radius: 1.0 }),
                    material: MaterialRef::Named {
                        material: "terracotta".to_string(),
                    },
                    transform: Frame {
                        position: Translation {
                            offset: Vector3::new(-1.15, 1.0, 0.0),
                        },
                        orientation: Rotation::identity(),
                        stretch: Stretch::identity(),
                    },
                },
                InstanceDef {
                    shape: ShapeDef::Sphere(Sphere { radius: 1.0 }),
                    material: MaterialRef::Named {
                        material: "chrome".to_string(),
                    },
                    transform: Frame {
                        position: Translation {
                            offset: Vector3::new(1.15, 1.0, -0.35),
                        },
                        orientation: Rotation::identity(),
                        stretch: Stretch::identity(),
                    },
                },
                InstanceDef {
                    shape: ShapeDef::Sphere(Sphere { radius: 0.45 }),
                    material: MaterialRef::Inline(MaterialDef::Emissive(EmissiveDef {
                        radiance: [12.0, 11.0, 9.5],
                        two_sided: false,
                    })),
                    transform: Frame {
                        position: Translation {
                            offset: Vector3::new(0.0, 3.6, 0.5),
                        },
                        orientation: Rotation::identity(),
                        stretch: Stretch::identity(),
                    },
                },
            ],
            lights: vec![LightDef::Point {
                position: [3.0, 4.5, 3.5],
                intensity: [28.0, 26.0, 24.0],
            }],
        }
    }
}
