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
    let light_position = vec3(0.0, 1.0, 5.0);
    let camera = Camera::new(
        light_position + vec3(0.0, 7.0, 11.0),
        light_position,
        Vec3::Y,
        4.0 / 3.0,
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    // A washer with a rectangular cross-section, centered around the light.
    let segments = 32;
    let outer_radius = 3.0;
    let inner_radius = 1.5;
    let half_height = 0.6;
    let mut vertices = Vec::with_capacity(4 * segments);
    let mut triangles = Vec::with_capacity(8 * segments);

    // Four shared rings: outer bottom/top, then inner bottom/top.
    for (radius, height) in [
        (outer_radius, -half_height),
        (outer_radius, half_height),
        (inner_radius, -half_height),
        (inner_radius, half_height),
    ] {
        for i in 0..segments {
            let angle = std::f32::consts::TAU * i as f32 / segments as f32;
            let (sin, cos) = angle.sin_cos();
            vertices.push(light_position + vec3(radius * cos, height, radius * sin));
        }
    }

    for i in 0..segments {
        let next = (i + 1) % segments;
        let (ob, ot, ib, it) = (i, segments + i, 2 * segments + i, 3 * segments + i);
        let (ob_next, ot_next, ib_next, it_next) = (
            next,
            segments + next,
            2 * segments + next,
            3 * segments + next,
        );

        triangles.extend([
            // Outer wall: normals point away from the axis.
            (ob, ot, ot_next),
            (ob, ot_next, ob_next),
            // Inner wall: normals point into the hole.
            (ib, ib_next, it_next),
            (ib, it_next, it),
            // Flat top and bottom annuli.
            (ot, it, it_next),
            (ot, it_next, ot_next),
            (ob, ob_next, ib_next),
            (ob, ib_next, ib),
        ]);
    }

    scene.add_shape(PolyMesh {
        vertices,
        triangles,
        // Keep the rims sharp without splitting positions. Dense wall segments
        // approximate the cylindrical sides without averaging across the caps.
        vertex_normals: vec![],
        material: Material {
            diffuse: Color::OIL_2,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    });

    scene.add_light(light::Light {
        position: light_position,
        color: Color::OIL_1,
        intensity: 1.0,
    });

    scene.add_light(light::Light {
        position: vec3(5.0, 0.1, 5.0),
        color: Color::OIL_2,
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
