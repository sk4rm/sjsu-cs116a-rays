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
                let mut pixel_color = background_color;

                for shape in &self.shapes {
                    if let Some(hit) = shape.hit(ray, near_clip, closest_t) {
                        closest_t = hit.t;
                        pixel_color = shade_pixel(hit, &self);
                    }
                }

                film.set_pixel_color(x, y, pixel_color);
            }
        }
    }
}

fn shade_pixel(hit: Hit, scene: &Scene) -> Color {
    const SHADOW_ACNE_EPSILON: f32 = 0.001;

    let mut color: Color;

    // Add ambient lighting.
    color = 0.3 * hit.material.diffuse;

    for light in &scene.lights {
        let light_coefficient = light.intensity * light.color;
        let point_to_light = light.position - hit.point;
        let light_distance = point_to_light.length();
        let light_direction = point_to_light.normalize();

        // Shadows.
        let elevated_point = hit.point + SHADOW_ACNE_EPSILON * hit.normal;
        let shadow_check = Ray::new(elevated_point, light_direction);
        let is_blocked = scene
            .shapes
            .iter()
            .any(|shape| shape.hit(shadow_check, 0.0, light_distance).is_some());
        if is_blocked {
            continue;
        }

        // Lambertian diffuse shading.
        let diffuse_factor = hit.normal.dot(light_direction).max(0.0);
        color += diffuse_factor * hit.material.diffuse * light_coefficient;

        // Blinn-Phong specular shading.
        let view_direction = (scene.camera.origin() - hit.point).normalize();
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
