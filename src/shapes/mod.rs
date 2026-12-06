pub(crate) mod bounding_sphere;
mod gem;
mod plane;
mod polymesh;
mod sphere;

#[allow(unused_imports)]
pub use {gem::*, plane::*, polymesh::*, sphere::*};

use glam::{Mat4, Vec3};

use crate::{material::Material, ray::Ray, shapes::bounding_sphere::BoundingSphere};

pub trait Shape: Send + Sync {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>>;

    #[allow(unused)]
    fn transform(&mut self, transformation: Mat4);

    /// Returns a bounding sphere.
    fn caustic_bounds(&self) -> Option<BoundingSphere>;
}

#[derive(Debug, Clone, Copy)]
pub struct Hit<'a> {
    pub t: f32,
    pub uv: Option<(f32, f32)>,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: &'a Material,
}
