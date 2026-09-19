use glam::Vec3;

use crate::{camera::Camera, color::Color, film::Film, sphere::Sphere};

pub fn render() {
    let mut film = Film::new(1024, 768);
    let camera = Camera::new(
        Vec3::new(10.0, -10.0, 0.0),
        Vec3::new(0.0, 0.0, -7.0),
        Vec3::Y,
        film.aspect_ratio(),
        60.0,
    );

    let mut spheres = Vec::<Sphere>::new();
    for i in vec![-5, 0, 5] {
        for j in vec![-5, 0, 5] {
            for k in [-10, -7, -5] {
                let sphere = Sphere {
                    center: Vec3::new(i as f32, j as f32, k as f32),
                    radius: 1.0,
                    color: if let -10 = k {
                        Color::OIL_1
                    } else if let -7 = k {
                        Color::OIL_2
                    } else {
                        Color::OIL_3
                    },
                };

                spheres.push(sphere);
            }
        }
    }

    let background_color = Color::OIL_6;

    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = film.pixel_to_st(x, y);
            let ray = camera.screen_to_ray(s, t);

            let mut closest_t = f32::INFINITY;
            let mut pixel_color = background_color;

            for sphere in &spheres {
                // Sphere::hit currently consumes the Ray, so recreate it per test.
                if let Some(hit) = sphere.hit(ray, 0.001, closest_t) {
                    closest_t = hit.t;
                    pixel_color = sphere.color;
                }
            }

            film.set_pixel_color(x, y, pixel_color);
        }
    }

    if let Err(why) = film.save_to_image("output.png") {
        eprintln!("{}", why);
    }
}
