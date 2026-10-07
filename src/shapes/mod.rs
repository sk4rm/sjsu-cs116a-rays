mod plane;
mod sphere;

pub use plane::Plane;
pub use sphere::Sphere;

use glam::Vec3;

use crate::{material::Material, ray::Ray};

pub trait Shape {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit>;
    fn get_transform(&self) -> Transform;
    fn set_transform(&mut self, transform: Transform);
}

#[derive(Debug)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub translate: Vec3,
    /// Euler angles in radians
    pub rotation: Vec3,
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translate: Vec3::ZERO,
            rotation: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}
