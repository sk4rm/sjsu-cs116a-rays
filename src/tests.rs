use super::*;
use crate::{ray::Ray, shapes::Shape};

fn assert_vec(actual: Vec3, expected: Vec3) {
    assert!(
        (actual - expected).length() < 1e-5,
        "{actual:?} != {expected:?}"
    );
}

fn assert_color(actual: Color, expected: Color) {
    assert_vec(
        vec3(actual.r, actual.g, actual.b),
        vec3(expected.r, expected.g, expected.b),
    );
}

fn matte(color: Color) -> Material {
    Material {
        diffuse: color,
        specular: Color::BLACK,
        phong_exponent: 16.0,
    }
}

fn camera(near: f32, far: f32) -> Camera {
    Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 2.0, 90.0, near, far)
}

fn sphere(center: Vec3, color: Color) -> Sphere {
    Sphere {
        center,
        radius: 1.0,
        material: matte(color),
    }
}

fn plane() -> Plane {
    Plane {
        point: Vec3::ZERO,
        normal: Vec3::Y,
        material: matte(Color::OIL_3),
    }
}

#[test]
fn camera_basis_tracks_a_translated_rotated_view() {
    let origin = vec3(2.0, 3.0, 4.0);
    let camera = Camera::new(origin, origin + Vec3::X, Vec3::Y, 1.0, 60.0, 0.1, 10.0);
    assert_vec(camera.origin(), origin);
    assert_vec(camera.forward(), Vec3::X);
    assert_vec(camera.right(), Vec3::Z);
    assert_vec(camera.up(), Vec3::Y);
    let ray = camera.screen_to_ray(0.5, 0.5);
    assert_vec(ray.origin(), origin);
    assert_vec(ray.direction(), Vec3::X);
}

#[test]
fn camera_corner_rays_use_field_of_view_and_aspect_ratio() {
    let camera = camera(0.1, 10.0);
    assert_vec(
        camera.screen_to_ray(0.0, 0.0).direction(),
        vec3(-2.0, -1.0, -1.0),
    );
    assert_vec(
        camera.screen_to_ray(1.0, 1.0).direction(),
        vec3(2.0, 1.0, -1.0),
    );
    let narrow = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 60.0, 0.1, 10.0);
    assert_vec(
        narrow.screen_to_ray(1.0, 1.0).direction(),
        vec3(1.0 / 3.0_f32.sqrt(), 1.0 / 3.0_f32.sqrt(), -1.0),
    );
}

#[test]
#[should_panic(expected = "camera up vector must not be parallel")]
fn camera_rejects_parallel_up_vector() {
    Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Z, 1.0, 60.0, 0.1, 10.0);
}

#[test]
#[should_panic]
fn camera_rejects_equal_clip_bounds() {
    camera(1.0, 1.0);
}

#[test]
#[should_panic]
fn camera_rejects_reversed_clip_bounds() {
    camera(10.0, 1.0);
}

#[test]
fn hex_colors_decode_channels_and_ignore_high_byte() {
    assert_color(
        Color::from_rgb_hex(0xab804020),
        Color {
            r: 128.0 / 255.0,
            g: 64.0 / 255.0,
            b: 32.0 / 255.0,
        },
    );
    assert_color(Color::from(0xffffff), Color::WHITE);
    assert_color(Color::from(0), Color::BLACK);
}

#[test]
fn vector_colors_clamp_each_channel() {
    assert_color(
        Color::from(vec3(-0.5, 0.25, 2.0)),
        Color {
            r: 0.0,
            g: 0.25,
            b: 1.0,
        },
    );
}

#[test]
fn rgba_conversion_clamps_rounds_and_sets_opaque_alpha() {
    assert_eq!(
        image::Rgba::from(Color {
            r: -1.0,
            g: 0.5,
            b: 2.0
        })
        .0,
        [0, 128, 255, 255]
    );
    assert_eq!(
        image::Rgba::from(Color::from_rgb_hex(0x123456)).0,
        [0x12, 0x34, 0x56, 255]
    );
}

