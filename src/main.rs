use std::error::Error;

use glam::{Mat4, Quat, Vec3, vec3};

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
        vec3(1.6, 3.0, 10.5),
        vec3(-0.25, 1.0, 5.5),
        Vec3::Y,
        4.0 / 3.0,
        34.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    // let mut chicken = PolyMesh::load_obj("assets/chicken_tris.obj")?;
    // chicken.material = simple_diffuse(Color::WHITE);
    // // Move chicken to origin.
    // chicken.transform(Mat4::from_translation(-chicken.position()));
    // // Scale it down so we can see it.
    // chicken.transform(Mat4::from_scale(Vec3::splat(0.02)));
    // // Rotate it a bit.
    // chicken.transform(Mat4::from_rotation_y(30f32.to_radians()));
    // // Move chicken to camera target.
    // chicken.transform(Mat4::from_translation(vec3(0.0, 2.0, 5.0)));
    // scene.add_shape(chicken);

    // let mut cylinder_3 = PolyMesh::load_obj("assets/cylinder_3.obj")?;
    // cylinder_3.material = simple_diffuse(Color::OIL_2);
    // scene.add_shape(cylinder_3);

    // let mut cylinder_6 = PolyMesh::load_obj("assets/cylinder_6.obj")?;
    // cylinder_6.material = simple_diffuse(Color::OIL_2);
    // scene.add_shape(cylinder_6);

    // let mut cylinder_12 = PolyMesh::load_obj("assets/cylinder_12.obj")?;
    // cylinder_12.material = simple_diffuse(Color::OIL_2);
    // scene.add_shape(cylinder_12);

    // let mut floor = PolyMesh::load_obj("assets/floor.obj")?;
    // floor.material = simple_diffuse(Color::OIL_6);
    // scene.add_shape(floor);

    let mut vase = PolyMesh::load_obj("assets/vase.obj")?;
    vase.transform(Mat4::from_rotation_translation(
        Quat::from_rotation_y(-40f32.to_radians()) * Quat::from_rotation_z(-2f32.to_radians()),
        vec3(0.0, 1.0, 5.5) - vase.position(),
    ));
    vase.material = simple_diffuse(Color::from(0xf2e6d8));
    scene.add_shape(vase);

    scene.add_light(light::Light {
        position: vec3(-3.0, 3.0, 7.0),
        color: Color::from(0xff9b68),
        intensity: 0.8,
    });
    scene.add_light(light::Light {
        position: vec3(3.0, 4.0, 6.0),
        color: Color::from(0x63c7e0),
        intensity: 0.7,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 5.0, 3.0),
        color: Color::from(0xd0b2ff),
        intensity: 0.4,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 2.5, 9.0),
        color: Color::from(0xffebce),
        intensity: 0.12,
    });

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("renders/mesh.png")?;

    Ok(())
}
