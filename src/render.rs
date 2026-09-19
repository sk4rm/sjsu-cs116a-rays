use glam::Vec3;

use crate::{camera::Camera, color::Color, film::Film, ray::Ray, sphere::Sphere};

pub fn render() {
    let camera = Camera::default();
    let mut film = Film::default();

    let spheres = vec![
        Sphere {
            center: -Vec3::Z * 10.0,
            radius: 1.0,
            color: Color::new(0.0, 0.0, 1.0, 1.0),
        },
        Sphere {
            center: Vec3::new(-3.0, 3.0, -10.0),
            radius: 1.0,
            color: Color::SOFT_PEARL_BLUSH,
        },
        Sphere {
            center: Vec3::new(1.0, -2.0, -5.0),
            radius: 1.0,
            color: Color::ETHEREAL_LILAC,
        },
        Sphere {
            center: Vec3::new(2.0, 1.0, -7.0),
            radius: 1.0,
            color: Color::PERIWINKLE_GLOW,
        },
    ];

    for y in 0..film.height() {
        for x in 0..film.width() {
            let (s, t) = film.pixel_to_st(x, y);
            let ray = camera.screen_to_ray(s, t);

            let mut closest_t = f32::INFINITY;
            let mut pixel_color = Color::BLACK;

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
