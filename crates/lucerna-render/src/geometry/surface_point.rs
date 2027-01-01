// SPDX-License-Identifier: GPL-3.0-or-later
// crates/lucerna-render/src/geometry/hit.rs

use glam::{Vec2, Vec3};

#[derive(Copy, Clone, Debug)]
pub struct SurfacePoint {
    pub t: f32,
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    pub dp_du: Vec3,
    pub dp_dv: Vec3,
    pub face_id: u8,
}
