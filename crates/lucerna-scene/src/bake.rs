// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::HashMap;
use std::fmt;

use crate::{CameraDef, LightDef, MaterialRef, SceneDef};
use glam::{Affine3A, Mat3, Mat4, Vec3};
use lucerna_math::{Frame, Spectrum};
use lucerna_render::media::homogenous_media::HomogeneousMedium;
use lucerna_render::media::media_stack::{MediumId, VACUUM_MEDIUM};
use lucerna_render::{
    Bsdf, Camera, DirectionalLight, EmissiveInstance, EmittanceSampler, Instance, MaterialDef,
    PinHoleCamera, PointLight, RenderSnapshot, RenderTransform, Shape,
};
use nalgebra::Matrix4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BakeError {
    UnknownMaterial { instance_index: usize, name: String },
    NonInvertibleTransform { instance_index: usize },
    NonRigidCameraTransform,
    ZeroDirectionalLight { light_index: usize },
}

impl fmt::Display for BakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownMaterial {
                instance_index,
                name,
            } => {
                write!(
                    f,
                    "instance {instance_index} references unknown material '{name}'"
                )
            }
            Self::NonInvertibleTransform { instance_index } => {
                write!(
                    f,
                    "instance {instance_index} has a singular (non-invertible) transform"
                )
            }
            Self::NonRigidCameraTransform => {
                write!(
                    f,
                    "camera transform cannot contain shear or non-uniform stretch"
                )
            }
            Self::ZeroDirectionalLight { light_index } => {
                write!(
                    f,
                    "directional light {light_index} cannot have a zero direction vector"
                )
            }
        }
    }
}

impl std::error::Error for BakeError {}

pub fn bake_scene<S: Spectrum + 'static>(
    scene: &SceneDef,
    _frame_time: f64,
) -> Result<RenderSnapshot<S>, BakeError> {
    let camera = bake_camera(&scene.camera)?;

    let mut materials: Vec<Box<dyn Bsdf<S>>> = Vec::with_capacity(scene.materials.len());
    let mut mat_lookup: HashMap<&str, (u32, &MaterialDef)> =
        HashMap::with_capacity(scene.materials.len());

    for (name, mat_def) in &scene.materials {
        let id = materials.len() as u32;
        materials.push(mat_def.into());
        mat_lookup.insert(name.as_str(), (id, mat_def));
    }

    let mut shapes: Vec<Box<dyn Shape>> = Vec::with_capacity(scene.instances.len());
    let mut bounded_instances = Vec::new();
    let mut unbounded_instances = Vec::new();
    let mut area_lights = Vec::new();

    for (idx, inst_def) in scene.instances.iter().enumerate() {
        let (material_id, resolved_mat_def) = match &inst_def.material {
            MaterialRef::Named { material } => {
                *mat_lookup
                    .get(material.as_str())
                    .ok_or_else(|| BakeError::UnknownMaterial {
                        instance_index: idx,
                        name: material.clone(),
                    })?
            }
            MaterialRef::Inline(mat_def) => {
                let id = materials.len() as u32;
                materials.push(mat_def.into());
                (id, mat_def)
            }
        };

        let transform =
            bake_transform(&inst_def.transform).ok_or(BakeError::NonInvertibleTransform {
                instance_index: idx,
            })?;

        let shape_id = shapes.len() as u32;
        let shape: Box<dyn Shape> = inst_def.shape.clone().into();
        let is_bounded = shape.bounds().is_some();
        let local_area = shape.area();
        shapes.push(shape);

        let instance = Instance {
            shape_id,
            material_id,
            transform,
            linear_velocity: Vec3::ZERO,
        };

        if is_bounded {
            let bounded_idx = bounded_instances.len() as u32;
            bounded_instances.push(instance);

            if let MaterialDef::Emissive(em) = resolved_mat_def {
                let has_emission =
                    em.radiance[0] > 0.0 || em.radiance[1] > 0.0 || em.radiance[2] > 0.0;
                if has_emission && local_area > 0.0 {
                    let world_area = local_area * transform_area_scale(&transform);
                    area_lights.push(EmissiveInstance {
                        instance_index: bounded_idx,
                        world_area,
                    });
                }
            }
        } else {
            unbounded_instances.push(instance);
        }
    }

    let mut point_lights = Vec::new();
    let mut directional_lights = Vec::new();

    for (light_idx, light_def) in scene.lights.iter().enumerate() {
        match *light_def {
            LightDef::Point {
                position,
                intensity,
            } => {
                point_lights.push(PointLight {
                    position: Vec3::new(position[0] as f32, position[1] as f32, position[2] as f32),
                    intensity: S::from_linear_rgb(Vec3::from_array(intensity)),
                });
            }
            LightDef::Directional {
                direction,
                irradiance,
            } => {
                let dir = Vec3::new(
                    direction[0] as f32,
                    direction[1] as f32,
                    direction[2] as f32,
                );
                if dir.length_squared() <= 1e-12 {
                    return Err(BakeError::ZeroDirectionalLight {
                        light_index: light_idx,
                    });
                }
                directional_lights.push(DirectionalLight {
                    direction: dir.normalize(),
                    irradiance: S::from_linear_rgb(Vec3::from_array(irradiance)),
                });
            }
        }
    }

    let emittance = EmittanceSampler {
        point_lights,
        directional_lights,
        area_lights,
    };

    let environment = S::from_linear_rgb(Vec3::from_array(scene.background));

    // Index 0 is reserved for VACUUM_MEDIUM (ior = 1.0, no absorption, priority = 0).
    let media: Vec<HomogeneousMedium<S>> = vec![HomogeneousMedium {
        ior: 1.0,
        sigma_a: S::ZERO,
        priority: 0,
    }];
    let initial_media: Vec<MediumId> = vec![VACUUM_MEDIUM];

    Ok(RenderSnapshot {
        camera,
        shapes,
        materials,
        bounded_instances,
        unbounded_instances,
        emittance,
        environment,
        media,
        initial_media,
    })
}

