// SPDX-License-Identifier: GPL-3.0-or-later

use crate::camera::Camera;
use crate::environment::Environment;
use crate::geometry::{Ray, Shape, SurfacePoint};
use crate::media::homogenous_media::HomogeneousMedium;
use crate::media::media_stack::MediumId;
use crate::{Bsdf, EmittanceSampler};
use glam::{Affine3A, Mat3, Mat4, Vec3};
use lucerna_math::Spectrum;

/// Compiled spatial transform separating fast rigid transforms from general affine transforms.
#[derive(Copy, Clone, Debug)]
pub enum RenderTransform {
    Rigid {
        to_local: Affine3A,
        to_world: Affine3A,
    },
    Affine {
        to_local: Mat4,
        to_world: Mat4,
        /// Transpose of inverse upper-3x3 for covariant normal transformation.
        normal_to_world: Mat3,
    },
}

impl RenderTransform {
    #[inline]
    pub fn ray_to_local(&self, ray: &Ray) -> Ray {
        match *self {
            Self::Rigid { to_local, .. } => Ray {
                origin: to_local.transform_point3(ray.origin),
                direction: to_local.transform_vector3(ray.direction),
                t_min: ray.t_min,
                t_max: ray.t_max,
            },
            Self::Affine { to_local, .. } => Ray {
                origin: to_local.transform_point3(ray.origin),
                direction: to_local.transform_vector3(ray.direction),
                t_min: ray.t_min,
                t_max: ray.t_max,
            },
        }
    }

    #[inline]
    pub fn hit_to_world(&self, hit: &mut SurfacePoint) {
        match *self {
            Self::Rigid { to_world, .. } => {
                hit.position = to_world.transform_point3(hit.position);
                hit.normal = to_world.transform_vector3(hit.normal).normalize();
                hit.dp_du = to_world.transform_vector3(hit.dp_du);
                hit.dp_dv = to_world.transform_vector3(hit.dp_dv);
            }
            Self::Affine {
                to_world,
                normal_to_world,
                ..
            } => {
                hit.position = to_world.transform_point3(hit.position);
                hit.normal = (normal_to_world * hit.normal).normalize();
                hit.dp_du = to_world.transform_vector3(hit.dp_du);
                hit.dp_dv = to_world.transform_vector3(hit.dp_dv);
            }
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Instance {
    pub shape_id: u32,
    pub material_id: u32,
    pub transform: RenderTransform,
    /// Optional shutter-end velocity for Frame<Dual64> motion blur (zero when static).
    pub linear_velocity: Vec3,
}

pub struct WorldHit {
    pub surface_point: SurfacePoint,
    pub instance_id: u32,
    pub material_id: u32,
}

pub struct RenderSnapshot<S: Spectrum> {
    pub camera: Box<dyn Camera>,
    pub shapes: Vec<Box<dyn Shape>>,
    pub materials: Vec<Box<dyn Bsdf<S>>>,
    pub bounded_instances: Vec<Instance>,
    /// Unbounded primitives (e.g., infinite Planes) tested outside the BVH.
    pub unbounded_instances: Vec<Instance>,
    pub emittance: EmittanceSampler<S>,
    pub environment: Box<dyn Environment<S>>,
    pub media: Vec<HomogeneousMedium<S>>,
    pub initial_media: Vec<MediumId>,
}

impl<S: Spectrum> RenderSnapshot<S> {
    /// Linear scene intersection for Milestone 2 (replaced by SAH BVH traversal in Milestone 4).
    pub fn intersect(&self, ray: &Ray) -> Option<WorldHit> {
        let mut closest_t = ray.t_max;
        let mut best: Option<WorldHit> = None;

        let all_instances = self
            .bounded_instances
            .iter()
            .chain(self.unbounded_instances.iter());
        for (idx, inst) in all_instances.enumerate() {
            let mut local_ray = inst.transform.ray_to_local(ray);
            local_ray.t_max = closest_t;

            if let Some(mut hit) = self.shapes[inst.shape_id as usize].intersect(&local_ray) {
                closest_t = hit.t;
                inst.transform.hit_to_world(&mut hit);
                best = Some(WorldHit {
                    surface_point: hit,
                    instance_id: idx as u32,
                    material_id: inst.material_id,
                });
            }
        }
        best
    }

    pub fn occluded(&self, ray: &Ray) -> bool {
        let all_instances = self
            .bounded_instances
            .iter()
            .chain(self.unbounded_instances.iter());
        for inst in all_instances {
            let local_ray = inst.transform.ray_to_local(ray);
            if self.shapes[inst.shape_id as usize].occluded(&local_ray) {
                return true;
            }
        }
        false
    }
}
