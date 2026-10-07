use glam::{Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::Scene,
    shapes::{Plane, Sphere},
};

mod camera;
mod color;
mod film;
mod light;
mod material;
mod ray;
mod render;
mod shapes;

fn sphere(center: Vec3, radius: f32, color: u32, gloss: f32) -> Sphere {
    Sphere {
        center,
        radius,
        material: Material {
            diffuse: Color::from(color),
            specular: 0.35 * Color::WHITE,
            phong_exponent: gloss,
        },
    }
}

fn light(position: Vec3, color: u32, intensity: f32) -> Light {
    Light {
        position,
        color: Color::from(color),
        intensity,
    }
}

fn composition(
    camera: Camera,
    spheres: [Sphere; 4],
    lights: [Light; 2],
    floor_color: u32,
) -> Scene {
    let mut scene = Scene::new(camera);
    for sphere in spheres {
        scene.add_shape(sphere);
    }
    scene.add_shape(Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material: Material {
            diffuse: Color::from(floor_color),
            specular: Color::BLACK,
            phong_exponent: 1.0,
        },
    });
    for light in lights {
        scene.add_light(light);
    }
    scene
}

fn main() -> image::ImageResult<()> {
    let mut film = Film::new(1024, 768);
    let camera = |origin, target, fov| {
        Camera::new(
            origin,
            target,
            Vec3::Y,
            film.aspect_ratio(),
            fov,
            0.001,
            1000.0,
        )
    };

    let scene_1 = composition(
        camera(vec3(7.0, 5.5, 12.0), vec3(0.0, 1.1, 0.0), 39.0),
        [
            sphere(vec3(-1.7, 1.65, -0.7), 1.65, 0xc65d38, 24.0),
            sphere(vec3(1.6, 1.15, -0.3), 1.15, 0x258b86, 70.0),
            sphere(vec3(-0.5, 0.65, 2.0), 0.65, 0xe5b64a, 40.0),
            sphere(vec3(2.1, 0.45, 1.9), 0.45, 0xf3ddd0, 100.0),
        ],
        [
            light(vec3(-5.0, 7.0, 5.0), 0xffdfb0, 0.85),
            light(vec3(5.0, 4.0, -3.0), 0xb0dcff, 0.45),
        ],
        0xb69b80,
    );

    let scene_2 = composition(
        camera(vec3(0.0, 5.0, 16.0), vec3(0.0, 2.6, 0.0), 40.0),
        [
            sphere(vec3(-3.0, 0.8, 0.8), 0.8, 0x24b9c7, 100.0),
            sphere(vec3(-1.1, 2.0, -0.4), 1.05, 0x6260ce, 90.0),
            sphere(vec3(1.1, 3.45, 0.3), 0.9, 0xdf5794, 100.0),
            sphere(vec3(3.0, 4.65, -0.5), 0.55, 0xf6be57, 120.0),
        ],
        [
            light(vec3(-5.0, 7.0, 6.0), 0xa8eaff, 0.8),
            light(vec3(5.0, 6.0, 2.0), 0xffaddb, 0.65),
        ],
        0x232c46,
    );

    let scene_3 = composition(
        camera(vec3(0.0, 13.0, 5.5), vec3(0.0, 0.4, 0.0), 41.0),
        [
            sphere(vec3(-1.4, 1.5, -0.7), 1.5, 0x316da9, 65.0),
            sphere(vec3(1.5, 1.0, -1.9), 1.0, 0xe57e68, 35.0),
            sphere(vec3(2.0, 0.7, 0.6), 0.7, 0x6dbbaa, 75.0),
            sphere(vec3(0.4, 0.45, 2.0), 0.45, 0xf4e6bb, 110.0),
        ],
        [
            light(vec3(-6.0, 7.0, -4.0), 0xffedcf, 0.85),
            light(vec3(5.0, 5.0, 4.0), 0xc1e5ff, 0.4),
        ],
        0x8da5ad,
    );

    for (path, scene) in [
        ("scene_1.png", scene_1),
        ("scene_2.png", scene_2),
        ("scene_3.png", scene_3),
    ] {
        println!("Rendering {path}...");
        scene.render(&mut film);
        film.save_to_image(path)?;
        println!("Saved {path}");
    }

    Ok(())
}
