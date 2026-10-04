use glam::Vec3;

use crate::{
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub material: Material,
}

impl Shape for Sphere {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let ec = ray.origin() - self.center;
        let a = ray.direction().dot(ray.direction()); // A
        let b = 2.0 * ray.direction().dot(ec); // B
        let c = ec.dot(ec) - self.radius * self.radius; // C
        let disc = b * b - 4.0 * a * c;

        if disc < 0.0 {
            return None; // the ray misses
        }

        let sq = disc.sqrt();

        let mut t = (-b - sq) / (2.0 * a); // near root first

        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // ...else the far root

            if t < t_min || t > t_max {
                return None;
            }
        }

        let point = ray.origin() + t * ray.direction();
        let normal = (point - self.center) / self.radius;

        Some(Hit {
            t,
            point,
            normal,
            material: self.material,
        })
    }
}
