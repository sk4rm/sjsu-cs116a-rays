//! One function per render. Each returns the scene and a film of the size it should be
//! rendered at. `main` picks one by name: `cargo run --release -- mirror`.

use std::error::Error;

use glam::{Mat4, Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::{Material, dielectric, emissive, mirror, simple_diffuse},
    optics::absorption_for,
    render::Scene,
    shapes::{BrilliantCut, Plane, PolyMesh, Sphere, Triangle},
};

/// Stage four: the Earth with a starfield, the moon and a chicken.
pub fn earth() -> Result<(Scene, Film), Box<dyn Error>> {
    // Looking at the Earth from the -X side, which is where the Americas are.
    let camera = Camera::new(
        vec3(-0.8, 2.3, 5.6),
        vec3(3.0, 1.0, 5.7),
        vec3(0.0, 1.0, -0.35), // Rolled a little so the Earth's axis looks tilted.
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

    Ok((scene, Film::new(1024, 768)))
}

/// Step 1 checkpoint: a mirror sphere on the floor between two matte ones.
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

    scene.add_shape(floor(simple_diffuse(Color::OIL_3)));
    scene.add_shape(Sphere {
        center: vec3(0.0, 1.0, 0.0),
        radius: 1.0,
        material: mirror(),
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

/// Step 3 checkpoint: a glass sphere in front of two matte ones. Seen through the glass
/// the scene is upside down and mirrored: the floor is on top and the spheres swap sides.
pub fn glass_sphere() -> (Scene, Film) {
    let clear = Color::BLACK; // An absorption of zero.
    glass_sphere_with(dielectric(1.5, 0.0, clear))
}

/// Step 4 checkpoint: the same sphere made of blue glass, darker where it is thicker.
pub fn tinted_sphere() -> (Scene, Film) {
    let blue = Color {
        r: 0.15,
        g: 0.3,
        b: 0.9,
    };
    let diameter = 2.0;
    glass_sphere_with(dielectric(1.5, 0.0, absorption_for(blue, diameter)))
}

fn glass_sphere_with(glass: Material) -> (Scene, Film) {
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

/// Step 5 checkpoint, and the "before" image: three brilliant cuts with matte materials.
pub fn opaque_stones() -> (Scene, Film) {
    let (mut scene, film) = stone_table();

    scene.add_shape(brilliant(simple_diffuse(Color::OIL_5), LEFT_STONE));
    scene.add_shape(brilliant(simple_diffuse(Color::OIL_1), MIDDLE_STONE));
    scene.add_shape(brilliant(simple_diffuse(Color::OIL_4), RIGHT_STONE));

    (scene, film)
}

/// Step 6 checkpoint, and the "after" image: a sapphire, a diamond and an emerald.
pub fn refractive_stones() -> (Scene, Film) {
    let (mut scene, film) = stone_table();

    scene.add_shape(brilliant(sapphire(), LEFT_STONE));
    scene.add_shape(brilliant(diamond(), MIDDLE_STONE));
    scene.add_shape(brilliant(emerald(), RIGHT_STONE));

    (scene, film)
}

/// Step 7 checkpoint: the same three stones with dispersion switched on.
pub fn dispersive_stones() -> (Scene, Film) {
    let (mut scene, film) = refractive_stones();
    scene.dispersion = true;
    (scene, film)
}

/// The hero image: the dispersive stones at 1920 x 1080 with 36 samples per pixel.
pub fn hero() -> (Scene, Film) {
    let (mut scene, small_film) = dispersive_stones();
    scene.sample_grid = 6;

    let film = Film::new(1920, 1080);
    assert_eq!(film.aspect_ratio(), small_film.aspect_ratio());
    (scene, film)
}

/// The second before-and-after pair: the diamond up close, without dispersion...
pub fn diamond_plain() -> (Scene, Film) {
    let (mut scene, film) = refractive_stones();
    scene.camera = diamond_closeup_camera(&film);
    (scene, film)
}

/// ...and with it, from the same camera.
pub fn diamond_fire() -> (Scene, Film) {
    let (mut scene, film) = diamond_plain();
    scene.dispersion = true;
    (scene, film)
}

fn diamond_closeup_camera(film: &Film) -> Camera {
    let (x, z) = MIDDLE_STONE;
    Camera::new(
        vec3(x, 1.7, z + 1.5),
        vec3(x, 0.4, z),
        Vec3::Y,
        film.aspect_ratio(),
        30.0,
        0.001,
        f32::INFINITY,
    )
}

// Index of refraction and dispersion are the values gemology quotes for each stone.
// The colour is what white light turns into after crossing the stone's full width once.

fn diamond() -> Material {
    let clear = Color::BLACK; // An absorption of zero.
    dielectric(2.417, 0.044, clear)
}

fn sapphire() -> Material {
    let blue = Color {
        r: 0.25,
        g: 0.45,
        b: 0.95,
    };
    dielectric(1.77, 0.018, absorption_for(blue, STONE_WIDTH))
}

fn emerald() -> Material {
    let green = Color {
        r: 0.3,
        g: 0.9,
        b: 0.5,
    };
    dielectric(1.58, 0.014, absorption_for(green, STONE_WIDTH))
}

const STONE_WIDTH: f32 = 1.0;

// Where each stone stands on the floor, as (x, z).
const LEFT_STONE: (f32, f32) = (-1.25, -0.3);
const MIDDLE_STONE: (f32, f32) = (0.0, 0.3);
const RIGHT_STONE: (f32, f32) = (1.25, -0.3);

/// The floor, camera and lights shared by every gemstone render, so that the
/// before-and-after images line up exactly.
fn stone_table() -> (Scene, Film) {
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
    scene.sample_grid = 4;

    // Rays that leave the scene see a dark room that is a little lighter overhead.
    scene.background = Color::from(0x08080c);
    scene.background_top = Some(Color::from(0x70707c));

    // The point lights light the floor and cast the shadows.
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

    // The panels are what the facets mirror. One large soft panel overhead gives broad
    // reflections; the small intense ones give the pinpoint sparkle and the fire.
    scene.add_shape(light_panel(
        vec3(0.0, 7.0, 0.0),
        5.0 * Vec3::X,
        4.0 * Vec3::Z,
        1.0 * Color::WHITE,
    ));
    scene.add_shape(light_panel(
        vec3(-5.0, 4.0, 2.0),
        0.5 * Vec3::Z,
        0.5 * Vec3::Y,
        12.0 * Color::WHITE,
    ));
    scene.add_shape(light_panel(
        vec3(4.0, 5.0, -3.0),
        0.5 * Vec3::X,
        0.5 * Vec3::Y,
        12.0 * Color::WHITE,
    ));
    scene.add_shape(light_panel(
        vec3(2.5, 5.0, 4.0),
        0.4 * Vec3::X,
        0.4 * Vec3::Y,
        12.0 * Color::WHITE,
    ));
    scene.add_shape(light_panel(
        vec3(-2.0, 6.0, -4.0),
        0.4 * Vec3::X,
        0.4 * Vec3::Y,
        12.0 * Color::WHITE,
    ));

    scene.add_shape(floor(simple_diffuse(Color::OIL_5)));

    (scene, film)
}

/// A brilliant cut `STONE_WIDTH` across, table up, standing on its culet at (x, z) on the floor.
fn brilliant(material: Material, (x, z): (f32, f32)) -> PolyMesh {
    let cut = BrilliantCut::default();
    let mut stone = cut.mesh();
    stone.material = material;

    // The generator puts the top of the girdle at y = 0, so the culet is below the floor.
    let culet_depth = cut.girdle_thickness + cut.pavilion_depth();
    stone.transform(Mat4::from_translation(vec3(x, culet_depth, z)));

    stone
}

/// A glowing rectangle. `half_width` and `half_height` run from its centre to the middle
/// of two neighbouring edges.
fn light_panel(center: Vec3, half_width: Vec3, half_height: Vec3, emission: Color) -> PolyMesh {
    let mut panel = PolyMesh {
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
        material: emissive(emission),
        ..PolyMesh::default()
    };
    panel.update_bounding_sphere();
    panel
}

/// An infinite floor at y = 0.
fn floor(material: Material) -> Plane {
    Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material,
    }
}
