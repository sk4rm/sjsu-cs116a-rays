use std::f32::consts::PI;

use glam::{Vec3, vec3};

use crate::{
    color::Color,
    material::{Dielectric, Material},
    shapes::{PolyMesh, Triangle},
};

pub fn brilliant_diamond() -> PolyMesh {
    let mut vertices = Vec::new();
    let mut facets = Vec::new();

    let r = 0.5;

    // Girdle ring, vertices 0-31
    let mut girdle_top = Vec::new(); // Vertices 0-15
    let mut girdle_bot = Vec::new(); // Vertices 16-31
    for i in 0..16 {
        let theta = i as f32 * 2.0 * PI / 16.0;
        let (x, z) = (r * theta.cos(), -r * theta.sin());
        girdle_top.push(vec3(x, 0.03, z));
        girdle_bot.push(vec3(x, 0.0, z));
    }
    vertices.append(&mut girdle_top);
    vertices.append(&mut girdle_bot);
    assert_eq!(vertices.len(), 32, "expected 32 vertices");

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
    assert_eq!(facets.len(), 32, "expected 32 facets");

    // Culet, vertex 32
    vertices.push(vec3(0.0, -0.5 * 40.75f32.to_radians().tan(), 0.0));
    assert_eq!(vertices.len(), 33, "expected 33 vertices");

    for i in 0..16 {
        // A ----- B    Pavillion facets
        //  \     /     Triangle: A, culet, B
        //   \   /
        //    \ /       A = i + 16
        //  culet       B = j + 16

        let j = (i + 1) % 16;
        facets.push(Triangle {
            vertices: [i + 16, 32, j + 16],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
    }
    assert_eq!(facets.len(), 48, "expected 48 facets");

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
        vertices,
        triangles: facets,
        material: diamond,
        ..Default::default()
    }
}
