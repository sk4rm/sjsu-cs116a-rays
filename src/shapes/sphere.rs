use std::f32::consts::PI;

use glam::{Mat4, Vec3};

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

#[allow(unused)]
impl Sphere {
    fn get_position(&self) -> Vec3 {
        self.center
    }

    fn set_position(&mut self, position: Vec3) {
        self.center = position;
    }

    fn get_rotation(&self) -> Vec3 {
        Vec3::ZERO
    }

    fn set_rotation(&mut self, _rotation: Vec3) {
        // No point rotating sphere when it has infinite axes of symmetry.
    }

    fn get_scale(&self) -> Vec3 {
        Vec3::splat(self.radius)
    }

    fn set_scale(&mut self, scale: Vec3) {
        self.radius = scale.x;
    }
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
            front_face: true,
            material: &self.material,
        })
    }

    fn transform(&mut self, transformation: Mat4) {
        self.center = transformation.transform_point3(self.center);
        // Like set_scale, use the X-axis scale because a sphere has one radius.
        self.radius *= transformation.transform_vector3(Vec3::X).length();
    }
}
