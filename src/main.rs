use glam::{Vec3, vec3};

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
    let cylinder_3 = PolyMesh {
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
        normals: vec![],
        triangles: vec![
            Triangle {
                vertices: [0, 3, 4],
                normals: None,
            },
            Triangle {
                vertices: [0, 4, 1],
                normals: None,
            },
            Triangle {
                vertices: [6, 0, 1],
                normals: None,
            },
            Triangle {
                vertices: [7, 4, 3],
                normals: None,
            },
            Triangle {
                vertices: [1, 4, 5],
                normals: None,
            },
            Triangle {
                vertices: [1, 5, 2],
                normals: None,
            },
            Triangle {
                vertices: [6, 1, 2],
                normals: None,
            },
            Triangle {
                vertices: [7, 5, 4],
                normals: None,
            },
            Triangle {
                vertices: [2, 5, 3],
                normals: None,
            },
            Triangle {
                vertices: [2, 3, 0],
                normals: None,
            },
            Triangle {
                vertices: [6, 2, 0],
                normals: None,
            },
            Triangle {
                vertices: [7, 3, 5],
                normals: None,
            },
        ],
        material: simple_diffuse(Color::OIL_2),
    };
    scene.add_shape(cylinder_3);

    // Cylinder with 6 radial divisions.
    let cylinder_6 = PolyMesh {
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
        normals: vec![],
        triangles: vec![
            Triangle {
                vertices: [0, 6, 7],
                normals: None,
            },
            Triangle {
                vertices: [0, 7, 1],
                normals: None,
            },
            Triangle {
                vertices: [12, 0, 1],
                normals: None,
            },
            Triangle {
                vertices: [13, 7, 6],
                normals: None,
            },
            Triangle {
                vertices: [1, 7, 8],
                normals: None,
            },
            Triangle {
                vertices: [1, 8, 2],
                normals: None,
            },
            Triangle {
                vertices: [12, 1, 2],
                normals: None,
            },
            Triangle {
                vertices: [13, 8, 7],
                normals: None,
            },
            Triangle {
                vertices: [2, 8, 9],
                normals: None,
            },
            Triangle {
                vertices: [2, 9, 3],
                normals: None,
            },
            Triangle {
                vertices: [12, 2, 3],
                normals: None,
            },
            Triangle {
                vertices: [13, 9, 8],
                normals: None,
            },
            Triangle {
                vertices: [3, 9, 10],
                normals: None,
            },
            Triangle {
                vertices: [3, 10, 4],
                normals: None,
            },
            Triangle {
                vertices: [12, 3, 4],
                normals: None,
            },
            Triangle {
                vertices: [13, 10, 9],
                normals: None,
            },
            Triangle {
                vertices: [4, 10, 11],
                normals: None,
            },
            Triangle {
                vertices: [4, 11, 5],
                normals: None,
            },
            Triangle {
                vertices: [12, 4, 5],
                normals: None,
            },
            Triangle {
                vertices: [13, 11, 10],
                normals: None,
            },
            Triangle {
                vertices: [5, 11, 6],
                normals: None,
            },
            Triangle {
                vertices: [5, 6, 0],
                normals: None,
            },
            Triangle {
                vertices: [12, 5, 0],
                normals: None,
            },
            Triangle {
                vertices: [13, 6, 11],
                normals: None,
            },
        ],
        material: simple_diffuse(Color::OIL_2),
    };
    // cylinder_6.smooth_shade();
    scene.add_shape(cylinder_6);

    // Cylinder with 12 radial divisions.
    let cylinder_12 = PolyMesh {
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
        normals: vec![],
        triangles: vec![
            Triangle {
                vertices: [0, 12, 13],
                normals: None,
            },
            Triangle {
                vertices: [0, 13, 1],
                normals: None,
            },
            Triangle {
                vertices: [24, 0, 1],
                normals: None,
            },
            Triangle {
                vertices: [25, 13, 12],
                normals: None,
            },
            Triangle {
                vertices: [1, 13, 14],
                normals: None,
            },
            Triangle {
                vertices: [1, 14, 2],
                normals: None,
            },
            Triangle {
                vertices: [24, 1, 2],
                normals: None,
            },
            Triangle {
                vertices: [25, 14, 13],
                normals: None,
            },
            Triangle {
                vertices: [2, 14, 15],
                normals: None,
            },
            Triangle {
                vertices: [2, 15, 3],
                normals: None,
            },
            Triangle {
                vertices: [24, 2, 3],
                normals: None,
            },
            Triangle {
                vertices: [25, 15, 14],
                normals: None,
            },
            Triangle {
                vertices: [3, 15, 16],
                normals: None,
            },
            Triangle {
                vertices: [3, 16, 4],
                normals: None,
            },
            Triangle {
                vertices: [24, 3, 4],
                normals: None,
            },
            Triangle {
                vertices: [25, 16, 15],
                normals: None,
            },
            Triangle {
                vertices: [4, 16, 17],
                normals: None,
            },
            Triangle {
                vertices: [4, 17, 5],
                normals: None,
            },
            Triangle {
                vertices: [24, 4, 5],
                normals: None,
            },
            Triangle {
                vertices: [25, 17, 16],
                normals: None,
            },
            Triangle {
                vertices: [5, 17, 18],
                normals: None,
            },
            Triangle {
                vertices: [5, 18, 6],
                normals: None,
            },
            Triangle {
                vertices: [24, 5, 6],
                normals: None,
            },
            Triangle {
                vertices: [25, 18, 17],
                normals: None,
            },
            Triangle {
                vertices: [6, 18, 19],
                normals: None,
            },
            Triangle {
                vertices: [6, 19, 7],
                normals: None,
            },
            Triangle {
                vertices: [24, 6, 7],
                normals: None,
            },
            Triangle {
                vertices: [25, 19, 18],
                normals: None,
            },
            Triangle {
                vertices: [7, 19, 20],
                normals: None,
            },
            Triangle {
                vertices: [7, 20, 8],
                normals: None,
            },
            Triangle {
                vertices: [24, 7, 8],
                normals: None,
            },
            Triangle {
                vertices: [25, 20, 19],
                normals: None,
            },
            Triangle {
                vertices: [8, 20, 21],
                normals: None,
            },
            Triangle {
                vertices: [8, 21, 9],
                normals: None,
            },
            Triangle {
                vertices: [24, 8, 9],
                normals: None,
            },
            Triangle {
                vertices: [25, 21, 20],
                normals: None,
            },
            Triangle {
                vertices: [9, 21, 22],
                normals: None,
            },
            Triangle {
                vertices: [9, 22, 10],
                normals: None,
            },
            Triangle {
                vertices: [24, 9, 10],
                normals: None,
            },
            Triangle {
                vertices: [25, 22, 21],
                normals: None,
            },
            Triangle {
                vertices: [10, 22, 23],
                normals: None,
            },
            Triangle {
                vertices: [10, 23, 11],
                normals: None,
            },
            Triangle {
                vertices: [24, 10, 11],
                normals: None,
            },
            Triangle {
                vertices: [25, 23, 22],
                normals: None,
            },
            Triangle {
                vertices: [11, 23, 12],
                normals: None,
            },
            Triangle {
                vertices: [11, 12, 0],
                normals: None,
            },
            Triangle {
                vertices: [24, 11, 0],
                normals: None,
            },
            Triangle {
                vertices: [25, 12, 23],
                normals: None,
            },
        ],
        material: simple_diffuse(Color::OIL_2),
    };
    // cylinder_12.smooth_shade();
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
        normals: vec![Vec3::Y],
        triangles: vec![
            Triangle {
                vertices: [0, 1, 2],
                normals: Some([0, 0, 0]),
            },
            Triangle {
                vertices: [0, 2, 3],
                normals: Some([0, 0, 0]),
            },
        ],
        material: simple_diffuse(Color::OIL_6),
    });

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("mesh.png")
}
