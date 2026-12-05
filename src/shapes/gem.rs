use std::f32::consts::PI;

use glam::vec3;

use crate::{
    color::Color,
    dielectric::Dielectric,
    material::Material,
    shapes::{PolyMesh, Triangle},
};

pub fn brilliant_diamond() -> PolyMesh {
    let mut vertices = Vec::new();
    let mut facets = Vec::new();

    let girdle_radius = 0.5;
    let girdle_top_y = 0.03;
    let girdle_bot_y = 0.0;
    let pavillion_radius = 0.125;
    let pavillion_ring_y = -0.331;
    let pavilion_y = -0.5 * 40.75f32.to_radians().tan();
    let table_radius = 0.265;
    let crown_slope = 34.5f32.to_radians().tan();

    // Girdle ring, vertices 0-31
    let mut girdle_top = Vec::new(); // Vertices 0-15
    let mut girdle_bot = Vec::new(); // Vertices 16-31
    for i in 0..16 {
        let theta = i as f32 * 2.0 * PI / 16.0;
        let (x, z) = (girdle_radius * theta.cos(), -girdle_radius * theta.sin());
        girdle_top.push(vec3(x, girdle_top_y, z));
        girdle_bot.push(vec3(x, girdle_bot_y, z));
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
    let culet = 32;
    vertices.push(vec3(0.0, pavilion_y, 0.0));
    assert_eq!(vertices.len(), 33, "expected 33 vertices");

    // Pavillion ring, vertices 33-40
    for i in 0..16 {
        if i % 2 == 0 {
            continue;
        }
        let theta = i as f32 * 2.0 * PI / 16.0;
        let (x, z) = (
            pavillion_radius * theta.cos(),
            -pavillion_radius * theta.sin(),
        );
        vertices.push(vec3(x, pavillion_ring_y, z));
    }
    assert_eq!(vertices.len(), 41, "expected 41 vertices");

    for k in 0..8 {
        //        G             Pavilion kite facet
        //      /   \           Triangles: G, L, R
        //     /     \                     L, culet, R
        //    L ----- R
        //     \     /          G = girdle bottom vertex 2k
        //      \   /           L = pavilion mid vertex k - 1
        //      culet           R = pavilion mid vertex k

        let g = 16 + 2 * k;
        let l = 33 + (k + 7) % 8;
        let r = 33 + k;

        facets.push(Triangle {
            vertices: [g, l, r],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
        facets.push(Triangle {
            vertices: [l, culet, r],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });

        //   G0 ----- G1 ----- G2      Lower girdle facets
        //     \      |      /         Triangles: G0, R, G1
        //       \    |    /                      G1, R, G2
        //         \  |  /
        //            R                G0 = girdle bottom vertex 2k
        //                             G1 = girdle bottom vertex 2k + 1
        //                             G2 = girdle bottom vertex 2k + 2

        let g0 = 16 + 2 * k;
        let g1 = 16 + 2 * k + 1;
        let g2 = 16 + (2 * k + 2) % 16;

        facets.push(Triangle {
            vertices: [g0, r, g1],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
        facets.push(Triangle {
            vertices: [g1, r, g2],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
    }
    assert_eq!(facets.len(), 64, "expected 64 facets");

    // Table ring, vertices 41-48
    let table_y = girdle_top_y + (girdle_radius - table_radius) * crown_slope;
    for i in 0..8 {
        let theta = i as f32 * 2.0 * PI / 8.0;
        let (x, z) = (table_radius * theta.cos(), -table_radius * theta.sin());
        vertices.push(vec3(x, table_y, z));
    }
    assert_eq!(vertices.len(), 49, "expected 49 vertices");

    // Crown mid ring, vertices 49-56
    let half_step_cos = (PI / 8.0).cos();
    let table_edge_radius = table_radius * half_step_cos;
    let crown_mid_radius = table_edge_radius + (girdle_radius - table_edge_radius) * 0.5;
    let crown_mid_y =
        girdle_top_y + (girdle_radius - crown_mid_radius * half_step_cos) * crown_slope;
    for i in 0..16 {
        if i % 2 == 0 {
            continue;
        }
        let theta = i as f32 * 2.0 * PI / 16.0;
        let (x, z) = (
            crown_mid_radius * theta.cos(),
            -crown_mid_radius * theta.sin(),
        );
        vertices.push(vec3(x, crown_mid_y, z));
    }
    assert_eq!(vertices.len(), 57, "expected 57 vertices");

    for k in 0..8 {
        //   T0 ----- T1         Star facet
        //     \     /           Triangle: T0, M, T1
        //      \   /
        //       \ /             T0 = table vertex k
        //        M              T1 = table vertex k + 1
        //                       M  = crown mid vertex k

        let t0 = 41 + k;
        let t1 = 41 + (k + 1) % 8;
        let m = 49 + k;

        facets.push(Triangle {
            vertices: [t0, m, t1],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });

        //        T             Crown kite facet
        //      /   \           Triangles: T, L, R
        //     /     \                     L, G, R
        //    L ----- R
        //     \     /          T = table vertex k
        //      \   /           L = crown mid vertex k - 1
        //        G             R = crown mid vertex k
        //                      G = girdle top vertex 2k

        let t = 41 + k;
        let l = 49 + (k + 7) % 8;
        let r = 49 + k;
        let g = 2 * k;

        facets.push(Triangle {
            vertices: [t, l, r],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
        facets.push(Triangle {
            vertices: [l, g, r],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });

        //            R                Upper girdle facets
        //         /  |  \             Triangles: G0, G1, R
        //       /    |    \                      G1, G2, R
        //     /      |      \
        //   G0 ----- G1 ----- G2      G0 = girdle top vertex 2k
        //                             G1 = girdle top vertex 2k + 1
        //                             G2 = girdle top vertex 2k + 2
        //                             R  = crown mid vertex k

        let g0 = 2 * k;
        let g1 = 2 * k + 1;
        let g2 = (2 * k + 2) % 16;

        facets.push(Triangle {
            vertices: [g0, g1, r],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
        facets.push(Triangle {
            vertices: [g1, g2, r],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
    }
    assert_eq!(facets.len(), 104, "expected 104 facets");

    for k in 1..7 {
        //       T(k+1)         Table, as a fan from table vertex 0
        //       /   |          Triangle: T0, T(k), T(k+1)
        //      /    |
        //    T0 --- T(k)       Counterclockwise seen from above, so it faces up

        facets.push(Triangle {
            vertices: [41, 41 + k, 41 + k + 1],
            uvs: None,     // Textureless
            normals: None, // Flat-shaded
        });
    }
    assert_eq!(facets.len(), 110, "expected 110 facets");

    let diamond = Material {
        lit: true,
        diffuse: Color::WHITE,
        specular: Color::WHITE,
        phong_exponent: 100.0,
        reflectivity: 0.5,
        dielectric: Some(Dielectric {
            ior: 2.417,
            absorption: Color::BLACK,
            dispersion: 0.044,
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
