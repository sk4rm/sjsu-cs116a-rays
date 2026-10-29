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
        vec3(0.0, 2.0, 10.0),
        vec3(0.0, 0.0, 0.0),
        Vec3::Y,
        4.0 / 3.0,
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    // Pyramid.
    scene.add_shape(PolyMesh {
        vertices: vec![
            vec3(-2.43, 0.0, 2.48), // 0: left base
            vec3(-1.22, 1.0, 3.20), // 1: front base
            vec3(-0.67, 0.0, 2.56), // 2: right base
            vec3(-2.00, 0.0, 0.30), // 3: back base
            vec3(-1.45, 2.2, 2.50), // 4: apex
        ],
        triangles: vec![
            // Four triangular sides
            (0, 1, 4),
            (1, 2, 4),
            (2, 3, 4),
            (3, 0, 4),
            // Bottom
            (0, 2, 1),
            (0, 3, 2),
        ],
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_4,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    });

    // Box.
    scene.add_shape(PolyMesh {
        vertices: vec![
            // Bottom vertices
            vec3(-0.64, 0.0, 2.35), // 0
            vec3(0.50, 0.0, 0.40),  // 1
            vec3(1.65, 0.0, 1.58),  // 2
            vec3(0.35, 0.0, 3.55),  // 3
            // Top vertices
            vec3(-0.64, 1.15, 2.35), // 4
            vec3(0.50, 1.15, 0.40),  // 5
            vec3(1.65, 1.15, 1.58),  // 6
            vec3(0.35, 1.15, 3.55),  // 7
        ],
        triangles: vec![
            // Top
            (4, 6, 5),
            (4, 7, 6),
            // Bottom
            (0, 1, 2),
            (0, 2, 3),
            // Side 1
            (0, 4, 5),
            (0, 5, 1),
            // Side 2
            (1, 5, 6),
            (1, 6, 2),
            // Side 3
            (2, 6, 7),
            (2, 7, 3),
            // Side 4
            (3, 7, 4),
            (3, 4, 0),
        ],
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_3,
            specular: Color::WHITE,
            phong_exponent: 1000.0,
        },
    });

    // Cylinder.
    let mut cylinder = PolyMesh {
        vertices: vec![
            // Bottom ring (y = 0)
            vec3(1.640, 0.0, 4.350), // 0
            vec3(1.590, 0.0, 4.535), // 1
            vec3(1.455, 0.0, 4.670), // 2
            vec3(1.270, 0.0, 4.720), // 3
            vec3(1.085, 0.0, 4.670), // 4
            vec3(0.950, 0.0, 4.535), // 5
            vec3(0.900, 0.0, 4.350), // 6
            vec3(0.950, 0.0, 4.165), // 7
            vec3(1.085, 0.0, 4.030), // 8
            vec3(1.270, 0.0, 3.980), // 9
            vec3(1.455, 0.0, 4.030), // 10
            vec3(1.590, 0.0, 4.165), // 11
            // Top ring (y = 1.35)
            vec3(1.640, 1.35, 4.350), // 12
            vec3(1.590, 1.35, 4.535), // 13
            vec3(1.455, 1.35, 4.670), // 14
            vec3(1.270, 1.35, 4.720), // 15
            vec3(1.085, 1.35, 4.670), // 16
            vec3(0.950, 1.35, 4.535), // 17
            vec3(0.900, 1.35, 4.350), // 18
            vec3(0.950, 1.35, 4.165), // 19
            vec3(1.085, 1.35, 4.030), // 20
            vec3(1.270, 1.35, 3.980), // 21
            vec3(1.455, 1.35, 4.030), // 22
            vec3(1.590, 1.35, 4.165), // 23
            // Cap centers
            vec3(1.270, 0.0, 4.350),  // 24: bottom
            vec3(1.270, 1.35, 4.350), // 25: top
        ],
        triangles: vec![
            // Curved side (12 rectangular sections)
            (0, 12, 13),
            (0, 13, 1),
            (1, 13, 14),
            (1, 14, 2),
            (2, 14, 15),
            (2, 15, 3),
            (3, 15, 16),
            (3, 16, 4),
            (4, 16, 17),
            (4, 17, 5),
            (5, 17, 18),
            (5, 18, 6),
            (6, 18, 19),
            (6, 19, 7),
            (7, 19, 20),
            (7, 20, 8),
            (8, 20, 21),
            (8, 21, 9),
            (9, 21, 22),
            (9, 22, 10),
            (10, 22, 23),
            (10, 23, 11),
            (11, 23, 12),
            (11, 12, 0),
            // Top circular cap
            (25, 13, 12),
            (25, 14, 13),
            (25, 15, 14),
            (25, 16, 15),
            (25, 17, 16),
            (25, 18, 17),
            (25, 19, 18),
            (25, 20, 19),
            (25, 21, 20),
            (25, 22, 21),
            (25, 23, 22),
            (25, 12, 23),
            // Bottom circular cap
            (24, 0, 1),
            (24, 1, 2),
            (24, 2, 3),
            (24, 3, 4),
            (24, 4, 5),
            (24, 5, 6),
            (24, 6, 7),
            (24, 7, 8),
            (24, 8, 9),
            (24, 9, 10),
            (24, 10, 11),
            (24, 11, 0),
        ],
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_2,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    };
    cylinder.compute_vertex_normals();
    scene.add_shape(cylinder);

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
