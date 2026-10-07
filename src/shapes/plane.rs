use glam::{EulerRot, Quat, Vec3};

use crate::{
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape, Transform},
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
    fn get_transform(&self) -> Transform {
        // The reference plane passes through the origin with normal +Y.
        let rotation = Quat::from_rotation_arc(Vec3::Y, self.normal.normalize());
        let (x, y, z) = rotation.to_euler(EulerRot::XYZ);
        Transform {
            translate: self.point,
            rotation: Vec3::new(x, y, z),
            scale: Vec3::ONE,
        }
    }

    fn set_transform(&mut self, transform: Transform) {
        let rotation = Quat::from_euler(
            EulerRot::XYZ,
            transform.rotation.x,
            transform.rotation.y,
            transform.rotation.z,
        );
        self.point = transform.translate;
        self.normal = rotation * Vec3::Y;
        // No point scaling an infinite plane.
    }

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
    fn plane_transform_updates_geometry_used_by_hit() {
        let mut plane = plane();
        let point = vec3(2.0, 3.0, 4.0);
        plane.set_transform(Transform {
            translate: point,
            rotation: vec3(0.0, 0.0, std::f32::consts::FRAC_PI_2),
            scale: Vec3::splat(2.0),
        });
        assert_vec(plane.point, point);
        assert_vec(plane.normal, -Vec3::X);
        let hit = plane
            .hit(Ray::new(point - 3.0 * Vec3::X, Vec3::X), 0.0, 10.0)
            .unwrap();
        assert!((hit.t - 3.0).abs() < 1e-5);
        assert_vec(hit.point, point);
        assert_vec(hit.normal, -Vec3::X);
    }

    #[test]
    fn plane_transform_round_trip_preserves_point_and_normal_direction() {
        for normal in [Vec3::Y, -Vec3::Y, Vec3::X, Vec3::Z, vec3(1.0, 2.0, 3.0)] {
            let mut original = plane();
            original.point = vec3(2.0, 3.0, 4.0);
            original.normal = normal;
            let transform = original.get_transform();
            assert_vec(transform.scale, Vec3::ONE);
            let mut restored = plane();
            restored.set_transform(transform);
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