#[test]
fn color_arithmetic_preserves_unclamped_lighting_values() {
    let a = Color {
        r: 0.25,
        g: 0.5,
        b: 0.75,
    };
    let b = Color {
        r: 0.5,
        g: 0.25,
        b: 1.0,
    };
    let sum = Color {
        r: 0.75,
        g: 0.75,
        b: 1.75,
    };
    assert_color(a + b, sum);
    let mut accumulated = a;
    accumulated += b;
    assert_color(accumulated, sum);
    assert_color(
        2.0 * a,
        Color {
            r: 0.5,
            g: 1.0,
            b: 1.5,
        },
    );
    assert_color(
        a * b,
        Color {
            r: 0.125,
            g: 0.125,
            b: 0.75,
        },
    );
}

#[test]
fn film_initializes_black_and_keeps_pixel_writes_independent() {
    let mut film = Film::new(3, 2);
    assert_eq!((film.width(), film.height()), (3, 2));
    assert_eq!(film.aspect_ratio(), 1.5);
    for y in 0..2 {
        for x in 0..3 {
            assert_color(film.get_pixel_color(x, y), Color::BLACK);
        }
    }
    film.set_pixel_color(2, 0, Color::OIL_1);
    film.set_pixel_color(0, 1, Color::OIL_2);
    assert_color(film.get_pixel_color(2, 0), Color::OIL_1);
    assert_color(film.get_pixel_color(0, 1), Color::OIL_2);
    assert_color(film.get_pixel_color(1, 1), Color::BLACK);
}

#[test]
fn film_samples_pixel_centers_and_flips_vertical_coordinates() {
    let film = Film::new(4, 2);
    assert_eq!(film.pixel_to_st(0, 0), (0.125, 0.75));
    assert_eq!(film.pixel_to_st(3, 1), (0.875, 0.25));
    assert_eq!(Film::new(1, 1).pixel_to_st(0, 0), (0.5, 0.5));
}

