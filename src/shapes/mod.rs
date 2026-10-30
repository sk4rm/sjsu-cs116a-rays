mod plane;
mod polymesh;
mod sphere;

#[allow(unused_imports)]
pub use {
    plane::Plane,
    polymesh::{PolyMesh, Triangle, triangle},
    sphere::Sphere,
};

use glam::Vec3;

use crate::{material::Material, ray::Ray};

pub trait Shape {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit>;
}

#[derive(Debug)]
pub struct Hit {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}
