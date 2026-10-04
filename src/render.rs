use glam::{Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    ray::Ray,
    shapes::{Hit, Plane, Shape, Sphere},
};

pub fn render() {
    let mut film = Film::new(1024, 768);
    let background_color = Color::OIL_6;

    let camera = Camera::new(
        vec3(-10.0, 20.0, 30.0),
        vec3(0.0, 0.0, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        40.0,
    );
    let near_clip = 0.001;
    let far_clip = 1000.0;

    let mut shapes: Vec<Box<dyn Shape>> = Vec::new();

    for i in vec![-5, 0, 5] {
        for j in vec![-5, 0, 5] {
            for k in [-5, 0, 5] {
                let sphere = Sphere {
                    center: Vec3::new(i as f32, j as f32, k as f32),
                    radius: 1.0,
                    material: Material {
                        diffuse: if let -5 = k {
                            Color::OIL_1
                        } else if let -0 = k {
                            Color::OIL_2
                        } else {
                            Color::OIL_3
                        },
                        specular: if let -5 = k {
                            Color::OIL_1
                        } else if let -0 = k {
                            Color::OIL_2
                        } else {
                            Color::OIL_3
                        },
                        phong_exponent: 50.0,
                    },
                };
                shapes.push(Box::new(sphere));
            }
        }
    }

    let plane = Plane {
        point: vec3(0.0, -5.0, 0.0),
        normal: Vec3::Y,
        material: Material {
            diffuse: Color::OIL_1,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    };
    shapes.push(Box::new(plane));

    let lights = vec![
        Light {
            position: vec3(-20.0, 5.0, 0.0),
            color: Color::OIL_5,
            intensity: 1.0,
        },
        Light {
            position: vec3(20.0, 5.0, 0.0),
            color: Color::OIL_1,
            intensity: 0.5,
        },
    ];

    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = film.pixel_to_st(x, y);
            let ray = camera.screen_to_ray(s, t);

            let mut closest_t = far_clip;
            let mut pixel_color = background_color;

            for shape in &shapes {
                if let Some(hit) = shape.hit(ray, near_clip, closest_t) {
                    closest_t = hit.t;
                    pixel_color = shade_pixel(hit, &lights, &camera, &shapes);
                }
            }

            film.set_pixel_color(x, y, pixel_color);
        }
    }

    if let Err(why) = film.save_to_image("output.png") {
        eprintln!("{}", why);
    }
}

pub fn shade_pixel(
    hit: Hit,
    lights: &[Light],
    camera: &Camera,
    shapes: &[Box<dyn Shape>],
) -> Color {
    const SHADOW_ACNE_EPSILON: f32 = 0.001;

    let mut color: Color;

    // Add ambient lighting.
    color = 0.3 * hit.material.diffuse;

    for light in lights {
        let light_coefficient = light.intensity * light.color;
        let point_to_light = light.position - hit.point;
        let light_distance = point_to_light.length();
        let light_direction = point_to_light.normalize();

        // Shadows.
        let elevated_point = hit.point + SHADOW_ACNE_EPSILON * hit.normal;
        let shadow_check = Ray::new(elevated_point, light_direction);
        let is_blocked = shapes
            .iter()
            .any(|shape| shape.hit(shadow_check, 0.0, light_distance).is_some());
        if is_blocked {
            continue;
        }

        // Lambertian diffuse shading.
        let diffuse_factor = hit.normal.dot(light_direction).max(0.0);
        color += diffuse_factor * hit.material.diffuse * light_coefficient;

        // Blinn-Phong specular shading.
        let view_direction = (camera.origin() - hit.point).normalize();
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
