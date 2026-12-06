use glam::{EulerRot, Mat4, Quat, Vec3};

use crate::{
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape, bounding_sphere::BoundingSphere},
};

pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

impl Plane {
    const EPSILON: f32 = 0.001;
}

#[allow(unused)]
impl Plane {
    fn get_position(&self) -> Vec3 {
        self.point
    }

    fn set_position(&mut self, position: Vec3) {
        self.point = position;
    }

    fn get_rotation(&self) -> Vec3 {
        // The reference plane passes through the origin with normal +Y.
        let rotation = Quat::from_rotation_arc(Vec3::Y, self.normal.normalize());
        let (x, y, z) = rotation.to_euler(EulerRot::XYZ);
        Vec3::new(x, y, z)
    }

    fn set_rotation(&mut self, rotation: Vec3) {
        let rotation = Quat::from_euler(EulerRot::XYZ, rotation.x, rotation.y, rotation.z);
        self.normal = rotation * Vec3::Y;
    }

    fn get_scale(&self) -> Vec3 {
        Vec3::ONE
    }

    fn set_scale(&mut self, _scale: Vec3) {
        // No point scaling an infinite plane.
    }
}

impl Shape for Plane {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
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
            uv: None,
            point: ray.lerp(t),
            normal: n,
            material: &self.material,
        })
    }

    fn transform(&mut self, transformation: Mat4) {
        self.point = transformation.transform_point3(self.point);
        self.normal = transformation
            .inverse()
            .transpose()
            .transform_vector3(self.normal)
            .normalize();
    }

    fn caustic_bounds(&self) -> Option<BoundingSphere> {
        if self.material.reflectivity <= 0.0 {
            None
        } else {
            Some(BoundingSphere {
                center: self.point,
                radius: f32::INFINITY,
            })
        }
    }
}
