use glam::Vec3;

use crate::ray::Ray;

#[derive(Copy, Clone, Debug)]
pub struct BoundingSphere {
    pub center: Vec3,
    pub radius: f32,
}

impl BoundingSphere {
    pub fn miss(&self, ray: Ray) -> bool {
        // Distance from the closest point on the line to the sphere.
        let d = (self.center - ray.origin())
            .cross(ray.direction().normalize())
            .length();

        // If said distance never goes below the radius, we know for sure
        // it never intersects.
        d > self.radius
    }

    pub fn hit(&self, ray: Ray) -> bool {
        !self.miss(ray)
    }
}
