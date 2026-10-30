use std::error::Error;

use glam::{Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    render::Scene,
    shapes::{PolyMesh, Triangle},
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
    let camera = Camera::new(
        vec3(0.0, 8.0, 16.0),
        vec3(0.0, 1.0, 5.0),
        Vec3::Y,
        4.0 / 3.0,
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    let mesh = PolyMesh::load_obj("assets/cylinder_3.obj")?;
    scene.add_shape(mesh);

    scene.add_light(light::Light {
        position: vec3(-3.0, 10.0, 0.0),
        color: Color::from(0xff0000),
        intensity: 1.0,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 10.0, 0.0),
        color: Color::from(0x0000ff),
        intensity: 1.0,
    });
    scene.add_light(light::Light {
        position: vec3(3.0, 10.0, 0.0),
        color: Color::from(0x00ff00),
        intensity: 1.0,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 5.0, 10.0),
        color: Color::WHITE,
        intensity: 1.0,
    });

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("mesh.png")?;

    Ok(())
}
