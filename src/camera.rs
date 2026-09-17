use glam::Vec3;

use crate::ray::Ray;

pub struct Camera {
    basis: Vec3,
}

impl Camera {
    pub fn new(eye_position: Vec3, target_position: Vec3, aspect: f32, fov_rad: f32) -> Self {
        todo!()
    }

    pub fn screen_to_ray(s: f32, t: f32) -> Ray {
        todo!()
    }
}
