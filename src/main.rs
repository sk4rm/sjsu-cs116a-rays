use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

use glam::{Vec3, vec3};

use crate::{
    camera::Camera,
    color::Color,
    film::Film,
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

fn main() -> Result<(), Box<dyn Error>> {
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

    let mut mesh = PolyMesh::default();
    let file = File::open("assets/cylinder_3.obj")?;
    let reader = BufReader::new(file);
    for (line_number, line) in reader.lines().enumerate() {
        let line = line?;
        let mut tokens = line.split_whitespace();

        match tokens.next() {
            Some("#") => continue, // Comment
            None => {}             // EOF

            // Vertex
            Some("v") => {
                let x: f32 = tokens
                    .next()
                    .ok_or(format!(
                        "missing vertex position x in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let y: f32 = tokens
                    .next()
                    .ok_or(format!(
                        "missing vertex position y in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let z: f32 = tokens
                    .next()
                    .ok_or(format!(
                        "missing vertex position z in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                mesh.vertices.push(vec3(x, y, z));
            }

            // Vertex normal
            Some("vn") => {
                let x: f32 = tokens
                    .next()
                    .ok_or(format!(
                        "missing vertex normal x in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let y: f32 = tokens
                    .next()
                    .ok_or(format!(
                        "missing vertex normal y in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let z: f32 = tokens
                    .next()
                    .ok_or(format!(
                        "missing vertex normal z in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                mesh.normals.push(vec3(x, y, z));
            }

            // Triangle
            Some("f") => {
                let mut parts = tokens
                    .next()
                    .ok_or(format!("expected three members in line {}", line_number))?
                    .split('/');

                let a: usize = parts
                    .next()
                    .ok_or(format!(
                        "missing vertex index a in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let _ = parts.next(); // Ignoring texture coordinate.
                let vna: Option<usize> = parts.next().and_then(|vn_str| vn_str.parse().ok());

                let mut parts = tokens
                    .next()
                    .ok_or(format!("expected three members in line {}", line_number))?
                    .split('/');

                let b: usize = parts
                    .next()
                    .ok_or(format!(
                        "missing vertex index b in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let _ = parts.next(); // Ignoring texture coordinate.
                let vnb: Option<usize> = parts.next().and_then(|vn_str| vn_str.parse().ok());

                let mut parts = tokens
                    .next()
                    .ok_or(format!("expected three members in line {}", line_number))?
                    .split('/');

                let c: usize = parts
                    .next()
                    .ok_or(format!(
                        "missing vertex index c in line {}",
                        line_number + 1
                    ))?
                    .parse()?;
                let _ = parts.next(); // Ignoring texture coordinate.
                let vnc: Option<usize> = parts.next().and_then(|vn_str| vn_str.parse().ok());

                // For now, all faces either have explicit vertex normals, or no normals.
                let normals = if let (Some(vna), Some(vnb), Some(vnc)) = (vna, vnb, vnc) {
                    Some([vna - 1, vnb - 1, vnc - 1])
                } else {
                    eprintln!(
                        "warn: face in line {} is missing a normal, whole mesh will be flat-shaded",
                        line_number + 1
                    );
                    None
                };

                assert!(a >= 1);
                assert!(b >= 1);
                assert!(c >= 1);

                mesh.triangles.push(Triangle {
                    vertices: [a - 1, b - 1, c - 1],
                    normals,
                });
            }

            // "vt", "o", "s", "mtllib", etc.
            Some(x) => eprintln!("Unsupported type {x}"),
        }
    }

    scene.add_shape(mesh);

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

    let mut film = Film::new(1024, 768);
    scene.render(&mut film);
    film.save_to_image("mesh.png")?;

    Ok(())
}
