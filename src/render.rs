use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    optics::reflect,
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
    /// Rays leaving a surface start this far off it, so they cannot hit the surface they left.
    const SHADOW_ACNE_EPSILON: f32 = 0.001;

    /// The longest chain of bounces followed before giving up and returning the background.
    const MAX_DEPTH: u32 = 5;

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
                film.set_pixel_color(x, y, self.trace(ray, 0));
            }
        }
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
    /// `depth` counts the bounces so far: 0 for a ray from the camera, 1 for the ray
    /// spawned where that one hit a mirror, and so on. This is Whitted's recursion.
    fn trace(&self, ray: Ray, depth: u32) -> Color {
        if depth >= Self::MAX_DEPTH {
            return self.background;
        }

        // Only camera rays are clipped. A bounced ray already starts just off a surface.
        let (t_min, t_max) = if depth == 0 {
            (self.camera.near_clip, self.camera.far_clip)
        } else {
            (0.0, f32::INFINITY)
        };

        let Some(hit) = self.closest_hit(ray, t_min, t_max) else {
            return self.background;
        };

        let local = self.shade_local(&hit, ray);

        let reflectivity = hit.material.reflectivity;
        if reflectivity == 0.0 {
            return local;
        }

        let reflected = Ray::new(
            hit.point + Self::SHADOW_ACNE_EPSILON * hit.normal,
            reflect(ray.direction(), hit.normal),
        );
        (1.0 - reflectivity) * local + reflectivity * self.trace(reflected, depth + 1)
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
            let light_coefficient = light.intensity * light.color;

            // Shadows.
            let elevated_point = hit.point + Self::SHADOW_ACNE_EPSILON * hit.normal;
            let light_direction = (light.position - elevated_point).normalize();
            let light_distance = (light.position - elevated_point).length();
            let shadow_check = Ray::new(elevated_point, light_direction);
            let is_blocked = self
                .closest_hit(shadow_check, 0.0, light_distance)
                .is_some();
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        material::{mirror, simple_diffuse},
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
        assert!(difference.length() < 1e-4, "{actual:?} != {expected:?}");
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
        assert_color(scene.trace(ray_forward(), 0), BLUE);
    }

    #[test]
    fn closest_hit_picks_the_nearest_shape_whatever_the_insertion_order() {
        let mut scene = unlit_scene();
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -10.0), simple_diffuse(BLUE)));
        scene.add_shape(sphere_at(vec3(0.0, 0.0, -5.0), simple_diffuse(RED)));

        let hit = scene.closest_hit(ray_forward(), 0.0, 100.0).unwrap();
        assert!((hit.t - 4.0).abs() < 1e-4);
        assert_color(scene.trace(ray_forward(), 0), RED);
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

        assert_color(scene.trace(ray_forward(), 0), RED);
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
        assert_color(scene.trace(ray_forward(), 0), pink);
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

        assert_color(scene.trace(ray_forward(), 0), BLUE);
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
}
