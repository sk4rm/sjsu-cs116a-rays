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

        for y in 0..film.height() {
            for x in 0..film.width() {
                let (s, t) = film.pixel_to_st(x, y);
                let ray = self.camera.screen_to_ray(s, t);

                let mut closest_t = self.camera.far_clip;
                let mut closest_hit = None;

                for shape in &self.shapes {
                    if let Some(hit) = shape.hit(ray, self.camera.near_clip, closest_t) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{material::Material, shapes::Sphere};
    use glam::{Vec3, vec3};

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

    fn camera(near: f32, far: f32) -> Camera {
        Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 2.0, 90.0, near, far)
    }

    fn sphere(center: Vec3, color: Color) -> Sphere {
        Sphere {
            center,
            radius: 1.0,
            material: matte(color),
        }
    }

    fn render_center(scene: &Scene) -> Color {
        let mut film = Film::new(1, 1);
        scene.render(&mut film);
        film.get_pixel_color(0, 0)
    }

    fn lit_scene() -> Scene {
        let mut scene = Scene::new(camera(0.1, 20.0));
        scene.add_shape(sphere(-3.0 * Vec3::Z, Color::WHITE));
        scene.add_light(Light {
            position: Vec3::ZERO,
            color: Color::WHITE,
            intensity: 0.5,
        });
        scene
    }

    #[test]
    fn empty_scene_fills_every_pixel_with_background() {
        let scene = Scene::new(camera(0.1, 10.0));
        assert!(scene.shapes.is_empty());
        assert!(scene.lights.is_empty());
        let mut film = Film::new(3, 2);
        scene.render(&mut film);
        for y in 0..2 {
            for x in 0..3 {
                assert_color(film.get_pixel_color(x, y), Color::OIL_6);
            }
        }
    }

    #[test]
    fn render_selects_nearest_shape_independent_of_insertion_order() {
        for near_first in [false, true] {
            let mut scene = Scene::new(camera(0.1, 20.0));
            let near = sphere(-3.0 * Vec3::Z, Color::OIL_1);
            let far = sphere(-7.0 * Vec3::Z, Color::OIL_2);
            if near_first {
                scene.add_shape(near);
                scene.add_shape(far);
            } else {
                scene.add_shape(far);
                scene.add_shape(near);
            }
            assert_color(render_center(&scene), 0.3 * Color::OIL_1);
        }
    }

    #[test]
    fn render_respects_near_and_far_clipping() {
        let mut scene = Scene::new(camera(2.5, 5.0));
        scene.add_shape(sphere(-Vec3::Z, Color::WHITE)); // Both roots before near clip.
        scene.add_shape(sphere(-7.0 * Vec3::Z, Color::WHITE)); // Both roots beyond far clip.
        assert_color(render_center(&scene), Color::OIL_6);
        scene.add_shape(sphere(-4.0 * Vec3::Z, Color::OIL_3));
        assert_color(render_center(&scene), 0.3 * Color::OIL_3);
    }

    #[test]
    fn front_light_adds_diffuse_without_self_shadowing() {
        assert_color(render_center(&lit_scene()), 0.8 * Color::WHITE);
    }

    #[test]
    fn lighting_combines_colored_lights_intensities_and_specular_material() {
        let mut scene = Scene::new(camera(0.1, 20.0));
        let mut surface = sphere(
            -3.0 * Vec3::Z,
            Color {
                r: 0.2,
                g: 0.4,
                b: 0.6,
            },
        );
        surface.material.specular = Color {
            r: 0.1,
            g: 0.2,
            b: 0.3,
        };
        scene.add_shape(surface);
        scene.add_light(Light {
            position: Vec3::ZERO,
            color: Color::from(0xff0000),
            intensity: 2.0,
        });
        scene.add_light(Light {
            position: Vec3::ZERO,
            color: Color::from(0x00ff00),
            intensity: 0.5,
        });
        assert_color(
            render_center(&scene),
            Color {
                r: 0.66,
                g: 0.42,
                b: 0.18,
            },
        );
    }

    #[test]
    fn back_light_does_not_brighten_surface() {
        let mut scene = lit_scene();
        scene.lights[0].position = -6.0 * Vec3::Z;
        assert_color(render_center(&scene), 0.3 * Color::WHITE);
    }

    #[test]
    fn off_axis_specular_highlight_depends_on_phong_exponent() {
        for exponent in [2.0, 8.0] {
            let mut scene = Scene::new(camera(0.1, 20.0));
            let mut surface = sphere(-3.0 * Vec3::Z, Color::BLACK);
            surface.material.specular = Color::WHITE;
            surface.material.phong_exponent = exponent;
            scene.add_shape(surface);
            // The light is 45 degrees from the surface normal. The half vector
            // bisects the angle between the light and the camera at 22.5 degrees.
            scene.add_light(Light {
                position: vec3(4.0, 0.0, 2.0),
                color: Color::WHITE,
                intensity: 0.5,
            });
            let expected = 0.5 * (std::f32::consts::PI / 8.0).cos().powf(exponent);
            assert_color(render_center(&scene), expected * Color::WHITE);
        }
    }

    #[test]
    fn render_places_positive_world_y_in_the_top_image_row() {
        let mut scene = Scene::new(camera(0.1, 20.0));
        scene.add_shape(Sphere {
            center: vec3(0.0, 2.0, -3.0),
            radius: 0.4,
            material: matte(Color::WHITE),
        });
        let mut film = Film::new(3, 3);
        scene.render(&mut film);
        for y in 0..3 {
            for x in 0..3 {
                let expected = if (x, y) == (1, 0) {
                    0.3 * Color::WHITE
                } else {
                    Color::OIL_6
                };
                assert_color(film.get_pixel_color(x, y), expected);
            }
        }
    }

    #[test]
    fn shadows_block_light_only_between_surface_and_light() {
        for (blocker_x, shadowed) in [(2.0, true), (6.0, false)] {
            let mut scene = lit_scene();
            scene.lights[0].position = vec3(4.0, 0.0, 2.0);
            let unblocked = render_center(&scene);
            scene.add_shape(Sphere {
                center: vec3(blocker_x, 0.0, blocker_x - 2.0),
                radius: 0.4,
                material: matte(Color::WHITE),
            });
            let expected = if shadowed {
                0.3 * Color::WHITE
            } else {
                unblocked
            };
            assert_color(render_center(&scene), expected);
        }
    }
}
