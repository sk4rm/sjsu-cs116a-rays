use std::error::Error;

use glam::{Mat4, Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    dielectric::Dielectric,
    film::Film,
    light::Light,
    material::Material,
    render::Scene,
    shapes::{Plane, PolyMesh, Sphere, Triangle, brilliant_diamond},
};

fn floor(material: Material) -> Plane {
    Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material,
    }
}

fn simple_diffuse(color: Color) -> Material {
    Material {
        lit: true,
        diffuse: color,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 0.0,
        dielectric: None,
        texture_image: None,
    }
}

fn simple_mirror() -> Material {
    Material {
        lit: true,
        diffuse: Color::WHITE,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 1.0,
        dielectric: None,
        texture_image: None,
    }
}

fn simple_glass() -> Material {
    Material {
        lit: true,
        diffuse: Color::WHITE,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 1.0,
        dielectric: Some(Dielectric {
            ior: 1.5,
            absorption: Color::WHITE,
            dispersion: 0.0,
        }),
        texture_image: None,
    }
}

fn tinted_glass(color: Color) -> Material {
    let absorption = Color {
        r: 1.0 - color.r,
        g: 1.0 - color.g,
        b: 1.0 - color.b,
    };

    Material {
        lit: true,
        diffuse: Color::WHITE,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 1.0,
        dielectric: Some(Dielectric {
            ior: 1.5,
            absorption,
            dispersion: 0.0,
        }),
        texture_image: None,
    }
}

fn triangular_prism(side: f32, height: f32) -> PolyMesh {
    let circumradius = side / 3f32.sqrt();

    // Counterclockwise seen from above.
    let corners = [
        vec3(-circumradius, 0.0, 0.0), // Apex
        vec3(0.5 * circumradius, 0.0, 0.5 * side),
        vec3(0.5 * circumradius, 0.0, -0.5 * side),
    ];

    // Vertices 0-2 are the bottom and 3-5 the top.
    let mut vertices = corners.to_vec();
    vertices.extend(corners.map(|corner| corner + height * Vec3::Y));

    let mut triangles = vec![flat_triangle([0, 2, 1]), flat_triangle([3, 4, 5])];
    for i in 0..3 {
        let j = (i + 1) % 3;
        triangles.push(flat_triangle([i, j, j + 3]));
        triangles.push(flat_triangle([i, j + 3, i + 3]));
    }

    PolyMesh {
        vertices,
        triangles,
        ..PolyMesh::default()
    }
}

fn flat_triangle(vertices: [usize; 3]) -> Triangle {
    Triangle {
        vertices,
        uvs: None,
        normals: None,
    }
}

pub fn earth() -> Result<(Scene, Film), Box<dyn Error>> {
    let camera = Camera::new(
        vec3(-0.8, 2.3, 5.6),
        vec3(3.0, 1.0, 5.7),
        vec3(0.0, 1.0, -0.35),
        4.0 / 3.0,
        45.0,
        0.001,
        f32::INFINITY,
    );

    let mut scene = Scene::new(camera);
    scene.background = Color::BLACK;
    scene.ambient = 0.04;

    // Sun
    scene.add_light(Light {
        position: vec3(-7.0, 7.0, -4.0),
        color: Color::from(0xfff4e0),
        intensity: 1.1,
    });

    let mut earth = Sphere {
        center: vec3(3.0, 1.0, 5.0),
        radius: 1.0,
        material: simple_diffuse(Color::WHITE),
    };
    earth.material.texture_image = Some(image::open("assets/earth-map.jpg")?);
    scene.add_shape(earth);

    let moon = Sphere {
        center: vec3(8.0, 2.4, 8.6),
        radius: 0.27,
        material: simple_diffuse(Color::from(0xb8b4ac)),
    };
    scene.add_shape(moon);

    let mut chicken = PolyMesh::load_obj("assets/chicken_tris.obj")?;
    chicken.material = simple_diffuse(Color::OIL_1);
    chicken.transform(Mat4::from_translation(-chicken.position()));
    chicken.transform(Mat4::from_scale(Vec3::splat(0.0025)));
    chicken.transform(Mat4::from_rotation_y(-90f32.to_radians()));
    chicken.transform(Mat4::from_translation(vec3(2.2, 0.5, 6.9)));
    scene.add_shape(chicken);

    // Stars are small bright spheres scattered far behind the Earth, lit by the sun.
    // They sit much farther away than the sun so they never cast shadows on the Earth.
    let mut seed: u32 = 0x2545f491;
    let mut random = || {
        // Xorshift, returns a number in [0, 1).
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed >> 8) as f32 / (1 << 24) as f32
    };
    for _ in 0..700 {
        let brightness = 0.45 + 0.55 * random();
        let warmth = random(); // 0 is bluish, 1 is yellowish.
        let star = Sphere {
            center: vec3(
                60.0 + 40.0 * random(),
                -45.0 + 90.0 * random(),
                -55.0 + 120.0 * random(),
            ),
            radius: 0.05 + 0.17 * random() * random(),
            material: simple_diffuse(
                brightness
                    * Color {
                        r: 0.8 + 0.2 * warmth,
                        g: 0.9,
                        b: 1.0 - 0.25 * warmth,
                    },
            ),
        };
        scene.add_shape(star);
    }

    let film = Film::new(1024, 768);

    Ok((scene, film))
}

