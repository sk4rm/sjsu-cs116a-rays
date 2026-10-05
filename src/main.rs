use glam::{Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
    light::Light,
    material::Material,
    render::Scene,
    shapes::{Plane, Sphere},
};

mod camera;
mod color;
mod film;
mod light;
mod material;
mod ray;
mod render;
mod shapes;

#[cfg(test)]
mod tests;

fn main() {
    let mut film = Film::new(1024, 768);

    let camera = Camera::new(
        vec3(-10.0, 20.0, 30.0),
        vec3(0.0, 0.0, 0.0),
        Vec3::Y,
        film.aspect_ratio(),
        40.0,
        0.001,
        1000.0,
    );
    let mut scene = Scene::new(camera);

    for i in vec![-5, 0, 5] {
        for j in vec![-5, 0, 5] {
            for k in [-5, 0, 5] {
                let sphere = Sphere {
                    center: Vec3::new(i as f32, j as f32, k as f32),
                    radius: 1.0,
                    material: Material {
                        diffuse: if let -5 = k {
                            Color::OIL_1
                        } else if let -0 = k {
                            Color::OIL_2
                        } else {
                            Color::OIL_3
                        },
                        specular: if let -5 = k {
                            Color::OIL_1
                        } else if let -0 = k {
                            Color::OIL_2
                        } else {
                            Color::OIL_3
                        },
                        phong_exponent: 50.0,
                    },
                };
                scene.add_shape(sphere);
            }
        }
    }

    let plane = Plane {
        point: vec3(0.0, -5.0, 0.0),
        normal: Vec3::Y,
        material: Material {
            diffuse: Color::OIL_1,
            specular: Color::BLACK,
            phong_exponent: 0.0,
        },
    };
    scene.add_shape(plane);

    scene.add_light(Light {
        position: vec3(-20.0, 5.0, 0.0),
        color: Color::OIL_5,
        intensity: 1.0,
    });

    scene.add_light(Light {
        position: vec3(20.0, 5.0, 0.0),
        color: Color::OIL_1,
        intensity: 0.5,
    });

    scene.render(&mut film);

    if let Err(why) = film.save_to_image("output.png") {
        eprintln!("{}", why);
    }
}
