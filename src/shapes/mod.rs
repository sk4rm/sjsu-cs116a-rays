mod gem;
mod plane;
mod polymesh;
mod sphere;

#[allow(unused_imports)]
pub use {
    gem::BrilliantCut,
    plane::Plane,
    polymesh::{PolyMesh, Triangle},
    sphere::Sphere,
};

use glam::{Mat4, Vec2, Vec3};

use crate::{material::Material, ray::Ray};

/// `Send + Sync` lets the render threads share the shapes.
pub trait Shape: Send + Sync {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>>;
    fn transform(&mut self, transformation: Mat4);
}

#[derive(Debug)]
pub struct Hit<'a> {
    pub t: f32,
    pub uv: Option<(f32, f32)>,
    pub point: Vec3,
    pub normal: Vec3,
    /// Whether the ray struck the outside of the surface.
    ///
    /// Shapes report their outward normal and leave this `true`. (`Plane` is the
    /// exception: it has no inside, so it always turns its normal towards the ray
    /// itself and cannot be used as a dielectric.) `Scene::closest_hit`
    /// then calls [`Hit::facing`], which is the one place the real value is worked out.
    pub front_face: bool,
    pub material: &'a Material,
}

impl Hit<'_> {
    /// The same hit with `normal` turned to point against `ray`, and `front_face`
    /// recording which side was struck.
    ///
    /// For a closed transparent shape, `front_face` means the ray is entering it
    /// (air to gem) and `!front_face` means the ray is leaving it (gem to air).
    pub fn facing(self, ray: Ray) -> Self {
        let front_face = ray.direction().dot(self.normal) < 0.0;
        let normal = if front_face {
            self.normal
        } else {
            -self.normal
        };

        Self {
            front_face,
            normal,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::simple_diffuse;
    use glam::vec3;

    fn unit_sphere() -> Sphere {
        Sphere {
            center: Vec3::ZERO,
            radius: 1.0,
            material: simple_diffuse(crate::color::Color::WHITE),
        }
    }

    #[test]
    fn a_ray_entering_a_sphere_hits_its_front_face() {
        let sphere = unit_sphere();
        let ray = Ray::new(vec3(0.0, 0.0, 5.0), -Vec3::Z);

        let hit = sphere.hit(ray, 0.0, f32::INFINITY).unwrap().facing(ray);

        assert!(hit.front_face);
        assert_eq!(hit.normal, Vec3::Z); // Outward, towards the ray's origin.
    }

    #[test]
    fn a_ray_leaving_a_sphere_hits_its_back_face_and_the_normal_is_flipped() {
        let sphere = unit_sphere();
        let from_the_centre = Ray::new(Vec3::ZERO, -Vec3::Z);

        let hit = sphere
            .hit(from_the_centre, 0.0, f32::INFINITY)
            .unwrap()
            .facing(from_the_centre);

        assert!(!hit.front_face);
        assert_eq!(hit.normal, Vec3::Z); // Inward now, still against the ray.
    }

    #[test]
    fn the_oriented_normal_always_opposes_the_ray() {
        let sphere = unit_sphere();
        for origin in [vec3(0.3, 0.2, 5.0), vec3(0.3, 0.2, 0.0)] {
            let ray = Ray::new(origin, -Vec3::Z);
            let hit = sphere.hit(ray, 0.0, f32::INFINITY).unwrap().facing(ray);
            assert!(ray.direction().dot(hit.normal) < 0.0);
        }
    }
}
