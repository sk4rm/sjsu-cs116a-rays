use glam::Vec3;

use crate::{
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    const EPSILON: f32 = 0.001;
}

impl Shape for Plane {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let dn = ray.direction().dot(self.normal);
        if dn.abs() < Plane::EPSILON {
            return None;
        }

        let ae = self.point - ray.origin();
        let aen = ae.dot(self.normal);

        let t = aen / dn;
        if t < t_min || t > t_max {
            return None;
        }

        let n = if dn < 0.0 { self.normal } else { -self.normal };

        Some(Hit {
            t,
            point: ray.lerp(t),
            normal: n,
            material: self.material,
        })
    }
}
