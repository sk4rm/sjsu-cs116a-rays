use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Dielectric,
    optics::{reflect, refract, schlick, transmittance},
    ray::Ray,
    sampling::{Rng, jittered_offsets},
    shapes::{Hit, Shape},
    spectrum::{SODIUM_D_WAVELENGTH, rgb_response, wavelength_triples},
};

use glam::Vec3;
use rayon::prelude::*;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub camera: Camera,
    pub background: Color,
    /// The background colour straight up. When set, the background is a gradient from
    /// `background` (straight down) to this; when `None` it is `background` everywhere.
    pub background_top: Option<Color>,
    /// Fraction of the surface colour that is visible without any light.
    pub ambient: f32,
    /// Each pixel is the average of `sample_grid` x `sample_grid` jittered samples:
    /// 4 means 16 samples per pixel. 1 means a single sample through the pixel centre.
    pub sample_grid: u32,
    /// Whether dielectrics with a `dispersion` split white light into colours. Every
    /// camera ray is then traced three times, so the render takes three times as long.
    pub dispersion: bool,
}

impl Scene {
    /// Rays leaving a surface start this far off it, so they cannot hit the surface they left.
    const SHADOW_ACNE_EPSILON: f32 = 0.001;

    /// The longest chain of bounces followed before giving up and returning the background.
    /// Light bounces around inside a diamond many times before it finds a way out.
    const MAX_DEPTH: u32 = 12;

    /// A ray contributing less than this fraction of the pixel is not traced.
    const MIN_WEIGHT: f32 = 0.01;

    pub fn new(camera: Camera) -> Self {
        Self {
            shapes: vec![],
            lights: vec![],
            camera,
            background: Color::OIL_6,
            background_top: None,
            ambient: 0.3,
            sample_grid: 1,
            dispersion: false,
        }
    }

    pub fn add_shape(&mut self, shape: impl Shape + 'static) {
        self.shapes.push(Box::new(shape));
    }

    pub fn add_light(&mut self, light: Light) {
        self.lights.push(light);
    }

    pub fn render(&self, film: &mut Film) {
        assert!(self.sample_grid >= 1, "a pixel needs at least one sample");

        // Rows are independent, so rayon hands them out to all the CPU cores. Threads
        // cannot share the film mutably, so each row is returned as a list of colours...
        let rows: Vec<Vec<Color>> = {
            let film = &*film; // A read-only view the threads can share.
            (0..film.height())
                .into_par_iter()
                .map(|y| {
                    (0..film.width())
                        .map(|x| self.render_pixel(film, x, y))
                        .collect()
                })
                .collect()
        };

        // ...and written into the film afterwards, on this thread.
        for (y, row) in rows.into_iter().enumerate() {
            for (x, color) in row.into_iter().enumerate() {
                film.set_pixel_color(x as u32, y as u32, color);
            }
        }
    }

    /// The average of the pixel's jittered samples.
    fn render_pixel(&self, film: &Film, x: u32, y: u32) -> Color {
        let mut rng = Rng::for_pixel(x, y);
        let offsets = jittered_offsets(self.sample_grid, &mut rng);

        // With dispersion each camera ray is traced as three colours of light, and the
        // exact wavelengths differ from sample to sample so that together they cover
        // the whole spectrum.
        let wavelengths = if self.dispersion {
            wavelength_triples(offsets.len(), &mut rng)
        } else {
            vec![]
        };

        let mut sum = Color::BLACK;
        for (index, offset) in offsets.iter().enumerate() {
            let (s, t) = film.subpixel_to_st(x, y, *offset);
            let ray = self.camera.screen_to_ray(s, t);

            sum += if self.dispersion {
                self.trace_dispersed(ray, wavelengths[index])
            } else {
                // The wavelength the materials' indices of refraction are quoted for.
                self.trace(ray, 0, 1.0, SODIUM_D_WAVELENGTH)
            };
        }

        (1.0 / offsets.len() as f32) * sum
    }

