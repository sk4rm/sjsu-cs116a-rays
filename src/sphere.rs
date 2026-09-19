use glam::Vec3;

use crate::{color::Color, hit::Hit, ray::Ray};

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub color: Color,
}

impl Sphere {
    pub fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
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

        let p = ray.origin() + t * ray.direction();
        let normal = (p - self.center) / self.radius;

        Some(Hit { t, p, normal })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sphere() -> Sphere {
        Sphere {
            center: Vec3::new(0.0, 0.0, -5.0),
            radius: 1.0,
            color: Color::new(1.0, 0.0, 0.0, 1.0),
        }
    }

    fn assert_vec3_near(actual: Vec3, expected: Vec3) {
        let epsilon = 1e-5;

        assert!((actual.x - expected.x).abs() < epsilon);
        assert!((actual.y - expected.y).abs() < epsilon);
        assert!((actual.z - expected.z).abs() < epsilon);
    }

    #[test]
    fn hit_returns_nearest_intersection_and_normal() {
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        let hit = sphere().hit(ray, 0.0, f32::INFINITY).unwrap();

        assert!((hit.t - 4.0).abs() < 1e-5);
        assert_vec3_near(hit.p, Vec3::new(0.0, 0.0, -4.0));
        assert_vec3_near(hit.normal, Vec3::new(0.0, 0.0, 1.0));
    }

    #[test]
    fn hit_uses_far_intersection_when_near_one_is_outside_range() {
        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        let hit = sphere().hit(ray, 4.5, 6.0).unwrap();

        assert!((hit.t - 6.0).abs() < 1e-5);
        assert_vec3_near(hit.p, Vec3::new(0.0, 0.0, -6.0));
        assert_vec3_near(hit.normal, Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn hit_returns_tangent_intersection() {
        let ray = Ray::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));

        let hit = sphere().hit(ray, 0.0, f32::INFINITY).unwrap();

        assert!((hit.t - 5.0).abs() < 1e-5);
        assert_vec3_near(hit.p, Vec3::new(1.0, 0.0, -5.0));
        assert_vec3_near(hit.normal, Vec3::new(1.0, 0.0, 0.0));
    }

    #[test]
    fn hit_returns_none_when_ray_misses() {
        let ray = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));

        assert!(sphere().hit(ray, 0.0, f32::INFINITY).is_none());
    }

    #[test]
    fn hit_respects_t_interval() {
        assert!(
            sphere()
                .hit(Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0)), 0.0, 3.99)
                .is_none()
        );
        assert!(
            sphere()
                .hit(
                    Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0)),
                    6.01,
                    f32::INFINITY
                )
                .is_none()
        );
    }
}
