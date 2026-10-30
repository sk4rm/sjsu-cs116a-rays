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

    fn transform(&mut self, transformation: Mat4) {
        self.center = transformation.transform_point3(self.center);
        // Like set_scale, use the X-axis scale because a sphere has one radius.
        self.radius *= transformation.transform_vector3(Vec3::X).length();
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

    fn sphere(center: Vec3, color: Color) -> Sphere {
        Sphere {
            center,
            radius: 1.0,
            material: matte(color),
        }
    }

    #[test]
    fn sphere_transform_updates_center_radius_and_hits() {
        let mut sphere = sphere(Vec3::X, Color::WHITE);
        let transformation = Mat4::from_scale_rotation_translation(
            Vec3::splat(-2.0),
            glam::Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            vec3(3.0, 4.0, 5.0),
        );
        sphere.transform(transformation);
        assert_vec(sphere.center, vec3(3.0, 2.0, 5.0));
        assert!((sphere.radius - 2.0).abs() < 1e-5);
        let hit = sphere
            .hit(Ray::new(sphere.center + 5.0 * Vec3::Z, -Vec3::Z), 0.0, 10.0)
            .unwrap();
        assert!((hit.t - 3.0).abs() < 1e-5);
        assert_vec(hit.normal, Vec3::Z);

        sphere.transform(Mat4::from_scale(vec3(3.0, 4.0, 5.0)));
        assert_vec(sphere.center, vec3(9.0, 8.0, 25.0));
        assert!((sphere.radius - 6.0).abs() < 1e-5);
    }

    #[test]
    fn sphere_accessors_update_geometry_used_by_hit() {
        let mut sphere = sphere(Vec3::ZERO, Color::WHITE);
        sphere.set_position(vec3(2.0, 3.0, 4.0));
        sphere.set_rotation(vec3(0.3, 0.5, 0.7));
        sphere.set_scale(vec3(2.0, 3.0, 4.0));
        assert_vec(sphere.get_position(), vec3(2.0, 3.0, 4.0));
        assert_vec(sphere.get_rotation(), Vec3::ZERO);
        assert_vec(sphere.get_scale(), Vec3::splat(2.0));
        let hit = sphere
            .hit(Ray::new(vec3(2.0, 3.0, 10.0), -Vec3::Z), 0.0, 10.0)
            .unwrap();
        assert_eq!(hit.t, 4.0);
        assert_vec(hit.point, vec3(2.0, 3.0, 6.0));
        assert_vec(hit.normal, Vec3::Z);
    }

    #[test]
    fn sphere_hits_nearest_root_with_non_unit_direction() {
        let sphere = sphere(vec3(0.0, 0.0, -5.0), Color::OIL_2);
        let hit = sphere
            .hit(Ray::new(Vec3::ZERO, -2.0 * Vec3::Z), 0.0, 10.0)
            .unwrap();
        assert_eq!(hit.t, 2.0);
        assert_vec(hit.point, vec3(0.0, 0.0, -4.0));
        assert_vec(hit.normal, Vec3::Z);
        assert_color(hit.material.diffuse, Color::OIL_2);
        assert_color(hit.material.specular, Color::BLACK);
        assert_eq!(hit.material.phong_exponent, 16.0);
    }

    #[test]
    fn sphere_uses_far_root_when_near_root_is_clipped() {
        let sphere = sphere(-5.0 * Vec3::Z, Color::WHITE);
        let hit = sphere
            .hit(Ray::new(Vec3::ZERO, -Vec3::Z), 4.5, 10.0)
            .unwrap();
        assert_eq!(hit.t, 6.0);
        assert_vec(hit.normal, -Vec3::Z);
    }

    #[test]
    fn sphere_inside_ray_hits_exit_surface() {
        let sphere = sphere(vec3(2.0, 3.0, 4.0), Color::WHITE);
        let hit = sphere
            .hit(Ray::new(sphere.center, Vec3::X), 0.0, 10.0)
            .unwrap();
        assert_eq!(hit.t, 1.0);
        assert_vec(hit.point, vec3(3.0, 3.0, 4.0));
        assert_vec(hit.normal, Vec3::X);
    }

    #[test]
    fn sphere_tangent_and_interval_endpoints_are_included() {
        let sphere = sphere(Vec3::ZERO, Color::WHITE);
        let hit = sphere
            .hit(Ray::new(vec3(1.0, 0.0, 3.0), -Vec3::Z), 3.0, 3.0)
            .unwrap();
        assert_eq!(hit.t, 3.0);
        assert_vec(hit.point, Vec3::X);
        let ray = Ray::new(3.0 * Vec3::Z, -Vec3::Z);
        assert_eq!(sphere.hit(ray, 2.0, 2.0).unwrap().t, 2.0);
        assert_eq!(sphere.hit(ray, 4.0, 4.0).unwrap().t, 4.0);
    }

    #[test]
    fn sphere_rejects_misses_behind_ray_and_outside_clip_interval() {
        let sphere = sphere(Vec3::ZERO, Color::WHITE);
        assert!(
            sphere
                .hit(Ray::new(vec3(2.0, 0.0, 3.0), -Vec3::Z), 0.0, 10.0)
                .is_none()
        );
        assert!(
            sphere
                .hit(Ray::new(3.0 * Vec3::Z, Vec3::Z), 0.0, 10.0)
                .is_none()
        );
        let ray = Ray::new(3.0 * Vec3::Z, -Vec3::Z);
        for (min, max) in [(0.0, 1.9), (2.1, 3.9), (4.1, 10.0)] {
            assert!(sphere.hit(ray, min, max).is_none());
        }
    }
}
