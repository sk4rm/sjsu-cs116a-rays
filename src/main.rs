use std::error::Error;

use glam::{Mat4, Vec3, vec3};
use image::{Rgba32FImage, RgbaImage};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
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
    let camera = Camera::new(
        vec3(1.6, 3.0, 10.5),
        vec3(3.0, 1.0, 5.0), // vec3(-0.25, 1.0, 5.5),
        Vec3::Y,
        4.0 / 3.0,
        70.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    let mut chicken = PolyMesh::load_obj("assets/chicken_tris.obj")?;
    let mut chicken_material = simple_diffuse(Color::WHITE);
    chicken_material.texture_image = Some(image::open("assets/earth-map.jpg")?);
    chicken.material = chicken_material;
    chicken.transform(Mat4::from_translation(-chicken.position()));
    chicken.transform(Mat4::from_scale(Vec3::splat(0.02)));
    chicken.transform(Mat4::from_translation(vec3(-0.25, 1.0, 5.5)));
    scene.add_shape(chicken);

    let mut earth = Sphere {
        center: vec3(3.0, 1.0, 5.0),
        radius: 1.0,
        material: simple_diffuse(Color::WHITE),
    };
    earth.material.texture_image = Some(image::open("assets/earth-map.jpg")?);
    scene.add_shape(earth);

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("renders/mesh.png")?;

    Ok(())
}