fn bake_camera(desc: &CameraDef) -> Result<Box<dyn Camera>, BakeError> {
    match desc {
        CameraDef::PinHole {
            transform,
            vertical_fov_deg,
            near,
            far,
        } => {
            let RenderTransform::Rigid { to_world, .. } =
                bake_transform(transform).ok_or(BakeError::NonRigidCameraTransform)?
            else {
                return Err(BakeError::NonRigidCameraTransform);
            };
            Ok(Box::new(PinHoleCamera::new(
                to_world,
                *vertical_fov_deg,
                *near,
                *far,
            )))
        }
    }
}

fn bake_transform(frame: &Frame<f64>) -> Option<RenderTransform> {
    let m64: Matrix4<f64> = frame.to_matrix();
    let m_inv64: Matrix4<f64> = m64.try_inverse()?;

    let to_world = mat4_f64_to_glam(&m64);
    let to_local = mat4_f64_to_glam(&m_inv64);

    let linear = Mat3::from_mat4(to_world);
    let ortho_err = (linear.transpose() * linear - Mat3::IDENTITY).abs_diff_eq(Mat3::ZERO, 1e-5);

    if ortho_err && linear.determinant() > 0.0 {
        Some(RenderTransform::Rigid {
            to_local: Affine3A::from_mat4(to_local),
            to_world: Affine3A::from_mat4(to_world),
        })
    } else {
        let normal_to_world = Mat3::from_mat4(to_local).transpose();
        Some(RenderTransform::Affine {
            to_local,
            to_world,
            normal_to_world,
        })
    }
}

#[inline]
fn transform_area_scale(transform: &RenderTransform) -> f32 {
    match *transform {
        RenderTransform::Rigid { .. } => 1.0,
        RenderTransform::Affine { to_world, .. } => {
            let c0 = to_world.x_axis.truncate();
            let c1 = to_world.y_axis.truncate();
            let c2 = to_world.z_axis.truncate();
            let area_sq = (c0.cross(c1).length_squared()
                + c1.cross(c2).length_squared()
                + c2.cross(c0).length_squared())
                / 3.0;
            area_sq.sqrt().max(1e-6)
        }
    }
}

#[inline]
fn mat4_f64_to_glam(m: &Matrix4<f64>) -> Mat4 {
    let mut cols = [0.0f32; 16];
    for (dst, &src) in cols.iter_mut().zip(m.as_slice().iter()) {
        *dst = src as f32;
    }
    Mat4::from_cols_array(&cols)
}
