use glam::Vec3;
use rayon::prelude::*;

use crate::{
    camera::Camera,
    color::Color,
    dielectric::SODIUM_D_NM,
    film::Film,
    light::Light,
    ray::Ray,
    render::caustics::PhotonGrid,
    shapes::{Hit, Shape},
};

mod caustics;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub camera: Camera,
    pub background: Color,

    /// Fraction of the surface colour that is visible without any light.
    pub ambient: f32,

    /// How many orders to refract/reflect.
    pub trace_depth: u32,

    /// How many different wavelengths of rays to disperse.
    /// `1` to disable dispersion.
    pub wavelengths: u32,

    /// How much to split up each pixel for anti-aliasing via super-sampling,
    /// e.g. `2` for 4x SSAA (2x2). `1` to disable SSAA, AKA nearest neighbor.
    pub ssaa_subdivisions: u32,

    /// How many photons to simulate for caustics.
    pub caustics_photon_count: u32,

    /// How far around a point to look for photons.
    pub caustics_radius: f32,

    /// Inverse-square falloff for point lights: `Some(d0)` scales a light by
    /// `(d0 / d)^2` at distance `d`, so it has its set intensity at `d0`.
    /// `None` (the default) keeps lights at full strength at any distance.
    pub light_falloff: Option<f32>,

    caustics: PhotonGrid,
}

impl Scene {
    const EPSILON: f32 = 0.001;
    const IOR_AIR: f32 = 1.0;
    const WAVELENGTH_MIN: f32 = 400.0;
    const WAVELENGTH_MAX: f32 = 700.0;

