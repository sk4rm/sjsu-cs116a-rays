mod plane;
mod sphere;

pub use plane::Plane;
pub use sphere::Sphere;

use glam::Vec3;

use crate::{material::Material, ray::Ray};

pub trait Shape {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit>;
    fn get_position(&self) -> Vec3;
    fn set_position(&mut self, position: Vec3);
    /// Euler angles in radians.
    fn get_rotation(&self) -> Vec3;
    fn set_rotation(&mut self, rotation: Vec3);
    fn get_scale(&self) -> Vec3;
    fn set_scale(&mut self, scale: Vec3);
}

#[derive(Debug)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}
