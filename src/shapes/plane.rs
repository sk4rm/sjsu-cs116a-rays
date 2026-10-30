use glam::{EulerRot, Mat4, Quat, Vec3};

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

    fn transform(&mut self, transformation: Mat4) {
        self.point = transformation.transform_point3(self.point);
        self.normal = transformation
            .inverse()
            .transpose()
            .transform_vector3(self.normal)
            .normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Color;
    use glam::vec3;

    fn assert_vec(actual: Vec3, expected: Vec3) {
        assert!(
            (actual - expected).length() < 1e-5,
            "{actual:?} != {expected:?}"
        );
    }

    fn assert_color(actual: Color, expected: Color) {
        assert_vec(
            vec3(actual.r, actual.g, actual.b),
            vec3(expected.r, expected.g, expected.b),
        );
    }

    fn matte(color: Color) -> Material {
        Material {
            diffuse: color,
            specular: Color::BLACK,
            phong_exponent: 16.0,
        }
    }

    fn plane() -> Plane {
        Plane {
            point: Vec3::ZERO,
            normal: Vec3::Y,
            material: matte(Color::OIL_3),
        }
    }

    #[test]
    fn plane_transform_preserves_surface_and_unit_normal() {
        let mut plane = plane();
        plane.point = vec3(1.0, 2.0, 3.0);
        plane.normal = vec3(1.0, 1.0, 0.0).normalize();
        let tangent = vec3(1.0, -1.0, 0.0);
        let transformation = Mat4::from_scale_rotation_translation(
            vec3(2.0, 3.0, 4.0),
            Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            vec3(5.0, 6.0, 7.0),
        );
        let surface_point = transformation.transform_point3(plane.point + tangent);
        plane.transform(transformation);
        assert_vec(plane.point, vec3(-1.0, 8.0, 19.0));
        assert_vec(plane.normal, vec3(-1.0 / 3.0, 0.5, 0.0).normalize());
        assert!((surface_point - plane.point).dot(plane.normal).abs() < 1e-5);
        let hit = plane
            .hit(
                Ray::new(surface_point + 2.0 * plane.normal, -plane.normal),
                0.0,
                10.0,
            )
            .unwrap();
        assert!((hit.t - 2.0).abs() < 1e-5);
        assert_vec(hit.point, surface_point);
        assert_vec(hit.normal, plane.normal);
    }

    #[test]
    fn plane_accessors_update_geometry_used_by_hit() {
        let mut plane = plane();
        let point = vec3(2.0, 3.0, 4.0);
        plane.set_position(point);
        plane.set_rotation(vec3(0.0, 0.0, std::f32::consts::FRAC_PI_2));
        plane.set_scale(Vec3::splat(2.0));
        assert_vec(plane.get_position(), point);
        assert_vec(plane.get_scale(), Vec3::ONE);
        assert_vec(plane.normal, -Vec3::X);
        let hit = plane
            .hit(Ray::new(point - 3.0 * Vec3::X, Vec3::X), 0.0, 10.0)
            .unwrap();
        assert!((hit.t - 3.0).abs() < 1e-5);
        assert_vec(hit.point, point);
        assert_vec(hit.normal, -Vec3::X);
    }

    #[test]
    fn plane_accessors_round_trip_preserves_point_and_normal_direction() {
        for normal in [Vec3::Y, -Vec3::Y, Vec3::X, Vec3::Z, vec3(1.0, 2.0, 3.0)] {
            let mut original = plane();
            original.point = vec3(2.0, 3.0, 4.0);
            original.normal = normal;
            assert_vec(original.get_scale(), Vec3::ONE);
            let mut restored = plane();
            restored.set_position(original.get_position());
            restored.set_rotation(original.get_rotation());
            restored.set_scale(original.get_scale());
            assert_vec(restored.point, original.point);
            assert_vec(restored.normal, original.normal.normalize());
        }
    }

    #[test]
    fn plane_hits_from_both_sides_and_faces_normal_toward_ray() {
        let plane = plane();
        for sign in [-1.0, 1.0] {
            let ray = Ray::new(vec3(2.0, 4.0 * sign, 3.0), -2.0 * sign * Vec3::Y);
            let hit = plane.hit(ray, 0.0, 10.0).unwrap();
            assert_eq!(hit.t, 2.0);
            assert_vec(hit.point, vec3(2.0, 0.0, 3.0));
            assert_vec(hit.normal, sign * Vec3::Y);
            assert_color(hit.material.diffuse, Color::OIL_3);
        }
    }

    #[test]
    fn plane_rejects_parallel_and_nearly_parallel_rays() {
        for direction in [Vec3::X, vec3(1.0, -0.0005, 0.0), vec3(1.0, 0.0005, 0.0)] {
            assert!(
                plane()
                    .hit(Ray::new(Vec3::Y, direction), 0.0, 10000.0)
                    .is_none()
            );
        }
    }

    #[test]
    fn plane_obeys_clip_bounds_including_endpoints() {
        let plane = plane();
        let ray = Ray::new(2.0 * Vec3::Y, -Vec3::Y);
        assert_eq!(plane.hit(ray, 2.0, 2.0).unwrap().t, 2.0);
        assert!(plane.hit(ray, 0.0, 1.9).is_none());
        assert!(plane.hit(ray, 2.1, 10.0).is_none());
        assert!(plane.hit(Ray::new(Vec3::Y, Vec3::Y), 0.0, 10.0).is_none());
    }
}
