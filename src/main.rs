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
        // Radial side normals and separate cap normals keep the rims sharp.
        normals: vec![
            Vec3::X,
            vec3(-0.5, 0.0, 0.8660254),
            vec3(-0.5, 0.0, -0.8660254),
            -Vec3::Y,
            Vec3::Y,
        ],
        triangles: vec![
            Triangle {
                vertices: [0, 3, 4],
                normals: Some([0, 0, 1]),
            },
            Triangle {
                vertices: [0, 4, 1],
                normals: Some([0, 1, 1]),
            },
            Triangle {
                vertices: [6, 0, 1],
                normals: Some([3, 3, 3]),
            },
            Triangle {
                vertices: [7, 4, 3],
                normals: Some([4, 4, 4]),
            },
            Triangle {
                vertices: [1, 4, 5],
                normals: Some([1, 1, 2]),
            },
            Triangle {
                vertices: [1, 5, 2],
                normals: Some([1, 2, 2]),
            },
            Triangle {
                vertices: [6, 1, 2],
                normals: Some([3, 3, 3]),
            },
            Triangle {
                vertices: [7, 5, 4],
                normals: Some([4, 4, 4]),
            },
            Triangle {
                vertices: [2, 5, 3],
                normals: Some([2, 2, 0]),
            },
            Triangle {
                vertices: [2, 3, 0],
                normals: Some([2, 0, 0]),
            },
            Triangle {
                vertices: [6, 2, 0],
                normals: Some([3, 3, 3]),
            },
            Triangle {
                vertices: [7, 3, 5],
                normals: Some([4, 4, 4]),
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
        // Radial side normals and separate cap normals keep the rims sharp.
        normals: vec![
            Vec3::X,
            vec3(0.5, 0.0, 0.8660254),
            vec3(-0.5, 0.0, 0.8660254),
            -Vec3::X,
            vec3(-0.5, 0.0, -0.8660254),
            vec3(0.5, 0.0, -0.8660254),
            -Vec3::Y,
            Vec3::Y,
        ],
        triangles: vec![
            Triangle {
                vertices: [0, 6, 7],
                normals: Some([0, 0, 1]),
            },
            Triangle {
                vertices: [0, 7, 1],
                normals: Some([0, 1, 1]),
            },
            Triangle {
                vertices: [12, 0, 1],
                normals: Some([6, 6, 6]),
            },
            Triangle {
                vertices: [13, 7, 6],
                normals: Some([7, 7, 7]),
            },
            Triangle {
                vertices: [1, 7, 8],
                normals: Some([1, 1, 2]),
            },
            Triangle {
                vertices: [1, 8, 2],
                normals: Some([1, 2, 2]),
            },
            Triangle {
                vertices: [12, 1, 2],
                normals: Some([6, 6, 6]),
            },
            Triangle {
                vertices: [13, 8, 7],
                normals: Some([7, 7, 7]),
            },
            Triangle {
                vertices: [2, 8, 9],
                normals: Some([2, 2, 3]),
            },
            Triangle {
                vertices: [2, 9, 3],
                normals: Some([2, 3, 3]),
            },
            Triangle {
                vertices: [12, 2, 3],
                normals: Some([6, 6, 6]),
            },
            Triangle {
                vertices: [13, 9, 8],
                normals: Some([7, 7, 7]),
            },
            Triangle {
                vertices: [3, 9, 10],
                normals: Some([3, 3, 4]),
            },
            Triangle {
                vertices: [3, 10, 4],
                normals: Some([3, 4, 4]),
            },
            Triangle {
                vertices: [12, 3, 4],
                normals: Some([6, 6, 6]),
            },
            Triangle {
                vertices: [13, 10, 9],
                normals: Some([7, 7, 7]),
            },
            Triangle {
                vertices: [4, 10, 11],
                normals: Some([4, 4, 5]),
            },
            Triangle {
                vertices: [4, 11, 5],
                normals: Some([4, 5, 5]),
            },
            Triangle {
                vertices: [12, 4, 5],
                normals: Some([6, 6, 6]),
            },
            Triangle {
                vertices: [13, 11, 10],
                normals: Some([7, 7, 7]),
            },
            Triangle {
                vertices: [5, 11, 6],
                normals: Some([5, 5, 0]),
            },
            Triangle {
                vertices: [5, 6, 0],
                normals: Some([5, 0, 0]),
            },
            Triangle {
                vertices: [12, 5, 0],
                normals: Some([6, 6, 6]),
            },
            Triangle {
                vertices: [13, 6, 11],
                normals: Some([7, 7, 7]),
            },
        ],
        material: simple_diffuse(Color::OIL_2),
    };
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
        // Radial side normals and separate cap normals keep the rims sharp.
        normals: vec![
            Vec3::X,
            vec3(0.8660254, 0.0, 0.5),
            vec3(0.5, 0.0, 0.8660254),
            Vec3::Z,
            vec3(-0.5, 0.0, 0.8660254),
            vec3(-0.8660254, 0.0, 0.5),
            -Vec3::X,
            vec3(-0.8660254, 0.0, -0.5),
            vec3(-0.5, 0.0, -0.8660254),
            -Vec3::Z,
            vec3(0.5, 0.0, -0.8660254),
            vec3(0.8660254, 0.0, -0.5),
            -Vec3::Y,
            Vec3::Y,
        ],
        triangles: vec![
            Triangle {
                vertices: [0, 12, 13],
                normals: Some([0, 0, 1]),
            },
            Triangle {
                vertices: [0, 13, 1],
                normals: Some([0, 1, 1]),
            },
            Triangle {
                vertices: [24, 0, 1],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 13, 12],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [1, 13, 14],
                normals: Some([1, 1, 2]),
            },
            Triangle {
                vertices: [1, 14, 2],
                normals: Some([1, 2, 2]),
            },
            Triangle {
                vertices: [24, 1, 2],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 14, 13],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [2, 14, 15],
                normals: Some([2, 2, 3]),
            },
            Triangle {
                vertices: [2, 15, 3],
                normals: Some([2, 3, 3]),
            },
            Triangle {
                vertices: [24, 2, 3],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 15, 14],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [3, 15, 16],
                normals: Some([3, 3, 4]),
            },
            Triangle {
                vertices: [3, 16, 4],
                normals: Some([3, 4, 4]),
            },
            Triangle {
                vertices: [24, 3, 4],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 16, 15],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [4, 16, 17],
                normals: Some([4, 4, 5]),
            },
            Triangle {
                vertices: [4, 17, 5],
                normals: Some([4, 5, 5]),
            },
            Triangle {
                vertices: [24, 4, 5],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 17, 16],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [5, 17, 18],
                normals: Some([5, 5, 6]),
            },
            Triangle {
                vertices: [5, 18, 6],
                normals: Some([5, 6, 6]),
            },
            Triangle {
                vertices: [24, 5, 6],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 18, 17],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [6, 18, 19],
                normals: Some([6, 6, 7]),
            },
            Triangle {
                vertices: [6, 19, 7],
                normals: Some([6, 7, 7]),
            },
            Triangle {
                vertices: [24, 6, 7],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 19, 18],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [7, 19, 20],
                normals: Some([7, 7, 8]),
            },
            Triangle {
                vertices: [7, 20, 8],
                normals: Some([7, 8, 8]),
            },
            Triangle {
                vertices: [24, 7, 8],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 20, 19],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [8, 20, 21],
                normals: Some([8, 8, 9]),
            },
            Triangle {
                vertices: [8, 21, 9],
                normals: Some([8, 9, 9]),
            },
            Triangle {
                vertices: [24, 8, 9],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 21, 20],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [9, 21, 22],
                normals: Some([9, 9, 10]),
            },
            Triangle {
                vertices: [9, 22, 10],
                normals: Some([9, 10, 10]),
            },
            Triangle {
                vertices: [24, 9, 10],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 22, 21],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [10, 22, 23],
                normals: Some([10, 10, 11]),
            },
            Triangle {
                vertices: [10, 23, 11],
                normals: Some([10, 11, 11]),
            },
            Triangle {
                vertices: [24, 10, 11],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 23, 22],
                normals: Some([13, 13, 13]),
            },
            Triangle {
                vertices: [11, 23, 12],
                normals: Some([11, 11, 0]),
            },
            Triangle {
                vertices: [11, 12, 0],
                normals: Some([11, 0, 0]),
            },
            Triangle {
                vertices: [24, 11, 0],
                normals: Some([12, 12, 12]),
            },
            Triangle {
                vertices: [25, 12, 23],
                normals: Some([13, 13, 13]),
            },
        ],
        material: simple_diffuse(Color::OIL_2),
    };
    scene.add_shape(cylinder_12);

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
