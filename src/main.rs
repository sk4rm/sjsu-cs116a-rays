use std::error::Error;

use glam::{Mat4, Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    material::simple_diffuse,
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

    let mut chicken = PolyMesh::load_obj("assets/chicken_tris.obj")?;
    chicken.material = simple_diffuse(Color::WHITE);

    // Move chicken to origin.
    chicken.transform(Mat4::from_translation(-chicken.position()));
    // Scale it down so we can see it.
    chicken.transform(Mat4::from_scale(Vec3::splat(0.02)));
    // Rotate it a bit.
    chicken.transform(Mat4::from_rotation_y(30f32.to_radians()));
    // Move chicken to camera target.
    chicken.transform(Mat4::from_translation(vec3(0.0, 2.0, 5.0)));

    scene.add_shape(chicken);

    // let mut cylinder_3 = PolyMesh::load_obj("assets/cylinder_3.obj")?;
    // cylinder_3.material = simple_diffuse(Color::OIL_2);
    // scene.add_shape(cylinder_3);

    // let mut cylinder_6 = PolyMesh::load_obj("assets/cylinder_6.obj")?;
    // cylinder_6.material = simple_diffuse(Color::OIL_2);
    // scene.add_shape(cylinder_6);

    // let mut cylinder_12 = PolyMesh::load_obj("assets/cylinder_12.obj")?;
    // cylinder_12.material = simple_diffuse(Color::OIL_2);
    // scene.add_shape(cylinder_12);

    let mut floor = PolyMesh::load_obj("assets/floor.obj")?;
    floor.material = simple_diffuse(Color::OIL_6);
    scene.add_shape(floor);

    scene.add_light(light::Light {
        position: vec3(-3.0, 10.0, 0.0),
        color: Color::from(0xff0000),
        intensity: 0.4,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 10.0, 0.0),
        color: Color::from(0x0000ff),
        intensity: 0.4,
    });
    scene.add_light(light::Light {
        position: vec3(3.0, 10.0, 0.0),
        color: Color::from(0x00ff00),
        intensity: 0.4,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 5.0, 10.0),
        color: Color::WHITE,
        intensity: 0.4,
    });

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("mesh.png")?;

    Ok(())
}
