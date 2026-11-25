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
    const EPSILON: f32 = 0.001;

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

                film.set_pixel_color(x, y, self.trace(ray, 4));
            }
        }
    }

    fn trace(&self, ray: Ray, depth: u32) -> Color {
        if depth == 0 {
            return self.background;
        }

        let Some(closest_hit) = self.closest_hit(ray) else {
            return self.background;
        };

        let incident_direction = (closest_hit.point - ray.origin()).normalize();
        let facing = incident_direction.dot(closest_hit.normal) < 0.0;
        let n = if facing {
            closest_hit.normal
        } else {
            -closest_hit.normal
        };

        let reflected_origin = closest_hit.point + Self::EPSILON * n;
        let reflected_direction = Self::reflect(incident_direction, n);
        let reflected_ray = Ray::new(reflected_origin, reflected_direction);

        const IOR_AIR: f32 = 1.0;

        let Some(dielectric) = closest_hit.material.dielectric else {
            // No refraction.
            let reflectivity = closest_hit.material.reflectivity;
            let shade_local = self.shade_local(closest_hit);
            if reflectivity == 0.0 {
                return shade_local;
            }
            return Color::mix(
                shade_local,
                self.trace(reflected_ray, depth - 1),
                closest_hit.material.reflectivity,
            );
        };

        let (ior_src, ior_dst) = if facing {
            (IOR_AIR, dielectric.ior)
        } else {
            (dielectric.ior, IOR_AIR)
        };

        let refracted_origin = closest_hit.point - Self::EPSILON * n;
        let Some(refracted_direction) = Self::refract(incident_direction, n, ior_src / ior_dst)
        else {
            // Total internal reflection.
            return self.trace(reflected_ray, depth - 1);
        };
        let refracted_ray = Ray::new(refracted_origin, refracted_direction);

        // Because cos(theta) in Schlick's assumes theta to be on the air side.
        let cos_air = if facing {
            -incident_direction.dot(n)
        } else {
            -refracted_direction.dot(n)
        };
        let reflectance = Self::schlick(cos_air, ior_src, ior_dst);
        let shade_fresnel = Color::mix(
            self.trace(refracted_ray, depth - 1),
            self.trace(reflected_ray, depth - 1),
            reflectance,
        );

        // Tint glass with absorption only when exiting a dielectric.
        let shade_fresnel = if !facing {
            shade_fresnel * Self::transmittance(dielectric.absorption, closest_hit.t)
        } else {
            shade_fresnel
        };

        Color::mix(
            self.shade_local(closest_hit),
            shade_fresnel,
            closest_hit.material.reflectivity,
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
        debug_assert!(d.is_normalized());
        debug_assert!(n.is_normalized());

        d - 2.0 * d.dot(n) * n
    }

    fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
        debug_assert!(d.is_normalized());
        debug_assert!(n.is_normalized());
        debug_assert!(d.dot(n) < 0.0, "d must face n");

        let cos_incident = -d.dot(n);

        // Trig identity: sin^2(x) + cos^2(x) = 1
        let sin2_incident = 1.0 - cos_incident * cos_incident;

        let k = 1.0 - eta * eta * sin2_incident;
        if k < 0.0 {
            return None;
        }

        let tangent = eta * (d + cos_incident * n);
        Some(tangent - k.sqrt() * n)
    }

    fn schlick(cos_theta: f32, n1: f32, n2: f32) -> f32 {
        debug_assert!(0.0 <= cos_theta && cos_theta <= 1.0);

        // Reflectance when looking straight at the glass.
        let r0 = ((n1 - n2) / (n1 + n2)).powi(2);
        r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
    }

    fn transmittance(absorption: Color, distance: f32) -> Color {
        // Beer-Lambert law
        // -d(intensity) = absorption * intensity * d(distance)
        // intensity = intensity * exp(-absorption * distance)
        Color {
            r: (-absorption.r * distance).exp(),
            g: (-absorption.g * distance).exp(),
            b: (-absorption.b * distance).exp(),
        }
    }

    fn shade_local(&self, hit: Hit) -> Color {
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
            let elevated_point = hit.point + Self::EPSILON * hit.normal;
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
