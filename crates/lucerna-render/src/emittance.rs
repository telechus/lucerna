// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/emittance.rs

use glam::{Vec2, Vec3};
use lucerna_math::Spectrum;

use crate::render_snapshot::RenderSnapshot;

#[derive(Copy, Clone, Debug)]
pub struct PointLight<S: Spectrum> {
    pub position: Vec3,
    pub intensity: S,
}

#[derive(Copy, Clone, Debug)]
pub struct DirectionalLight<S: Spectrum> {
    /// Unit direction *from* the light toward the scene.
    pub direction: Vec3,
    pub irradiance: S,
}

#[derive(Copy, Clone, Debug)]
pub struct EmissiveInstance {
    pub instance_index: u32,
    pub world_area: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct LightSample<S: Spectrum> {
    /// Unit direction from shading point toward the emitter.
    pub wi: Vec3,
    /// Distance to emitter (`f32::INFINITY` for directional lights).
    pub distance: f32,
    /// Incident radiance `L_e` arriving along `-wi`.
    pub li: S,
    /// Solid-angle PDF `p(wi)` (`1.0` for Dirac delta lights).
    pub pdf_omega: f32,
    pub is_delta: bool,
}

#[derive(Clone, Debug)]
pub struct EmittanceSampler<S: Spectrum> {
    pub point_lights: Vec<PointLight<S>>,
    pub directional_lights: Vec<DirectionalLight<S>>,
    pub area_lights: Vec<EmissiveInstance>,
}

impl<S: Spectrum> Default for EmittanceSampler<S> {
    fn default() -> Self {
        Self {
            point_lights: Vec::new(),
            directional_lights: Vec::new(),
            area_lights: Vec::new(),
        }
    }
}

impl<S: Spectrum> EmittanceSampler<S> {
    #[inline]
    pub fn total_lights(&self) -> usize {
        self.point_lights.len() + self.directional_lights.len() + self.area_lights.len()
    }

    /// Evaluates the solid-angle PDF of sampling `wi` on a hit emissive instance (for Milestone 4 MIS).
    pub fn pdf_li(&self, dist_sq: f32, cos_light: f32, world_area: f32) -> f32 {
        let total = self.total_lights();
        if total == 0 || cos_light <= 0.0 || world_area <= 0.0 {
            return 0.0;
        }
        let pdf_select = 1.0 / (total as f32);
        let pdf_area = 1.0 / world_area;
        pdf_select * pdf_area * (dist_sq / cos_light)
    }

    /// Samples one emitter (point, directional, or geometric area) for direct illumination / NEE.
    pub fn sample_li(
        &self,
        snapshot: &RenderSnapshot<S>,
        ref_point: Vec3,
        u_select: f32,
        u_surface: Vec2,
    ) -> Option<LightSample<S>> {
        let n_point = self.point_lights.len();
        let n_dir = self.directional_lights.len();
        let n_area = self.area_lights.len();
        let total = n_point + n_dir + n_area;
        if total == 0 {
            return None;
        }

        let idx = ((u_select * total as f32) as usize).min(total - 1);
        let pdf_select = 1.0 / (total as f32);

        if idx < n_point {
            let light = &self.point_lights[idx];
            let to_light = light.position - ref_point;
            let dist_sq = to_light.length_squared();
            if dist_sq <= 0.0 {
                return None;
            }
            let dist = dist_sq.sqrt();
            Some(LightSample {
                wi: to_light / dist,
                distance: dist,
                li: light.intensity * (1.0 / dist_sq),
                pdf_omega: pdf_select,
                is_delta: true,
            })
        } else if idx < n_point + n_dir {
            let light = &self.directional_lights[idx - n_point];
            Some(LightSample {
                wi: -light.direction.normalize(),
                distance: f32::INFINITY,
                li: light.irradiance,
                pdf_omega: pdf_select,
                is_delta: true,
            })
        } else {
            let emitter = &self.area_lights[idx - n_point - n_dir];
            let inst = &snapshot.bounded_instances[emitter.instance_index as usize];
            let shape = &snapshot.shapes[inst.shape_id as usize];
            let bsdf = &snapshot.materials[inst.material_id as usize];

            let mut surf = shape.sample_surface(u_surface)?;
            inst.transform.hit_to_world(&mut surf.point);

            let to_light = surf.point.position - ref_point;
            let dist_sq = to_light.length_squared();
            if dist_sq <= 0.0 {
                return None;
            }
            let dist = dist_sq.sqrt();
            let wi = to_light / dist;

            let cos_light = surf.point.normal.dot(-wi);
            if cos_light <= 0.0 {
                return None;
            }

            let li = bsdf.emit(&surf.point, -wi);
            if li.is_black() {
                return None;
            }

            let pdf_omega = self.pdf_li(dist_sq, cos_light, emitter.world_area);
            if pdf_omega <= 0.0 {
                return None;
            }

            Some(LightSample {
                wi,
                distance: dist,
                li,
                pdf_omega,
                is_delta: false,
            })
        }
    }
}
