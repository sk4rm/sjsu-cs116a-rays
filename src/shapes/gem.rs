use std::f32::consts::PI;

use glam::vec3;

use crate::{
    color::Color,
    material::{Dielectric, Material},
    shapes::{PolyMesh, Triangle},
};

pub fn brilliant_diamond() -> PolyMesh {
    let r = 0.5;

    let mut girdle_top = Vec::new();
    let mut girdle_bot = Vec::new();
    for i in 0..16 {
        let theta = i as f32 * 2.0 * PI / 16.0;
        let (x, z) = (r * theta.cos(), -r * theta.sin());
        girdle_top.push(vec3(x, 0.03, z));
        girdle_bot.push(vec3(x, 0.0, z));
    }

    let mut facets = Vec::new();

    // Girdle ring
    for i in 0..16 {
        // A ----- B    Triangles: ACB, CDB
        // |    /  |
        // |  /    |    C = A + 16
        // C ----- D    D = B + 16

        let j = (i + 1) % 16;
        facets.push(Triangle {
            vertices: [i, i + 16, j],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
        facets.push(Triangle {
            vertices: [i + 16, j + 16, j],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
    }

    let diamond = Material {
        diffuse: Color::WHITE,
        specular: Color::WHITE,
        phong_exponent: 100.0,
        reflectivity: 0.5,
        dielectric: Some(Dielectric {
            ior: 2.417,
            absorption: Color::BLACK,
        }),
        texture_image: None,
    };

    PolyMesh {
        vertices: girdle_top.into_iter().chain(girdle_bot).collect(),
        triangles: facets,
        material: diamond,
        ..Default::default()
    }
}
