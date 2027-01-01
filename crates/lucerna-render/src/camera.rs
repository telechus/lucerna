// SPDX-License-Identifier: GPL-3.0-or-later
// lucerna-render/src/camera.rs

use crate::geometry::Ray;
use glam::{Affine3A, Vec2, Vec3};

#[derive(Copy, Clone, Debug)]
pub struct CameraSample {
    /// Sub-pixel sensor position in [0.0, 1.0)^2 (use (0.5, 0.5) for pixel center).
    pub film_uv: Vec2,
    /// Aperture sample in [0.0, 1.0)^2 for depth-of-field (unused by pinhole).
    pub lens_uv: Vec2,
    /// Normalized shutter time in [0.0, 1.0] (0.0 = shutter open, 1.0 = shutter close).
    pub time: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct CameraRay {
    pub ray: Ray,
    /// Radiometric importance weight (1.0 for standard pinhole).
    pub weight: f32,
}

pub trait Camera: Send + Sync {
    /// Generates a world-space ray for pixel (px, py) given resolution (width, height).
    fn generate_ray(
        &self,
        px: u32,
        py: u32,
        width: u32,
        height: u32,
        sample: CameraSample,
    ) -> CameraRay;
}

#[derive(Clone, Debug)]
pub struct PinHoleCamera {
    /// Camera-to-world rigid transform (+X right, +Y up, -Z forward).
    pub to_world: Affine3A,
    /// Vertical field of view in radians.
    pub vertical_fov_rad: f32,
    /// Near/far clipping distances.
    pub near: f32,
    pub far: f32,
}

impl PinHoleCamera {
    pub fn new(to_world: Affine3A, vertical_fov_deg: f32, near: f32, far: f32) -> Self {
        Self {
            to_world,
            vertical_fov_rad: vertical_fov_deg.to_radians(),
            near,
            far,
        }
    }
}

impl Camera for PinHoleCamera {
    #[inline]
    fn generate_ray(
        &self,
        px: u32,
        py: u32,
        width: u32,
        height: u32,
        sample: CameraSample,
    ) -> CameraRay {
        let aspect = (width as f32) / (height as f32);
        let half_height = (0.5 * self.vertical_fov_rad).tan();
        let half_width = aspect * half_height;

        // NDC in [-1, 1], flipping Y so py = 0 is top of image
        let ndc_x = ((px as f32 + sample.film_uv.x) / (width as f32)) * 2.0 - 1.0;
        let ndc_y = 1.0 - ((py as f32 + sample.film_uv.y) / (height as f32)) * 2.0;

        let local_dir = Vec3::new(ndc_x * half_width, ndc_y * half_height, -1.0).normalize();
        let world_origin = self.to_world.translation.into();
        let world_dir = self.to_world.transform_vector3(local_dir).normalize();

        CameraRay {
            ray: Ray {
                origin: world_origin,
                direction: world_dir,
                t_min: self.near,
                t_max: self.far,
            },
            weight: 1.0,
        }
    }
}