pub fn mirror_sphere() -> (Scene, Film) {
    let film = Film::new(800, 600);
    let camera = Camera::new(
        vec3(0.0, 1.6, 6.0),
        vec3(0.0, 0.8, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    scene.add_light(Light {
        position: vec3(-4.0, 6.0, 5.0),
        color: Color::WHITE,
        intensity: 0.8,
    });

    let floor = Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material: simple_diffuse(Color::OIL_3),
    };
    scene.add_shape(floor);

    scene.add_shape(Sphere {
        center: vec3(0.0, 1.0, 0.0),
        radius: 1.0,
        material: simple_mirror(),
    });
    scene.add_shape(Sphere {
        center: vec3(-1.8, 0.6, 0.8),
        radius: 0.6,
        material: simple_diffuse(Color::OIL_2),
    });
    scene.add_shape(Sphere {
        center: vec3(1.8, 0.6, 0.8),
        radius: 0.6,
        material: simple_diffuse(Color::OIL_5),
    });

    (scene, film)
}

pub fn glass_sphere() -> (Scene, Film) {
    let film = Film::new(800, 600);
    let camera = Camera::new(
        vec3(0.0, 1.6, 6.0),
        vec3(0.0, 0.9, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    scene.add_light(Light {
        position: vec3(-4.0, 6.0, 5.0),
        color: Color::WHITE,
        intensity: 0.8,
    });

    scene.add_shape(floor(simple_diffuse(Color::OIL_3)));
    scene.add_shape(Sphere {
        center: vec3(0.0, 1.0, 1.0),
        radius: 1.0,
        material: simple_glass(),
    });
    scene.add_shape(Sphere {
        center: vec3(-1.6, 0.7, -2.5),
        radius: 0.7,
        material: simple_diffuse(Color::OIL_2),
    });
    scene.add_shape(Sphere {
        center: vec3(1.6, 0.7, -2.5),
        radius: 0.7,
        material: simple_diffuse(Color::OIL_5),
    });

    (scene, film)
}

pub fn tinted_sphere() -> (Scene, Film) {
    let film = Film::new(800, 600);
    let camera = Camera::new(
        vec3(0.0, 1.6, 6.0),
        vec3(0.0, 0.9, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);

    scene.add_light(Light {
        position: vec3(-4.0, 6.0, 5.0),
        color: Color::WHITE,
        intensity: 0.8,
    });

    let glass = tinted_glass(Color::from_rgb_hex(0xff00ff));

    scene.add_shape(floor(simple_diffuse(Color::OIL_3)));
    scene.add_shape(Sphere {
        center: vec3(0.0, 1.0, 1.0),
        radius: 1.0,
        material: glass,
    });
    scene.add_shape(Sphere {
        center: vec3(-1.6, 0.7, -2.5),
        radius: 0.7,
        material: simple_diffuse(Color::OIL_2),
    });
    scene.add_shape(Sphere {
        center: vec3(1.6, 0.7, -2.5),
        radius: 0.7,
        material: simple_diffuse(Color::OIL_5),
    });

    (scene, film)
}

pub fn gems_opaque() -> (Scene, Film) {
    let film = Film::new(960, 540);
    let camera = Camera::new(
        vec3(0.0, 2.3, 3.4),
        vec3(0.0, 0.3, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        35.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);
    scene.background = Color::from(0x08080c);

    scene.add_light(Light {
        position: vec3(-3.0, 5.0, 3.0),
        color: Color::WHITE,
        intensity: 0.6,
    });
    scene.add_light(Light {
        position: vec3(4.0, 4.0, 1.0),
        color: Color::WHITE,
        intensity: 0.3,
    });

    scene.add_shape(Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material: Material {
            lit: true,
            diffuse: Color::OIL_5,
            specular: Color::BLACK,
            phong_exponent: 0.0,
            reflectivity: 0.0,
            dielectric: None,
            texture_image: None,
        },
    });

    let pavilion_depth = 0.5 * 40.75f32.to_radians().tan();

    for (color, (x, z)) in [
        (Color::OIL_5, (-1.25, -0.3)),
        (Color::OIL_1, (0.0, 0.3)),
        (Color::OIL_4, (1.25, -0.3)),
    ] {
        let mut gem = brilliant_diamond();
        gem.material = Material {
            lit: true,
            diffuse: color,
            specular: Color::BLACK,
            phong_exponent: 0.0,
            reflectivity: 0.0,
            dielectric: None,
            texture_image: None,
        };
        gem.transform(Mat4::from_translation(vec3(x, pavilion_depth, z)));
        scene.add_shape(gem);
    }

    (scene, film)
}

/// Which features the gem scene renders with, so each can be switched off
/// for a before-and-after pair with the same camera.
#[derive(Clone, Copy, Debug)]
pub struct GemFeatures {
    /// Trace several wavelengths, each with its own index of refraction.
    pub dispersion: bool,
    /// Photon-mapped caustics on the floor.
    pub caustics: bool,
    /// 2x2 supersampling per pixel.
    pub ssaa: bool,
    /// Beer-Lambert absorption, which gives the sapphire and emerald their colour.
    pub absorption: bool,
}

impl GemFeatures {
    pub const ALL: Self = Self {
        dispersion: true,
        caustics: true,
        ssaa: true,
        absorption: true,
    };
}

/// The sapphire in the gem scenes: blue from absorbing red and green.
fn sapphire() -> Dielectric {
    Dielectric {
        ior: 1.77,
        absorption: Color {
            r: 1.386, // -ln(0.25)
            g: 0.799, // -ln(0.45)
            b: 0.051, // -ln(0.95)
        },
        dispersion: 0.018,
    }
}

/// A clear diamond.
fn diamond() -> Dielectric {
    Dielectric {
        ior: 2.417,
        absorption: Color::BLACK, // Clear
        dispersion: 0.044,
    }
}

/// The emerald in the gem scenes: green from absorbing red and blue.
fn emerald() -> Dielectric {
    Dielectric {
        ior: 1.58,
        absorption: Color {
            r: 1.204, // -ln(0.3)
            g: 0.105, // -ln(0.9)
            b: 0.693, // -ln(0.5)
        },
        dispersion: 0.014,
    }
}

/// A round brilliant made of the given stone, girdle at the origin.
fn gem(dielectric: Dielectric) -> PolyMesh {
    let mut gem = brilliant_diamond();
    gem.material = Material {
        lit: true,
        diffuse: Color::WHITE,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 1.0,
        dielectric: Some(dielectric),
        texture_image: None,
    };
    gem
}

/// An unlit quad that glows, for the stones to reflect and refract.
fn glow_panel(center: Vec3, half_width: Vec3, half_height: Vec3, brightness: f32) -> PolyMesh {
    PolyMesh {
        vertices: vec![
            center - half_width - half_height,
            center + half_width - half_height,
            center + half_width + half_height,
            center - half_width + half_height,
        ],
        triangles: vec![
            Triangle {
                vertices: [0, 1, 2],
                uvs: None,
                normals: None,
            },
            Triangle {
                vertices: [0, 2, 3],
                uvs: None,
                normals: None,
            },
        ],
        material: Material {
            lit: false,
            diffuse: brightness * Color::WHITE,
            specular: Color::BLACK,
            phong_exponent: 0.0,
            reflectivity: 0.0,
            dielectric: None,
            texture_image: None,
        },
        ..PolyMesh::default()
    }
}

pub fn gems() -> (Scene, Film) {
    gems_with(GemFeatures::ALL)
}

pub fn gems_with(features: GemFeatures) -> (Scene, Film) {
    let film = Film::new(1920, 1080);
    let camera = Camera::new(
        vec3(0.0, 2.3, 3.4),
        vec3(0.0, 0.3, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        35.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);
    scene.trace_depth = 12;
    scene.background = Color::from(0x08080c);
    scene.caustics_photon_count = if features.caustics { 1_000_000 } else { 0 };
    if !features.dispersion {
        scene.wavelengths = 1;
    }
    if !features.ssaa {
        scene.ssaa_subdivisions = 1;
    }

    scene.add_light(Light {
        position: vec3(-3.0, 5.0, 3.0),
        color: Color::WHITE,
        intensity: 0.6,
    });
    scene.add_light(Light {
        position: vec3(4.0, 4.0, 1.0),
        color: Color::WHITE,
        intensity: 0.3,
    });

    // Unlit panels.
    for (center, half_width, half_height, brightness) in [
        (vec3(0.0, 7.0, -4.0), 10.0 * Vec3::X, 12.0 * Vec3::Z, 1.0),
        (vec3(-5.0, 4.0, 2.0), 1.0 * Vec3::Z, 1.0 * Vec3::Y, 12.0),
        (vec3(4.0, 5.0, -3.0), 1.0 * Vec3::X, 1.0 * Vec3::Y, 12.0),
        (vec3(2.5, 5.0, 4.0), 0.8 * Vec3::X, 0.8 * Vec3::Y, 12.0),
        (vec3(-2.0, 6.0, -4.0), 0.8 * Vec3::X, 0.8 * Vec3::Y, 12.0),
    ] {
        scene.add_shape(glow_panel(center, half_width, half_height, brightness));
    }

    scene.add_shape(Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material: Material {
            lit: true,
            diffuse: Color::OIL_5,
            specular: Color::BLACK,
            phong_exponent: 0.0,
            reflectivity: 0.0,
            dielectric: None,
            texture_image: None,
        },
    });

    let pavilion_depth = 0.5 * 40.75f32.to_radians().tan();

    let (sapphire, diamond, emerald) = (sapphire(), diamond(), emerald());

    // Clear stones, to show that absorption is where the colour comes from.
    let (sapphire, emerald) = if features.absorption {
        (sapphire, emerald)
    } else {
        let clear = |stone: Dielectric| Dielectric {
            absorption: Color::BLACK,
            ..stone
        };
        (clear(sapphire), clear(emerald))
    };

    for (dielectric, (x, z)) in [
        (sapphire, (-1.25, -0.3)),
        (diamond, (0.0, 0.3)),
        (emerald, (1.25, -0.3)),
    ] {
        let mut gem = gem(dielectric);
        gem.transform(Mat4::from_translation(vec3(x, pavilion_depth, z)));
        scene.add_shape(gem);
    }

    (scene, film)
}

/// A pink diamond: absorbs green most, so a muted red and blue pass.
fn pink_diamond() -> Dielectric {
    Dielectric {
        absorption: Color {
            r: 0.511, // -ln(0.6)
            g: 1.204, // -ln(0.3)
            b: 0.693, // -ln(0.5)
        },
        ..diamond()
    }
}

/// The same stone with its absorption scaled, so `factor < 1` is a paler stone.
fn paler(stone: Dielectric, factor: f32) -> Dielectric {
    Dielectric {
        absorption: factor * stone.absorption,
        ..stone
    }
}

/// Rotates a gem, then drops it so its lowest vertex rests on the floor at (x, z).
fn place_on_floor(mut gem: PolyMesh, rotation: Mat4, x: f32, z: f32) -> PolyMesh {
    gem.transform(rotation);
    let lowest = gem
        .vertices
        .iter()
        .map(|vertex| vertex.y)
        .fold(f32::INFINITY, f32::min);
    gem.transform(Mat4::from_translation(vec3(x, -lowest, z)));
    gem
}

/// Recreates the Project A sample image in the handout: a sapphire, a pink
/// diamond and an emerald, tipped over at different angles on a pale studio
/// floor that fades to black, under a soft overhead light.
pub fn handout_gems() -> (Scene, Film) {
    let film = Film::new(1800, 1000);
    let camera = Camera::new(
        vec3(0.0, 1.35, 4.3),
        vec3(0.0, 0.25, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        32.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);
    scene.trace_depth = 12;
    scene.background = Color::BLACK;
    scene.ambient = 0.1;
    scene.caustics_photon_count = 40_000;

    // A wide softbox high above the stones: a 7x7 grid of dim lights gives
    // soft-edged shadows. With falloff, the floor darkens away from it, into
    // the black of the background.
    let softbox_center = vec3(0.0, 6.0, 0.0);
    let softbox_half_size = 3.0;
    let grid = 7;
    scene.light_falloff = Some(softbox_center.length());
    for i in 0..grid {
        for j in 0..grid {
            let s = (i as f32 + 0.5) / grid as f32 * 2.0 - 1.0;
            let t = (j as f32 + 0.5) / grid as f32 * 2.0 - 1.0;
            scene.add_light(Light {
                position: softbox_center + softbox_half_size * vec3(s, 0.0, t),
                color: Color::WHITE,
                intensity: 1.0 / (grid * grid) as f32,
            });
        }
    }

    // Unlit panels for the facets to reflect: the softbox itself, plus two
    // strip lights to the sides. All are out of the camera's view.
    for (center, half_width, half_height, brightness) in [
        (softbox_center + 0.01 * Vec3::Y, 3.0 * Vec3::X, 3.0 * Vec3::Z, 2.5),
        (vec3(-4.5, 2.5, 1.0), 0.6 * Vec3::Z, 1.5 * Vec3::Y, 8.0),
        (vec3(4.5, 2.5, 0.0), 0.6 * Vec3::Z, 1.5 * Vec3::Y, 8.0),
        (vec3(0.0, 3.0, 7.0), 2.0 * Vec3::X, 1.0 * Vec3::Y, 4.0),
    ] {
        scene.add_shape(glow_panel(center, half_width, half_height, brightness));
    }

    scene.add_shape(floor(Material {
        lit: true,
        diffuse: Color::from(0xd6d6dc),
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 0.0,
        dielectric: None,
        texture_image: None,
    }));

    let deg = f32::to_radians;
    for (dielectric, rotation, (x, z)) in [
        // On its side, table turned up and to the right, culet to the lower left.
        (
            paler(sapphire(), 0.6),
            Mat4::from_rotation_x(deg(40.0)) * Mat4::from_rotation_z(deg(-55.0)),
            (-1.45, 0.1),
        ),
        // Tipped toward the camera, table facing it.
        (
            pink_diamond(),
            Mat4::from_rotation_z(deg(6.0)) * Mat4::from_rotation_x(deg(45.0)),
            (0.0, -0.2),
        ),
        // Tipped away and rolled, showing the pavilion, culet to the front.
        (
            paler(emerald(), 0.6),
            Mat4::from_rotation_z(deg(-20.0)) * Mat4::from_rotation_x(deg(-45.0)),
            (1.5, 0.1),
        ),
    ] {
        scene.add_shape(place_on_floor(gem(dielectric), rotation, x, z));
    }

    (scene, film)
}

/// A thin white slit, spread into its spectrum by the prism it is seen through.
pub fn prism() -> (Scene, Film) {
    // Seen from above. The camera looks at the prism, which bends its view towards the slit.
    //
    //             / slit (out of frame)
    //     apex   /
    //       <| prism
    //            \
    //             \ camera

    // Dense flint glass.
    let flint = Dielectric {
        ior: 1.728,
        absorption: Color::BLACK, // Clear
        dispersion: 0.046,
    };

    // A ray passing symmetrically through a prism is bent the least. With a 60 degree apex,
    // its angle outside is asin(n * sin(30)), so each face bends it by that minus 30 degrees.
    let half_deviation = (0.5 * flint.ior).asin() - 30f32.to_radians();
    let (sin, cos) = half_deviation.sin_cos();

    let eye_level = 0.5 * Vec3::Y;
    let eye = 4.0 * vec3(sin, 0.0, cos) + eye_level;
    let slit = 16.0 * vec3(sin, 0.0, -cos) + eye_level;

    let film = Film::new(960, 540);
    let camera = Camera::new(
        eye,
        0.2 * Vec3::X + eye_level,
        Vec3::Y,
        film.aspect_ratio(),
        20.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);
    scene.trace_depth = 8;
    scene.background = Color::from(0x08080c);
    // Enough bands for the slit to read as a spectrum rather than a few coloured lines.
    scene.wavelengths = 16;

    scene.add_light(Light {
        position: vec3(2.0, 5.0, 4.0),
        color: Color::WHITE,
        intensity: 0.4,
    });

    scene.add_shape(floor(simple_diffuse(Color::from(0x60606c))));

    // Unlit, so that it glows. Much brighter than white because its light gets spread out.
    let half_width = 0.07 * Vec3::X;
    let half_height = 1.3 * Vec3::Y;
    scene.add_shape(PolyMesh {
        vertices: vec![
            slit - half_width - half_height,
            slit + half_width - half_height,
            slit + half_width + half_height,
            slit - half_width + half_height,
        ],
        triangles: [[0, 1, 2], [0, 2, 3]].map(flat_triangle).into(),
        material: Material {
            lit: false,
            diffuse: 8.0 * Color::WHITE,
            ..simple_diffuse(Color::WHITE)
        },
        ..PolyMesh::default()
    });

    let mut prism = triangular_prism(1.3, 1.0);
    prism.material = Material {
        reflectivity: 1.0,
        dielectric: Some(flint),
        ..simple_diffuse(Color::WHITE)
    };
    // Shifted so that the light meets the middle of the slanted faces, and raised so that
    // the bottom doesn't coincide with the floor.
    prism.transform(Mat4::from_translation(vec3(0.38, 0.01, 0.0)));
    scene.add_shape(prism);

    (scene, film)
}

/// A clear glass ball focusing a light onto the floor.
pub fn caustics() -> (Scene, Film) {
    let film = Film::new(800, 600);
    let camera = Camera::new(
        vec3(0.0, 3.0, 6.0),
        vec3(0.0, 0.6, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        40.0,
        0.001,
        f32::INFINITY,
    );
    let mut scene = Scene::new(camera);
    scene.caustics_photon_count = 1_000_000;

    scene.add_light(Light {
        position: vec3(-3.0, 6.0, -2.0),
        color: Color::WHITE,
        intensity: 0.8,
    });

    scene.add_shape(floor(simple_diffuse(Color::OIL_3)));
    scene.add_shape(Sphere {
        center: vec3(0.0, 1.0, 0.0),
        radius: 1.0,
        material: Material {
            reflectivity: 1.0,
            dielectric: Some(Dielectric {
                ior: 1.5,
                absorption: Color::BLACK,
                dispersion: 0.1,
            }),
            ..simple_diffuse(Color::WHITE)
        },
    });

    (scene, film)
}
