use glam::{Vec3, vec3};

use crate::{
    camera::Camera, color::Color, film::Film, material::Material, render::Scene, shapes::PolyMesh,
};

mod camera;
mod color;
mod film;
mod light;
mod material;
mod ray;
mod render;
mod shapes;

fn main() -> image::ImageResult<()> {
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

    // Cylinder with 3 radial divisions.
    let mut cylinder_3 = PolyMesh {
        vertices: vec![
            vec3(-2.0, 0.0, 5.0),
            vec3(-3.5, 0.0, 5.8660254),
            vec3(-3.5, 0.0, 4.1339746),
            vec3(-2.0, 2.0, 5.0),
            vec3(-3.5, 2.0, 5.8660254),
            vec3(-3.5, 2.0, 4.1339746),
            vec3(-3.0, 0.0, 5.0),
            vec3(-3.0, 2.0, 5.0),
        ],
        triangles: vec![
            (0, 3, 4),
            (0, 4, 1),
            (6, 0, 1),
            (7, 4, 3),
            (1, 4, 5),
            (1, 5, 2),
            (6, 1, 2),
            (7, 5, 4),
            (2, 5, 3),
            (2, 3, 0),
            (6, 2, 0),
            (7, 3, 5),
        ],
        // Flat shading keeps the radial divisions and cap edges visible.
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_2,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    };
    cylinder_3.smooth_shade();
    scene.add_shape(cylinder_3);

    // Cylinder with 6 radial divisions.
    let mut cylinder_6 = PolyMesh {
        vertices: vec![
            vec3(1.0, 0.0, 5.0),
            vec3(0.49999997, 0.0, 5.8660254),
            vec3(-0.50000006, 0.0, 5.8660254),
            vec3(-1.0, 0.0, 5.0),
            vec3(-0.4999999, 0.0, 4.1339746),
            vec3(0.50000036, 0.0, 4.133975),
            vec3(1.0, 2.0, 5.0),
            vec3(0.49999997, 2.0, 5.8660254),
            vec3(-0.50000006, 2.0, 5.8660254),
            vec3(-1.0, 2.0, 5.0),
            vec3(-0.4999999, 2.0, 4.1339746),
            vec3(0.50000036, 2.0, 4.133975),
            vec3(0.0, 0.0, 5.0),
            vec3(0.0, 2.0, 5.0),
        ],
        triangles: vec![
            (0, 6, 7),
            (0, 7, 1),
            (12, 0, 1),
            (13, 7, 6),
            (1, 7, 8),
            (1, 8, 2),
            (12, 1, 2),
            (13, 8, 7),
            (2, 8, 9),
            (2, 9, 3),
            (12, 2, 3),
            (13, 9, 8),
            (3, 9, 10),
            (3, 10, 4),
            (12, 3, 4),
            (13, 10, 9),
            (4, 10, 11),
            (4, 11, 5),
            (12, 4, 5),
            (13, 11, 10),
            (5, 11, 6),
            (5, 6, 0),
            (12, 5, 0),
            (13, 6, 11),
        ],
        // Flat shading keeps the radial divisions and cap edges visible.
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_2,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    };
    cylinder_6.smooth_shade();
    scene.add_shape(cylinder_6);

    // Cylinder with 12 radial divisions.
    let mut cylinder_12 = PolyMesh {
        vertices: vec![
            vec3(4.0, 0.0, 5.0),
            vec3(3.8660254, 0.0, 5.5),
            vec3(3.5, 0.0, 5.8660254),
            vec3(3.0, 0.0, 6.0),
            vec3(2.5, 0.0, 5.8660254),
            vec3(2.1339746, 0.0, 5.5),
            vec3(2.0, 0.0, 5.0),
            vec3(2.1339748, 0.0, 4.5),
            vec3(2.5, 0.0, 4.1339746),
            vec3(3.0, 0.0, 4.0),
            vec3(3.5000005, 0.0, 4.133975),
            vec3(3.8660254, 0.0, 4.5),
            vec3(4.0, 2.0, 5.0),
            vec3(3.8660254, 2.0, 5.5),
            vec3(3.5, 2.0, 5.8660254),
            vec3(3.0, 2.0, 6.0),
            vec3(2.5, 2.0, 5.8660254),
            vec3(2.1339746, 2.0, 5.5),
            vec3(2.0, 2.0, 5.0),
            vec3(2.1339748, 2.0, 4.5),
            vec3(2.5, 2.0, 4.1339746),
            vec3(3.0, 2.0, 4.0),
            vec3(3.5000005, 2.0, 4.133975),
            vec3(3.8660254, 2.0, 4.5),
            vec3(3.0, 0.0, 5.0),
            vec3(3.0, 2.0, 5.0),
        ],
        triangles: vec![
            (0, 12, 13),
            (0, 13, 1),
            (24, 0, 1),
            (25, 13, 12),
            (1, 13, 14),
            (1, 14, 2),
            (24, 1, 2),
            (25, 14, 13),
            (2, 14, 15),
            (2, 15, 3),
            (24, 2, 3),
            (25, 15, 14),
            (3, 15, 16),
            (3, 16, 4),
            (24, 3, 4),
            (25, 16, 15),
            (4, 16, 17),
            (4, 17, 5),
            (24, 4, 5),
            (25, 17, 16),
            (5, 17, 18),
            (5, 18, 6),
            (24, 5, 6),
            (25, 18, 17),
            (6, 18, 19),
            (6, 19, 7),
            (24, 6, 7),
            (25, 19, 18),
            (7, 19, 20),
            (7, 20, 8),
            (24, 7, 8),
            (25, 20, 19),
            (8, 20, 21),
            (8, 21, 9),
            (24, 8, 9),
            (25, 21, 20),
            (9, 21, 22),
            (9, 22, 10),
            (24, 9, 10),
            (25, 22, 21),
            (10, 22, 23),
            (10, 23, 11),
            (24, 10, 11),
            (25, 23, 22),
            (11, 23, 12),
            (11, 12, 0),
            (24, 11, 0),
            (25, 12, 23),
        ],
        // Flat shading keeps the radial divisions and cap edges visible.
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_2,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    };
    cylinder_12.smooth_shade();
    scene.add_shape(cylinder_12);

    scene.add_light(light::Light {
        position: vec3(0.0, 0.1, 10.0),
        color: Color::OIL_1,
        intensity: 0.5,
    });
    scene.add_light(light::Light {
        position: vec3(0.0, 10.0, 5.0),
        color: Color::OIL_1,
        intensity: 1.0,
    });

    // Floor.
    scene.add_shape(PolyMesh {
        vertices: vec![
            vec3(-100.0, 0.0, -100.0),
            vec3(-100.0, 0.0, 100.0),
            vec3(100.0, 0.0, 100.0),
            vec3(100.0, 0.0, -100.0),
        ],
        triangles: vec![(0, 1, 2), (0, 2, 3)],
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_6,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    });

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("mesh.png")
}
