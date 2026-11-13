use std::error::Error;

use glam::{Mat4, Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::simple_diffuse,
    render::Scene,
    shapes::{PolyMesh, Sphere},
};

mod camera;
mod color;
mod film;
mod light;
mod material;
mod ray;
mod render;
mod shapes;

fn main() -> Result<(), Box<dyn Error>> {
    // Looking at the Earth from the -X side, which is where the Americas are.
    let camera = Camera::new(
        vec3(-0.8, 2.3, 5.6),
        vec3(3.0, 1.0, 5.7),
        vec3(0.0, 1.0, -0.35), // Rolled a little so the Earth's axis looks tilted.
        4.0 / 3.0,
        45.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);
    scene.background = Color::BLACK;
    scene.ambient = 0.04;

    // Sun
    scene.add_light(Light {
        position: vec3(-7.0, 7.0, -4.0),
        color: Color::from(0xfff4e0),
        intensity: 1.1,
    });

    let mut earth = Sphere {
        center: vec3(3.0, 1.0, 5.0),
        radius: 1.0,
        material: simple_diffuse(Color::WHITE),
    };
    earth.material.texture_image = Some(image::open("assets/earth-map.jpg")?);
    scene.add_shape(earth);

    let moon = Sphere {
        center: vec3(8.0, 2.4, 8.6),
        radius: 0.27,
        material: simple_diffuse(Color::from(0xb8b4ac)),
    };
    scene.add_shape(moon);

    let mut chicken = PolyMesh::load_obj("assets/chicken_tris.obj")?;
    chicken.material = simple_diffuse(Color::OIL_1);
    chicken.transform(Mat4::from_translation(-chicken.position()));
    chicken.transform(Mat4::from_scale(Vec3::splat(0.0025)));
    chicken.transform(Mat4::from_rotation_y(-90f32.to_radians()));
    chicken.transform(Mat4::from_translation(vec3(2.2, 0.5, 6.9)));
    scene.add_shape(chicken);

    // Stars are small bright spheres scattered far behind the Earth, lit by the sun.
    // They sit much farther away than the sun so they never cast shadows on the Earth.
    let mut seed: u32 = 0x2545f491;
    let mut random = || {
        // Xorshift, returns a number in [0, 1).
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1 << 24) as f32
    };
    for _ in 0..700 {
        let brightness = 0.45 + 0.55 * random();
        let warmth = random(); // 0 is bluish, 1 is yellowish.
        let star = Sphere {
            center: vec3(
                60.0 + 40.0 * random(),
                -45.0 + 90.0 * random(),
                -55.0 + 120.0 * random(),
            ),
            radius: 0.05 + 0.17 * random() * random(),
            material: simple_diffuse(
                brightness
                    * Color {
                        r: 0.8 + 0.2 * warmth,
                        g: 0.9,
                        b: 1.0 - 0.25 * warmth,
                    },
            ),
        };
        scene.add_shape(star);
    }

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("renders/earth.png")?;

    Ok(())
}
