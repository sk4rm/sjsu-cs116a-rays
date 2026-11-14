use glam::Vec3;

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub camera: Camera,
    pub background: Color,
    /// Fraction of the surface colour that is visible without any light.
    pub ambient: f32,
}

impl Scene {
    const SHADOW_ACNE_EPSILON: f32 = 0.001;

    pub fn new(camera: Camera) -> Self {
        Self {
            shapes: vec![],
            lights: vec![],
            camera,
            background: Color::OIL_6,
            ambient: 0.3,
        }
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn render(&self, film: &mut Film) {
        for y in 0..film.height() {
            for x in 0..film.width() {
                let (s, t) = film.pixel_to_st(x, y);
                let ray = self.camera.screen_to_ray(s, t);

                film.set_pixel_color(x, y, self.trace(ray, 3));
            }
        }
    }

    fn trace(&self, ray: Ray, depth: u32) -> Color {
        let Some(closest_hit) = self.closest_hit(ray) else {
            return self.background;
        };

        if depth == 0 {
            return self.shade_pixel(closest_hit);
        }

        let incident_direction = (closest_hit.point - ray.origin()).normalize();
        let reflected_origin = closest_hit.point + Self::SHADOW_ACNE_EPSILON * closest_hit.normal;
        let reflected_direction = Self::reflect(incident_direction, closest_hit.normal);
        let reflected_ray = Ray::new(reflected_origin, reflected_direction);
        let reflectivity = closest_hit.material.reflectivity;

        Color::mix(
            self.shade_pixel(closest_hit),
            self.trace(reflected_ray, depth - 1),
            reflectivity,
        )
    }

    fn closest_hit(&self, ray: Ray) -> Option<Hit<'_>> {
        let mut closest_t = self.camera.far_clip;
        let mut closest_hit = None;

        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, self.camera.near_clip, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }

        closest_hit
    }

    fn reflect(d: Vec3, n: Vec3) -> Vec3 {
        d - 2.0 * d.dot(n) * n
    }

    fn shade_pixel(&self, hit: Hit) -> Color {
        let base_diffuse = if let Some((u, v)) = hit.uv {
            hit.material.albedo(u, v)
        } else {
            hit.material.diffuse
        };

        // Add ambient lighting.
        let mut color = self.ambient * base_diffuse;

        let view_direction = (self.camera.origin() - hit.point).normalize();

        for light in &self.lights {
            let light_coefficient = light.intensity * light.color;

            // Shadows.
            let elevated_point = hit.point + Self::SHADOW_ACNE_EPSILON * hit.normal;
            let light_direction = (light.position - elevated_point).normalize();
            let light_distance = (light.position - elevated_point).length();
            let shadow_check = Ray::new(elevated_point, light_direction);
            let is_blocked = self
                .shapes
                .iter()
                .any(|shape| shape.hit(shadow_check, 0.0, light_distance).is_some());
            if is_blocked {
                continue;
            }

            // Lambertian diffuse shading.
            let light_direction = (light.position - hit.point).normalize();
            let diffuse_factor = hit.normal.dot(light_direction).max(0.0);
            color += diffuse_factor * base_diffuse * light_coefficient;

            // Blinn-Phong specular shading.
            let half_direction = (view_direction + light_direction).normalize();
            let specular_factor = hit
                .normal
                .dot(half_direction)
                .max(0.0)
                .powf(hit.material.phong_exponent);
            color += specular_factor * hit.material.specular * light_coefficient;
        }

        color
    }
}