#[test]
fn film_png_round_trip_preserves_dimensions_and_row_order() {
    // A process-specific directory avoids collisions between concurrent test runs.
    let dir = std::env::temp_dir().join(format!("rays-film-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("film.png");
    let mut film = Film::new(2, 2);
    for (x, y, hex) in [
        (0, 0, 0xff0000),
        (1, 0, 0x00ff00),
        (0, 1, 0x0000ff),
        (1, 1, 0xffffff),
    ] {
        film.set_pixel_color(x, y, Color::from(hex));
    }
    film.save_to_image(path.to_str().unwrap()).unwrap();
    let loaded = image::open(&path).unwrap().to_rgba8();
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
    assert_eq!(loaded.dimensions(), (2, 2));
    assert_eq!(loaded.get_pixel(0, 0).0, [255, 0, 0, 255]);
    assert_eq!(loaded.get_pixel(1, 0).0, [0, 255, 0, 255]);
    assert_eq!(loaded.get_pixel(0, 1).0, [0, 0, 255, 255]);
    assert_eq!(loaded.get_pixel(1, 1).0, [255, 255, 255, 255]);
}

#[test]
fn film_reports_unsupported_image_format() {
    assert!(Film::new(1, 1).save_to_image("film.unsupported").is_err());
}

#[test]
fn sphere_hits_nearest_root_with_non_unit_direction() {
    let sphere = sphere(vec3(0.0, 0.0, -5.0), Color::OIL_2);
    let hit = sphere
        .hit(Ray::new(Vec3::ZERO, -2.0 * Vec3::Z), 0.0, 10.0)
        .unwrap();
    assert_eq!(hit.t, 2.0);
    assert_vec(hit.point, vec3(0.0, 0.0, -4.0));
    assert_vec(hit.normal, Vec3::Z);
    assert_color(hit.material.diffuse, Color::OIL_2);
    assert_color(hit.material.specular, Color::BLACK);
    assert_eq!(hit.material.phong_exponent, 16.0);
}

#[test]
fn sphere_uses_far_root_when_near_root_is_clipped() {
    let sphere = sphere(-5.0 * Vec3::Z, Color::WHITE);
    let hit = sphere
        .hit(Ray::new(Vec3::ZERO, -Vec3::Z), 4.5, 10.0)
        .unwrap();
    assert_eq!(hit.t, 6.0);
    assert_vec(hit.normal, -Vec3::Z);
}

#[test]
fn sphere_inside_ray_hits_exit_surface() {
    let sphere = sphere(vec3(2.0, 3.0, 4.0), Color::WHITE);
    let hit = sphere
        .hit(Ray::new(sphere.center, Vec3::X), 0.0, 10.0)
        .unwrap();
    assert_eq!(hit.t, 1.0);
    assert_vec(hit.point, vec3(3.0, 3.0, 4.0));
    assert_vec(hit.normal, Vec3::X);
}

#[test]
fn sphere_tangent_and_interval_endpoints_are_included() {
    let sphere = sphere(Vec3::ZERO, Color::WHITE);
    let hit = sphere
        .hit(Ray::new(vec3(1.0, 0.0, 3.0), -Vec3::Z), 3.0, 3.0)
        .unwrap();
    assert_eq!(hit.t, 3.0);
    assert_vec(hit.point, Vec3::X);
    let ray = Ray::new(3.0 * Vec3::Z, -Vec3::Z);
    assert_eq!(sphere.hit(ray, 2.0, 2.0).unwrap().t, 2.0);
    assert_eq!(sphere.hit(ray, 4.0, 4.0).unwrap().t, 4.0);
}

#[test]
fn sphere_rejects_misses_behind_ray_and_outside_clip_interval() {
    let sphere = sphere(Vec3::ZERO, Color::WHITE);
    assert!(
        sphere
            .hit(Ray::new(vec3(2.0, 0.0, 3.0), -Vec3::Z), 0.0, 10.0)
            .is_none()
    );
    assert!(
        sphere
            .hit(Ray::new(3.0 * Vec3::Z, Vec3::Z), 0.0, 10.0)
            .is_none()
    );
    let ray = Ray::new(3.0 * Vec3::Z, -Vec3::Z);
    for (min, max) in [(0.0, 1.9), (2.1, 3.9), (4.1, 10.0)] {
        assert!(sphere.hit(ray, min, max).is_none());
    }
}

#[test]
fn plane_hits_from_both_sides_and_faces_normal_toward_ray() {
    let plane = plane();
    for sign in [-1.0, 1.0] {
        let ray = Ray::new(vec3(2.0, 4.0 * sign, 3.0), -2.0 * sign * Vec3::Y);
        let hit = plane.hit(ray, 0.0, 10.0).unwrap();
        assert_eq!(hit.t, 2.0);
        assert_vec(hit.point, vec3(2.0, 0.0, 3.0));
        assert_vec(hit.normal, sign * Vec3::Y);
        assert_color(hit.material.diffuse, Color::OIL_3);
    }
}

#[test]
fn plane_rejects_parallel_and_nearly_parallel_rays() {
    for direction in [Vec3::X, vec3(1.0, -0.0005, 0.0), vec3(1.0, 0.0005, 0.0)] {
        assert!(
            plane()
                .hit(Ray::new(Vec3::Y, direction), 0.0, 10000.0)
                .is_none()
        );
    }
}

#[test]
fn plane_obeys_clip_bounds_including_endpoints() {
    let plane = plane();
    let ray = Ray::new(2.0 * Vec3::Y, -Vec3::Y);
    assert_eq!(plane.hit(ray, 2.0, 2.0).unwrap().t, 2.0);
    assert!(plane.hit(ray, 0.0, 1.9).is_none());
    assert!(plane.hit(ray, 2.1, 10.0).is_none());
    assert!(plane.hit(Ray::new(Vec3::Y, Vec3::Y), 0.0, 10.0).is_none());
}

fn render_center(scene: &Scene) -> Color {
    let mut film = Film::new(1, 1);
    scene.render(&mut film);
    film.get_pixel_color(0, 0)
}

#[test]
fn empty_scene_fills_every_pixel_with_background() {
    let scene = Scene::new(camera(0.1, 10.0));
    assert!(scene.shapes.is_empty());
    assert!(scene.lights.is_empty());
    let mut film = Film::new(3, 2);
    scene.render(&mut film);
    for y in 0..2 {
        for x in 0..3 {
            assert_color(film.get_pixel_color(x, y), Color::OIL_6);
        }
    }
}

#[test]
fn render_selects_nearest_shape_independent_of_insertion_order() {
    for near_first in [false, true] {
        let mut scene = Scene::new(camera(0.1, 20.0));
        let near = sphere(-3.0 * Vec3::Z, Color::OIL_1);
        let far = sphere(-7.0 * Vec3::Z, Color::OIL_2);
        if near_first {
            scene.add_shape(near);
            scene.add_shape(far);
        } else {
            scene.add_shape(far);
            scene.add_shape(near);
        }
        assert_color(render_center(&scene), 0.3 * Color::OIL_1);
    }
}

#[test]
fn render_respects_near_and_far_clipping() {
    let mut scene = Scene::new(camera(2.5, 5.0));
    scene.add_shape(sphere(-Vec3::Z, Color::WHITE)); // Both roots before near clip.
    scene.add_shape(sphere(-7.0 * Vec3::Z, Color::WHITE)); // Both roots beyond far clip.
    assert_color(render_center(&scene), Color::OIL_6);
    scene.add_shape(sphere(-4.0 * Vec3::Z, Color::OIL_3));
    assert_color(render_center(&scene), 0.3 * Color::OIL_3);
}

fn lit_scene() -> Scene {
    let mut scene = Scene::new(camera(0.1, 20.0));
    scene.add_shape(sphere(-3.0 * Vec3::Z, Color::WHITE));
    scene.add_light(Light {
        position: Vec3::ZERO,
        color: Color::WHITE,
        intensity: 0.5,
    });
    scene
}

#[test]
fn front_light_adds_diffuse_without_self_shadowing() {
    assert_color(render_center(&lit_scene()), 0.8 * Color::WHITE);
}

#[test]
fn lighting_combines_colored_lights_intensities_and_specular_material() {
    let mut scene = Scene::new(camera(0.1, 20.0));
    let mut surface = sphere(
        -3.0 * Vec3::Z,
        Color {
            r: 0.2,
            g: 0.4,
            b: 0.6,
        },
    );
    surface.material.specular = Color {
        r: 0.1,
        g: 0.2,
        b: 0.3,
    };
    scene.add_shape(surface);
    scene.add_light(Light {
        position: Vec3::ZERO,
        color: Color::from(0xff0000),
        intensity: 2.0,
    });
    scene.add_light(Light {
        position: Vec3::ZERO,
        color: Color::from(0x00ff00),
        intensity: 0.5,
    });
    assert_color(
        render_center(&scene),
        Color {
            r: 0.66,
            g: 0.42,
            b: 0.18,
        },
    );
}

#[test]
fn back_light_does_not_brighten_surface() {
    let mut scene = lit_scene();
    scene.lights[0].position = -6.0 * Vec3::Z;
    assert_color(render_center(&scene), 0.3 * Color::WHITE);
}

#[test]
fn off_axis_specular_highlight_depends_on_phong_exponent() {
    for exponent in [2.0, 8.0] {
        let mut scene = Scene::new(camera(0.1, 20.0));
        let mut surface = sphere(-3.0 * Vec3::Z, Color::BLACK);
        surface.material.specular = Color::WHITE;
        surface.material.phong_exponent = exponent;
        scene.add_shape(surface);
        // The light is 45 degrees from the surface normal. The half vector
        // bisects the angle between the light and the camera at 22.5 degrees.
        scene.add_light(Light {
            position: vec3(4.0, 0.0, 2.0),
            color: Color::WHITE,
            intensity: 0.5,
        });
        let expected = 0.5 * (std::f32::consts::PI / 8.0).cos().powf(exponent);
        assert_color(render_center(&scene), expected * Color::WHITE);
    }
}

#[test]
fn render_places_positive_world_y_in_the_top_image_row() {
    let mut scene = Scene::new(camera(0.1, 20.0));
    scene.add_shape(Sphere {
        center: vec3(0.0, 2.0, -3.0),
        radius: 0.4,
        material: matte(Color::WHITE),
    });
    let mut film = Film::new(3, 3);
    scene.render(&mut film);
    for y in 0..3 {
        for x in 0..3 {
            let expected = if (x, y) == (1, 0) {
                0.3 * Color::WHITE
            } else {
                Color::OIL_6
            };
            assert_color(film.get_pixel_color(x, y), expected);
        }
    }
}

#[test]
fn shadows_block_light_only_between_surface_and_light() {
    for (blocker_x, shadowed) in [(2.0, true), (6.0, false)] {
        let mut scene = lit_scene();
        scene.lights[0].position = vec3(4.0, 0.0, 2.0);
        let unblocked = render_center(&scene);
        scene.add_shape(Sphere {
            center: vec3(blocker_x, 0.0, blocker_x - 2.0),
            radius: 0.4,
            material: matte(Color::WHITE),
        });
        let expected = if shadowed {
            0.3 * Color::WHITE
        } else {
            unblocked
        };
        assert_color(render_center(&scene), expected);
    }
}
