use glam::Vec3;

use crate::color::Color;

/// Point light (omni-directional)
pub struct Light {
    pub position: Vec3,
    pub color: Color,
    pub intensity: f32,
}
