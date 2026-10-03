use glam::{Vec3, vec3};

use crate::{
    camera::Camera, color::Color, film::Film, light::Light, material::Material, plane::Plane,
    sphere::Sphere,
};

pub fn render() {
    let mut film = Film::new(1024, 768);
    let background_color = Color::OIL_6;

    let camera = Camera::new(
        vec3(0.0, 20.0, 0.0),
        vec3(0.0, 0.0, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        70.0,
    );
    let near_clip = 0.001;
    let far_clip = 1000.0;

    let mut spheres = Vec::<Sphere>::new();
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
                        specular: Color::BLACK,
                        metallic: 0.0,
                    },
                };

                spheres.push(sphere);
            }
        }
    }

    let plane = Plane {
        point: vec3(0.0, -5.0, 0.0),
        normal: Vec3::Y,
        material: Material {
            diffuse: Color::BLACK,
            specular: Color::BLACK,
            metallic: 0.0,
        },
    };

    let lights = vec![
        Light {
            position: vec3(0.0, 0.0, 20.0),
            color: Color::OIL_5,
            intensity: 1.0,
        },
        Light {
            position: vec3(0.0, 0.0, -20.0),
            color: Color::OIL_1,
            intensity: 1.0,
        },
    ];

    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = film.pixel_to_st(x, y);
            let ray = camera.screen_to_ray(s, t);

            let mut closest_t = far_clip;
            let mut pixel_color = background_color;

            if let Some(hit) = plane.hit(ray, near_clip, closest_t) {
                closest_t = hit.t;
                pixel_color = shade_pixel(hit.point, hit.normal, plane.material, &lights);
            }

            for sphere in &spheres {
                // Sphere::hit currently consumes the Ray, so recreate it per test.
                if let Some(hit) = sphere.hit(ray, near_clip, closest_t) {
                    closest_t = hit.t;
                    pixel_color = shade_pixel(hit.point, hit.normal, sphere.material, &lights);
                }
            }

            film.set_pixel_color(x, y, pixel_color);
        }
    }

    if let Err(why) = film.save_to_image("output.png") {
        eprintln!("{}", why);
    }
}

pub fn shade_pixel(point: Vec3, normal: Vec3, material: Material, lights: &[Light]) -> Color {
    let mut color: Color;

    // Add ambient color.
    color = 0.5 * Color::OIL_6;

    // Lambertian diffuse shading.
    for light in lights {
        let lp = (light.position - point).normalize();
        let lambertian = normal.dot(lp).max(0.0);
        color += lambertian * material.diffuse * (light.intensity * light.color);
    }

    // TODO: Blinn-Phong specular shading.

    // TODO: Shadows.

    color
}
