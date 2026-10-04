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
}

impl Scene {
    const SHADOW_ACNE_EPSILON: f32 = 0.001;

    pub fn new(camera: Camera) -> Self {
        Self {
            shapes: vec![],
            lights: vec![],
            camera,
        }
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn render(&self, film: &mut Film) {
        let background_color = Color::OIL_6;
        let near_clip = 0.001;
        let far_clip = 1000.0;

        for y in 0..film.height() {
            for x in 0..film.width() {
                let (s, t) = film.pixel_to_st(x, y);
                let ray = self.camera.screen_to_ray(s, t);

                let mut closest_t = far_clip;
                let mut closest_hit = None;

                for shape in &self.shapes {
                    if let Some(hit) = shape.hit(ray, near_clip, closest_t) {
                        closest_t = hit.t;
                        closest_hit = Some(hit);
                    }
                }

                let pixel_color = if let Some(hit) = closest_hit {
                    self.shade_pixel(hit)
                } else {
                    background_color
                };

                film.set_pixel_color(x, y, pixel_color);
            }
        }
    }

    fn shade_pixel(&self, hit: Hit) -> Color {
        // Add ambient lighting.
        let mut color = 0.3 * hit.material.diffuse;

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
            color += diffuse_factor * hit.material.diffuse * light_coefficient;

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