    /// What a camera ray sees when dielectrics bend each wavelength differently.
    ///
    /// The ray is traced once per wavelength: one bluish, one greenish, one reddish. Each
    /// result counts towards red, green and blue by how much its wavelength is worth
    /// (`rgb_response`), and each channel is divided by its own total weight. If all three
    /// traces saw the same colour, that colour comes back exactly, with no tint.
    fn trace_dispersed(&self, ray: Ray, wavelengths: [f32; 3]) -> Color {
        let mut sum = Color::BLACK;
        let mut response_sum = Color::BLACK;

        for wavelength in wavelengths {
            let response = rgb_response(wavelength);
            sum += response * self.trace(ray, 0, 1.0, wavelength);
            response_sum += response;
        }

        sum / response_sum
    }

    /// The nearest surface the ray meets between `t_min` and `t_max`, if any.
    /// Its normal points against the ray and its `front_face` says which side was struck.
    fn closest_hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
        let mut closest_t = t_max;
        let mut closest_hit = None;

        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, t_min, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }

        closest_hit.map(|hit| hit.facing(ray))
    }

    /// The colour of the light arriving along `ray`.
    ///
    /// `depth` counts the bounces so far: 0 for a ray from the camera, 1 for a ray
    /// spawned where that one hit something, and so on. This is Whitted's recursion.
    ///
    /// `weight` is the fraction of this ray's colour that will reach the pixel, after
    /// every reflectance it has been multiplied by on the way back up the ray tree.
    ///
    /// `wavelength` is the colour of the light in nanometres. It only changes how far
    /// dielectrics bend the ray; the colour returned is still red, green and blue.
    fn trace(&self, ray: Ray, depth: u32, weight: f32, wavelength: f32) -> Color {
        // Stop at rays this deep or this faint, and pretend they saw the background.
        // Without the weight test, two rays per hit would mean up to 2^MAX_DEPTH rays
        // per pixel. The cost is a little lost sparkle: a faint ray that would have
        // reached a light panel twelve times brighter than white is dropped too.
        if depth >= Self::MAX_DEPTH || weight < Self::MIN_WEIGHT {
            return self.background_seen_by(ray);
        }

        // Only camera rays are clipped. A bounced ray already starts just off a surface.
        let (t_min, t_max) = if depth == 0 {
            (self.camera.near_clip, self.camera.far_clip)
        } else {
            (0.0, f32::INFINITY)
        };

        let Some(hit) = self.closest_hit(ray, t_min, t_max) else {
            return self.background_seen_by(ray);
        };

        match &hit.material.dielectric {
            Some(dielectric) => {
                let color = self.shade_dielectric(&hit, dielectric, ray, depth, weight, wavelength);
                if hit.front_face {
                    color
                } else {
                    // Hitting the back face means the ray has just travelled `hit.t`
                    // through the material, which absorbed some of the light on the way.
                    // Ray directions are unit length, so `hit.t` is a distance.
                    transmittance(dielectric.absorption, hit.t) * color
                }
            }
            None => self.shade_opaque(&hit, ray, depth, weight, wavelength),
        }
    }

    /// Local shading, blended with a mirror reflection if the material has one.
    fn shade_opaque(&self, hit: &Hit, ray: Ray, depth: u32, weight: f32, wavelength: f32) -> Color {
        let local = hit.material.emission + self.shade_local(hit, ray);

        let reflectivity = hit.material.reflectivity;
        if reflectivity == 0.0 {
            return local;
        }

        let reflected = Ray::new(
            hit.point + Self::SHADOW_ACNE_EPSILON * hit.normal,
            reflect(ray.direction(), hit.normal),
        );
        let reflection = self.trace(reflected, depth + 1, weight * reflectivity, wavelength);

        (1.0 - reflectivity) * local + reflectivity * reflection
    }

    /// A transparent surface splits the ray in two: L = R * reflected + (1 - R) * refracted,
    /// where R is the Fresnel reflectance.
    fn shade_dielectric(
        &self,
        hit: &Hit,
        dielectric: &Dielectric,
        ray: Ray,
        depth: u32,
        weight: f32,
        wavelength: f32,
    ) -> Color {
        let d = ray.direction();
        let n = hit.normal; // Points against the ray, see `Hit::facing`.

        // n1 is the index on the side the ray comes from, n2 on the side it goes into.
        // The gem's index depends on the wavelength. That is all dispersion is.
        const AIR: f32 = 1.0;
        let gem = dielectric.ior_at(wavelength);
        let (n1, n2) = if hit.front_face {
            (AIR, gem)
        } else {
            (gem, AIR)
        };

        // The reflected ray stays on the near side of the surface, so it starts a little
        // above it. The refracted ray crosses, so it starts a little below.
        let reflected = Ray::new(hit.point + Self::SHADOW_ACNE_EPSILON * n, reflect(d, n));
        let Some(refracted_direction) = refract(d, n, n1 / n2) else {
            // Total internal reflection: nothing crosses, so the reflection keeps all the
            // energy. This is what bounces light around inside a gem.
            return self.trace(reflected, depth + 1, weight, wavelength);
        };
        let refracted = Ray::new(
            hit.point - Self::SHADOW_ACNE_EPSILON * n,
            refracted_direction,
        );

        // Schlick wants the angle on the side with the lower index, which is the air side.
        let cos_in_air = if hit.front_face {
            -d.dot(n)
        } else {
            -refracted_direction.dot(n)
        };
        let reflectance = schlick(cos_in_air, n1, n2);
        let transmittance = 1.0 - reflectance;

        reflectance * self.trace(reflected, depth + 1, weight * reflectance, wavelength)
            + transmittance * self.trace(refracted, depth + 1, weight * transmittance, wavelength)
    }

    /// Ambient, Lambertian and Blinn-Phong shading from the point lights, with shadows.
    fn shade_local(&self, hit: &Hit, ray: Ray) -> Color {
        let base_diffuse = if let Some((u, v)) = hit.uv {
            hit.material.albedo(u, v)
        } else {
            hit.material.diffuse
        };

        // Add ambient lighting.
        let mut color = self.ambient * base_diffuse;

        // Towards wherever the ray came from, which is the camera only for camera rays.
        let view_direction = -ray.direction();

        for light in &self.lights {
            // Shadows.
            let elevated_point = hit.point + Self::SHADOW_ACNE_EPSILON * hit.normal;
            let light_coefficient =
                self.light_reaching(elevated_point, light) * (light.intensity * light.color);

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

    /// The fraction of a light's colour that arrives at `point`: white if nothing is in
    /// the way, black behind an opaque shape, and tinted behind a transparent one.
    ///
    /// This is an approximation. Real light bends as it passes through a gem and lands
    /// somewhere else as a bright caustic. Here the shadow ray carries straight on and is
    /// only dimmed, which gives a soft coloured shadow instead of a solid black one.
    fn light_reaching(&self, point: Vec3, light: &Light) -> Color {
        let to_light = light.position - point;
        let light_distance = to_light.length();
        let shadow_ray = Ray::new(point, to_light / light_distance);

        let mut reaching = Color::WHITE;
        // Distance along the shadow ray of the last transparent surface it passed through.
        let mut crossed_at = 0.0;

        for _ in 0..Self::MAX_DEPTH {
            let t_min = crossed_at + Self::SHADOW_ACNE_EPSILON;
            let Some(hit) = self.closest_hit(shadow_ray, t_min, light_distance) else {
                return reaching;
            };
            let Some(dielectric) = &hit.material.dielectric else {
                return Color::BLACK;
            };

            if !hit.front_face {
                // Leaving the material: Beer-Lambert over the stretch that was inside it.
                let distance_inside = hit.t - crossed_at;
                reaching = reaching * transmittance(dielectric.absorption, distance_inside);
            }
            // Each surface also reflects some of the light away. The head-on reflectance
            // is used whatever the real angle is.
            let head_on_reflectance = schlick(1.0, 1.0, dielectric.ior);
            reaching = (1.0 - head_on_reflectance) * reaching;

            crossed_at = hit.t;
        }

        Color::BLACK
    }

    /// What a ray sees when it hits nothing. With a `background_top` this is a vertical
    /// gradient, so that reflections of the empty surroundings are not one flat colour.
    fn background_seen_by(&self, ray: Ray) -> Color {
        let Some(top) = self.background_top else {
            return self.background;
        };

        // 0 for a ray pointing straight down, 1 for a ray pointing straight up.
        let height = 0.5 * (ray.direction().y + 1.0);
        (1.0 - height) * self.background + height * top
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        material::{dielectric, emissive, mirror, simple_diffuse},
        optics::absorption_for,
        shapes::{Plane, Sphere},
    };
    use glam::{Vec3, vec3};

    const RED: Color = Color::from_rgb_hex(0xff0000);
    const BLUE: Color = Color::from_rgb_hex(0x0000ff);

    fn assert_color(actual: Color, expected: Color) {
        let difference = vec3(
            actual.r - expected.r,
            actual.g - expected.g,
            actual.b - expected.b,
        );
        // Loose enough to forgive the epsilon that bounced rays start off the surface by.
        assert!(difference.length() < 1e-3, "{actual:?} != {expected:?}");
    }

    /// A camera at the origin looking down -Z, in a scene with no lights where every
    /// surface shows exactly its diffuse colour. That makes expected colours easy to state.
    fn unlit_scene() -> Scene {
        let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 90.0, 0.001, 1000.0);
        let mut scene = Scene::new(camera);
        scene.ambient = 1.0;
        scene.background = BLUE;
        scene
    }

    /// What a camera ray travelling along `ray` sees.
    fn color_along(scene: &Scene, ray: Ray) -> Color {
        scene.trace(ray, 0, 1.0, SODIUM_D_WAVELENGTH)
    }

    fn ray_forward() -> Ray {
        Ray::new(Vec3::ZERO, -Vec3::Z)
    }

    fn sphere_at(center: Vec3, material: crate::material::Material) -> Sphere {
        Sphere {
            center,
            radius: 1.0,
            material,
        }
    }

    #[test]
    fn a_ray_that_hits_nothing_returns_the_background() {
        let scene = unlit_scene();
        assert_color(color_along(&scene, ray_forward()), BLUE);
    }

    #[test]
    fn closest_hit_picks_the_nearest_shape_whatever_the_insertion_order() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -10.0), simple_diffuse(BLUE)));
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), simple_diffuse(RED)));

        let hit = scene.closest_hit(ray_forward(), 0.0, 100.0).unwrap();
        assert!((hit.t - 4.0).abs() < 1e-4);
        assert_color(color_along(&scene, ray_forward()), RED);
    }

    #[test]
    fn closest_hit_ignores_shapes_beyond_t_max() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), simple_diffuse(RED)));
        assert!(scene.closest_hit(ray_forward(), 0.0, 3.0).is_none());
    }

    #[test]
    fn a_mirror_shows_what_is_behind_the_camera() {
        let mut scene = unlit_scene();
        scene.add_shape(Plane {
            point: vec3(0.0, 0.0, -5.0),
            normal: Vec3::Z,
            material: mirror(),
        });
        scene.add_shape(sphere_at(vec3(0.0, 0.0, 5.0), simple_diffuse(RED)));

        assert_color(color_along(&scene, ray_forward()), RED);
    }

    #[test]
    fn a_half_reflective_surface_mixes_its_own_colour_with_the_reflection() {
        let mut scene = unlit_scene();
        let mut half_mirror = simple_diffuse(Color::WHITE);
        half_mirror.reflectivity = 0.5;
        scene.add_shape(Plane {
            point: vec3(0.0, 0.0, -5.0),
            normal: Vec3::Z,
            material: half_mirror,
        });
        scene.add_shape(sphere_at(vec3(0.0, 0.0, 5.0), simple_diffuse(RED)));

        let pink = 0.5 * Color::WHITE + 0.5 * RED;
        assert_color(color_along(&scene, ray_forward()), pink);
    }

    #[test]
    fn two_facing_mirrors_stop_at_max_depth_and_return_the_background() {
        let mut scene = unlit_scene();
        for z in [-5.0, 5.0] {
            scene.add_shape(Plane {
                point: vec3(0.0, 0.0, z),
                normal: Vec3::Z,
                material: mirror(),
            });
        }

        assert_color(color_along(&scene, ray_forward()), BLUE);
    }

    #[test]
    fn render_fills_the_film_from_camera_rays() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), simple_diffuse(RED)));

        let mut film = Film::new(3, 3);
        scene.render(&mut film);

        assert_color(film.get_pixel_color(1, 1), RED); // The sphere is dead ahead.
        assert_color(film.get_pixel_color(0, 0), BLUE); // The corners miss it.
    }

    const CLEAR: Color = Color::BLACK; // An absorption of zero.

    #[test]
    fn a_sphere_with_the_index_of_air_is_invisible() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -3.0), dielectric(1.0, 0.0, CLEAR)));
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -10.0), simple_diffuse(RED)));

        assert_color(color_along(&scene, ray_forward()), RED);
    }

    #[test]
    fn glass_seen_head_on_mostly_transmits_and_reflects_a_little() {
        let mut scene = unlit_scene(); // The background behind the camera is blue.
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -3.0), dielectric(1.5, 0.0, CLEAR)));
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -10.0), simple_diffuse(RED)));

        // Each of the two surfaces reflects 4% (Schlick at normal incidence).
        let color = color_along(&scene, ray_forward());
        assert!(color.r > 0.9 && color.r < 1.0, "red was {}", color.r);
        assert!(color.b > 0.03 && color.b < 0.1, "blue was {}", color.b);
    }

    #[test]
    fn a_glass_sphere_shows_the_scene_behind_it_upside_down() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -3.0), dielectric(1.5, 0.0, CLEAR)));
        // A red floor far below: only a ray bent downwards can see it.
        scene.add_shape(Plane {
            point: vec3(0.0, -50.0, 0.0),
            normal: Vec3::Y,
            material: simple_diffuse(RED),
        });

        let through_the_top_half = Ray::new(Vec3::ZERO, vec3(0.0, 0.6, -3.0).normalize());
        let through_the_bottom_half = Ray::new(Vec3::ZERO, vec3(0.0, -0.6, -3.0).normalize());

        assert!(color_along(&scene, through_the_top_half).r > 0.8);
        assert!(color_along(&scene, through_the_bottom_half).r < 0.2);
    }

    #[test]
    fn a_ray_too_faint_to_matter_is_not_traced() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), simple_diffuse(RED)));

        assert_color(scene.trace(ray_forward(), 1, 1.0, SODIUM_D_WAVELENGTH), RED);
        assert_color(
            scene.trace(ray_forward(), 1, 0.001, SODIUM_D_WAVELENGTH),
            BLUE,
        ); // The background.
    }

    #[test]
    fn light_trapped_inside_a_diamond_sphere_still_terminates() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(Vec3::ZERO, dielectric(2.417, 0.0, CLEAR)));

        // Starting inside and skimming the surface: total internal reflection every time.
        let skimming = Ray::new(vec3(0.0, 0.9, 0.0), -Vec3::Z);
        let color = scene.trace(skimming, 1, 1.0, SODIUM_D_WAVELENGTH);
        assert!(color.r.is_finite() && color.g.is_finite() && color.b.is_finite());
    }

    /// A unit sphere that absorbs light but, having the index of air, does not bend it.
    /// White light crossing its full diameter comes out `color`.
    fn tinted_air_sphere(center: Vec3, color: Color) -> Sphere {
        let diameter = 2.0;
        sphere_at(
            center,
            dielectric(1.0, 0.0, absorption_for(color, diameter)),
        )
    }

    const TEAL: Color = Color {
        r: 0.2,
        g: 0.6,
        b: 0.8,
    };

    #[test]
    fn white_seen_through_a_tinted_sphere_takes_its_body_colour() {
        let mut scene = unlit_scene();
        scene.add_shape(tinted_air_sphere(vec3(0.0, 0.0, -3.0), TEAL));
        scene.add_shape(Plane {
            point: vec3(0.0, 0.0, -10.0),
            normal: Vec3::Z,
            material: simple_diffuse(Color::WHITE),
        });

        assert_color(color_along(&scene, ray_forward()), TEAL);
    }

    #[test]
    fn the_tint_is_weaker_where_the_sphere_is_thinner() {
        let mut scene = unlit_scene();
        scene.add_shape(tinted_air_sphere(vec3(0.0, 0.0, -3.0), TEAL));
        scene.add_shape(Plane {
            point: vec3(0.0, 0.0, -10.0),
            normal: Vec3::Z,
            material: simple_diffuse(Color::WHITE),
        });

        let through_the_middle = color_along(&scene, ray_forward());
        let near_the_edge = color_along(
            &scene,
            Ray::new(Vec3::ZERO, vec3(0.9, 0.0, -3.0).normalize()),
        );

        assert!(near_the_edge.r > through_the_middle.r);
    }

    #[test]
    fn an_emissive_surface_glows_without_any_light() {
        let mut scene = unlit_scene();
        scene.ambient = 0.0;
        let bright = 5.0 * Color::WHITE;
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), emissive(bright)));

        assert_color(color_along(&scene, ray_forward()), bright);
    }

    #[test]
    fn a_gradient_background_runs_from_the_bottom_colour_to_the_top_colour() {
        let mut scene = unlit_scene();
        scene.background = RED;
        scene.background_top = Some(BLUE);

        assert_color(color_along(&scene, Ray::new(Vec3::ZERO, -Vec3::Y)), RED);
        assert_color(color_along(&scene, Ray::new(Vec3::ZERO, Vec3::Y)), BLUE);
        let purple = 0.5 * RED + 0.5 * BLUE;
        assert_color(color_along(&scene, ray_forward()), purple);
    }

    /// A light straight above the origin, to test what reaches the origin from it.
    fn overhead_light() -> Light {
        Light {
            position: vec3(0.0, 10.0, 0.0),
            color: Color::WHITE,
            intensity: 1.0,
        }
    }

    #[test]
    fn nothing_in_the_way_lets_all_the_light_through() {
        let scene = unlit_scene();
        assert_color(
            scene.light_reaching(Vec3::ZERO, &overhead_light()),
            Color::WHITE,
        );
    }

    #[test]
    fn an_opaque_shape_casts_a_black_shadow() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 5.0, 0.0), simple_diffuse(RED)));
        assert_color(
            scene.light_reaching(Vec3::ZERO, &overhead_light()),
            Color::BLACK,
        );
    }

    #[test]
    fn a_shape_beyond_the_light_casts_no_shadow() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 20.0, 0.0), simple_diffuse(RED)));
        assert_color(
            scene.light_reaching(Vec3::ZERO, &overhead_light()),
            Color::WHITE,
        );
    }

    #[test]
    fn a_tinted_sphere_casts_a_shadow_of_its_own_colour() {
        let mut scene = unlit_scene();
        scene.add_shape(tinted_air_sphere(vec3(0.0, 5.0, 0.0), TEAL));

        // With the index of air nothing is reflected away, so only absorption dims the light.
        assert_color(scene.light_reaching(Vec3::ZERO, &overhead_light()), TEAL);
    }

    #[test]
    fn clear_glass_casts_a_faint_shadow_from_its_two_reflections() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 5.0, 0.0), dielectric(1.5, 0.0, CLEAR)));

        // 4% is reflected away going in and 4% coming out: 0.96 * 0.96.
        assert_color(
            scene.light_reaching(Vec3::ZERO, &overhead_light()),
            0.9216 * Color::WHITE,
        );
    }

    #[test]
    fn more_samples_soften_the_edge_of_a_shape() {
        let mut scene = unlit_scene();
        scene.background = Color::BLACK;
        scene.add_shape(sphere_at(
            vec3(0.0, 0.0, -2.0),
            simple_diffuse(Color::WHITE),
        ));

        // Somewhere along the middle row the sphere's edge cuts through a pixel. One
        // sample makes every pixel fully black or fully white; sixteen find the greys.
        let is_grey = |color: Color| color.r > 0.05 && color.r < 0.95;
        let grey_pixels_in_middle_row = |sample_grid: u32, scene: &mut Scene| {
            scene.sample_grid = sample_grid;
            let mut film = Film::new(16, 16);
            scene.render(&mut film);
            (0..16)
                .filter(|&x| is_grey(film.get_pixel_color(x, 8)))
                .count()
        };

        assert_eq!(grey_pixels_in_middle_row(1, &mut scene), 0);
        assert!(grey_pixels_in_middle_row(4, &mut scene) > 0);
    }

    #[test]
    fn rendering_twice_gives_the_same_image_despite_threads_and_jitter() {
        let mut scene = unlit_scene();
        scene.sample_grid = 3;
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -2.0), simple_diffuse(RED)));

        let mut first = Film::new(8, 8);
        let mut second = Film::new(8, 8);
        scene.render(&mut first);
        scene.render(&mut second);

        for y in 0..8 {
            for x in 0..8 {
                assert_color(first.get_pixel_color(x, y), second.get_pixel_color(x, y));
            }
        }
    }

    #[test]
    fn dispersion_adds_no_tint_where_nothing_disperses() {
        let grey = 0.5 * Color::WHITE;
        let mut scene = unlit_scene();
        scene.sample_grid = 2;
        scene.dispersion = true;
        scene.add_shape(Plane {
            point: vec3(0.0, 0.0, -5.0),
            normal: Vec3::Z,
            material: simple_diffuse(grey),
        });

        let mut film = Film::new(4, 4);
        scene.render(&mut film);

        for y in 0..4 {
            for x in 0..4 {
                assert_color(film.get_pixel_color(x, y), grey);
            }
        }
    }

    #[test]
    fn a_diamond_bends_blue_light_further_than_red_where_it_enters() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(
            vec3(0.0, 0.0, -3.0),
            dielectric(2.417, 0.044, CLEAR),
        ));
        let off_centre = Ray::new(Vec3::ZERO, vec3(0.5, 0.0, -3.0).normalize());

        // Follow the ray into the sphere by hand at two wavelengths, using the same
        // two calls `shade_dielectric` makes.
        let hit = scene.closest_hit(off_centre, 0.0, f32::INFINITY).unwrap();
        let diamond = hit.material.dielectric.as_ref().unwrap();
        let bend = |wavelength: f32| {
            let eta = 1.0 / diamond.ior_at(wavelength);
            let inside = refract(off_centre.direction(), hit.normal, eta).unwrap();
            inside.angle_between(off_centre.direction())
        };

        assert!(bend(450.0) > bend(650.0));
    }

    #[test]
    fn dispersion_colours_a_diamond_only_if_its_material_disperses() {
        // How far apart the red and blue channels are, summed over a small render of a
        // sphere in front of a black and white striped wall.
        let colourfulness = |material: crate::material::Material| {
            let mut scene = unlit_scene();
            scene.background = Color::BLACK;
            scene.sample_grid = 4;
            scene.dispersion = true;
            scene.add_shape(sphere_at(vec3(0.0, 0.0, -3.0), material));
            for stripe in -5..=5 {
                scene.add_shape(Sphere {
                    center: vec3(2.0 * stripe as f32, 0.0, -12.0),
                    radius: 0.5,
                    material: emissive(Color::WHITE),
                });
            }

            let mut film = Film::new(24, 24);
            scene.render(&mut film);

            let mut total = 0.0;
            for y in 0..24 {
                for x in 0..24 {
                    let color = film.get_pixel_color(x, y);
                    total += (color.r - color.b).abs();
                }
            }
            total
        };

        let without = colourfulness(dielectric(2.417, 0.0, CLEAR));
        let with = colourfulness(dielectric(2.417, 0.044, CLEAR));

        // Without dispersion the three wavelengths follow the same path and agree.
        assert!(without < 1e-3, "tinted by {without} without dispersion");
        assert!(with > 0.05, "only {with} of colour with dispersion");
    }

    #[test]
    fn dispersion_works_even_with_one_sample_per_pixel() {
        let mut scene = unlit_scene();
        scene.dispersion = true;
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), simple_diffuse(RED)));

        let mut film = Film::new(1, 1);
        scene.render(&mut film);
        assert_color(film.get_pixel_color(0, 0), RED);
    }
}
