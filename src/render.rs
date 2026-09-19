use glam::Vec3;

use crate::{camera::Camera, color::Color, film::Film, ray::Ray, sphere::Sphere};

pub fn render() {
    let mut film = Film::default();

    let camera = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, film.aspect_ratio(), 60.0);

    let spheres = vec![
        Sphere {
            center: -Vec3::Z * 10.0,
            radius: 1.0,
            color: Color::OIL_1,
        },
        Sphere {
            center: Vec3::new(-3.0, 3.0, -10.0),
            radius: 1.0,
            color: Color::OIL_2,
        },
        Sphere {
            center: Vec3::new(1.0, -2.0, -5.0),
            radius: 1.0,
            color: Color::OIL_3,
        },
        Sphere {
            center: Vec3::new(2.0, 1.0, -7.0),
            radius: 1.0,
            color: Color::OIL_4,
        },
    ];

    let background_color = Color::OIL_6;

    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = film.pixel_to_st(x, y);
            let ray = camera.screen_to_ray(s, t);

            let mut closest_t = f32::INFINITY;
            let mut pixel_color = background_color;

            for sphere in &spheres {
                // Sphere::hit currently consumes the Ray, so recreate it per test.
                if let Some(hit) =
                    sphere.hit(Ray::new(ray.origin(), ray.direction()), 0.001, closest_t)
                {
                    closest_t = hit.t;
                    pixel_color = sphere.color;

                    // Available for shading:
                    // hit.p
                    // hit.normal
                }
            }

            film.set_pixel_color(x, y, pixel_color);
        }
    }

    if let Err(why) = film.save_to_image("output.png") {
        eprintln!("{}", why);
    }
}
