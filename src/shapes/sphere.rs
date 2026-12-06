use std::f32::consts::PI;

use glam::{Mat4, Vec3};

use crate::{
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape, bounding_sphere::BoundingSphere},
};

#[derive(Debug)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub material: Material,
}

impl Shape for Sphere {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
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

        // Polar angle / latitude
        let theta = normal.y.clamp(-1.0, 1.0).acos();
        // Azimuthal angle / longitude
        let phi = normal.x.atan2(normal.z);

        let u = phi / (2.0 * PI) + 0.5;
        let v = theta / PI;

        Some(Hit {
            t,
            uv: Some((u, v)),
            point,
            normal,
            material: &self.material,
        })
    }

    fn transform(&mut self, transformation: Mat4) {
        self.center = transformation.transform_point3(self.center);
        // Like set_scale, use the X-axis scale because a sphere has one radius.
        self.radius *= transformation.transform_vector3(Vec3::X).length();
    }

    fn caustic_bounds(&self) -> Option<BoundingSphere> {
        if self.material.reflectivity <= 0.0 {
            return None;
        }

        Some(BoundingSphere {
            center: self.center,
            radius: self.radius,
        })
    }
}