    pub fn new(camera: Camera) -> Self {
        Self {
            shapes: vec![],
            lights: vec![],
            camera,
            background: Color::OIL_6,
            ambient: 0.3,
            trace_depth: 4,
            wavelengths: 3,
            ssaa_subdivisions: 2,
            caustics_photon_count: 0,
            caustics_radius: 0.05,
            light_falloff: None,
            caustics: PhotonGrid::default(),
        }
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn render(&self, film: &mut Film) {
        // Parallelize by rows with rayon.
        let rows: Vec<Vec<Color>> = (0..film.height())
            .into_par_iter()
            .map(|y| {
                // For each pixel (column) in row...
                (0..film.width())
                    .map(|x| self.render_pixel(film, x, y))
                    .collect()
            })
            .collect();

        // Singlethreaded merge.
        for (y, row) in rows.into_iter().enumerate() {
            for (x, pixel) in row.into_iter().enumerate() {
                film.set_pixel_color(x as u32, y as u32, pixel.tone_map());
            }
        }
    }

    pub fn render_pixel(&self, film: &Film, x: u32, y: u32) -> Color {
        let mut sum = Color::BLACK;

        // Super sampling anti-aliasing
        let n = self.ssaa_subdivisions;
        for i in 0..n {
            for j in 0..n {
                let dx = (i as f32 + 0.5) / n as f32;
                let dy = (j as f32 + 0.5) / n as f32;

                let (s, t) = film.subpixel_to_st(x, y, dx, dy);
                let ray = self.camera.screen_to_ray(s, t);

                sum += self.trace(ray);
            }
        }

        // Average the colors by dividing sum by n^2.
        (n as f32).powi(-2) * sum
    }

    fn trace(&self, ray: Ray) -> Color {
        if self.wavelengths <= 1 {
            return self.trace_with_wavelength(ray, self.trace_depth, SODIUM_D_NM);
        }

        // Final color
        let mut color = Color::BLACK;

        // As in "white light", the sum of all wavelengths (after converting to RGB).
        let mut white = Color::BLACK;

        let band_nm = (Self::WAVELENGTH_MAX - Self::WAVELENGTH_MIN) / self.wavelengths as f32;
        for i in 0..self.wavelengths {
            // Sample the middle wavelength of the band.
            let wavelength_nm = Self::WAVELENGTH_MIN + (i as f32 + 0.5) * band_nm;

            // Get the approximate color represented by the wavelength.
            let tint = Color::from_wavelength(wavelength_nm);

            // Trace the ray with the wavelength, filter only the wavelength's color, and add to a sum.
            color += tint * self.trace_with_wavelength(ray, self.trace_depth, wavelength_nm);

            white += tint;
        }

        // Divide for white balancing.
        color / white
    }

    // FIXME:
    // Color return type starting to make less sense after dispersion.
    // Considering returning a scalar intensity over a pre-colored value.
    fn trace_with_wavelength(&self, ray: Ray, depth: u32, wavelength_nm: f32) -> Color {
        if depth == 0 {
            return self.background;
        }

        let Some(closest_hit) = self.closest_hit(ray) else {
            return self.background;
        };

        let incident_direction = (closest_hit.point - ray.origin()).normalize();
        let facing = incident_direction.dot(closest_hit.normal) < 0.0;
        let facing_normal = if facing {
            closest_hit.normal
        } else {
            -closest_hit.normal
        };

        let reflected_ray = Ray::new(
            closest_hit.point + Self::EPSILON * facing_normal,
            Self::reflect(incident_direction, facing_normal),
        );

        let Some(dielectric) = closest_hit.material.dielectric else {
            // No refraction.
            let shade_local = self.shade_local(closest_hit);
            if closest_hit.material.reflectivity == 0.0 {
                return shade_local;
            }
            return Color::mix(
                shade_local,
                self.trace_with_wavelength(reflected_ray, depth - 1, wavelength_nm),
                closest_hit.material.reflectivity,
            );
        };

        let (ior_src, ior_dst) = if facing {
            (Self::IOR_AIR, dielectric.ior_at(wavelength_nm))
        } else {
            (dielectric.ior_at(wavelength_nm), Self::IOR_AIR)
        };

        let shade_fresnel =
            match Self::refract(incident_direction, facing_normal, ior_src / ior_dst) {
                Some(refracted_direction) => {
                    let refracted_ray = Ray::new(
                        closest_hit.point - Self::EPSILON * facing_normal,
                        refracted_direction,
                    );

                    // Because cos(theta) in Schlick's assumes theta to be on the air side.
                    let cos_air = if facing {
                        -incident_direction.dot(facing_normal)
                    } else {
                        -refracted_direction.dot(facing_normal)
                    };

                    Color::mix(
                        self.trace_with_wavelength(refracted_ray, depth - 1, wavelength_nm),
                        self.trace_with_wavelength(reflected_ray, depth - 1, wavelength_nm),
                        Self::schlick(cos_air, ior_src, ior_dst), // Approximated reflectance.
                    )
                }
                None => self.trace_with_wavelength(reflected_ray, depth - 1, wavelength_nm), // Total internal reflection.
            };

        // Tint glass with absorption only when exiting a dielectric.
        let shade_dielectric = if facing {
            shade_fresnel
        } else {
            shade_fresnel * Self::transmittance(dielectric.absorption, closest_hit.t)
        };

        // Skip local shading for fully reflective materials e.g. glass.
        if closest_hit.material.reflectivity == 1.0 {
            return shade_dielectric;
        }

        Color::mix(
            self.shade_local(closest_hit),
            shade_dielectric,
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
        debug_assert!((0.0..=1.0).contains(&cos_theta));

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

        // Ignore lights and occlusion for unlit materials, AKA back to basics.
        if !hit.material.lit {
            return base_diffuse;
        }

        // Add ambient lighting.
        let mut color = self.ambient * base_diffuse;

        let view_direction = (self.camera.origin() - hit.point).normalize();

        for light in &self.lights {
            // Shadows.
            let elevated_point = hit.point + Self::EPSILON * hit.normal;
            let light_direction = (light.position - elevated_point).normalize();
            let light_distance = (light.position - elevated_point).length();

            let falloff = self
                .light_falloff
                .map_or(1.0, |d0| (d0 / light_distance).powi(2));
            let light_coefficient = falloff * light.intensity * light.color;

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

        // Light from caustics.
        color += base_diffuse * self.caustic_light(hit.point, hit.normal);

        color
    }
}
