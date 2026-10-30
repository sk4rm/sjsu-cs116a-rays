use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use glam::{Mat4, Vec3, vec3};

use crate::{
    color::Color,
    material::{Material, simple_diffuse},
    ray::Ray,
    shapes::{Hit, Shape},
};

#[derive(Debug)]
pub struct Triangle {
    pub vertices: [usize; 3],
    pub normals: Option<[usize; 3]>,
}

#[derive(Debug)]
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub material: Material,
}

impl PolyMesh {
    fn corners(&self, triangle_index: usize) -> [Vec3; 3] {
        let [i, j, k] = self.triangles[triangle_index].vertices;
        [self.vertices[i], self.vertices[j], self.vertices[k]]
    }

    fn face_normal(&self, triangle_index: usize) -> Vec3 {
        let [a, b, c] = self.corners(triangle_index);
        (b - a).cross(c - a).normalize()
    }

    #[allow(unused)]
    #[deprecated]
    fn smooth_shade(&mut self) {
        let mut vertex_normals = vec![Vec3::ZERO; self.vertices.len()];
        for (triangle_index, triangle) in self.triangles.iter().enumerate() {
            let normal = self.face_normal(triangle_index);
            let [i, j, k] = triangle.vertices;
            vertex_normals[i] += normal;
            vertex_normals[j] += normal;
            vertex_normals[k] += normal;
        }
        self.normals = vertex_normals.iter().map(|n| n.normalize()).collect();
        // TODO: Assign to Triangle.normals.
    }

    fn shading_normal(&self, triangle_index: usize, beta: f32, gamma: f32) -> Vec3 {
        if let Some([i, j, k]) = self.triangles[triangle_index].normals {
            let alpha = 1.0 - beta - gamma;
            let n = alpha * self.normals[i] + beta * self.normals[j] + gamma * self.normals[k];
            n.normalize()
        } else {
            self.face_normal(triangle_index)
        }
    }

    // ray e + t d against triangle (a, b, c) -> (t, beta, gamma) of the hit
    fn hit_triangle(&self, t: usize, ray: Ray, t_min: f32, t_max: f32) -> Option<(f32, f32, f32)> {
        let [a, b, c] = self.corners(t);
        let e = ray.origin();
        let d = ray.direction();

        let e1 = b - a; // the two edge vectors
        let e2 = c - a;
        let p = d.cross(e2);
        let det = e1.dot(p); // = the determinant of the 3x3 system
        if det.abs() < 1e-8 {
            return None;
        } // ray parallel to the plane
        let inv = 1.0 / det;
        let s = e - a;
        let beta = s.dot(p) * inv; // Cramer's rule, one unknown at a time ...
        if beta < 0.0 || beta > 1.0 {
            return None;
        }
        let q = s.cross(e1);
        let gamma = d.dot(q) * inv; // ... bailing out as soon as one fails
        if gamma < 0.0 || beta + gamma > 1.0 {
            return None;
        }
        let t = e2.dot(q) * inv;
        if t < t_min || t > t_max {
            return None;
        }
        Some((t, beta, gamma))
    }

    pub fn load_obj(path: impl AsRef<Path>) -> Result<PolyMesh, Box<dyn Error>> {
        let mut mesh = PolyMesh::default();

        let file = File::open(path)?;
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
                Some(x) => eprintln!("warn: unsupported type {x}"),
            }
        }

        Ok(mesh)
    }

    pub fn position(&self) -> Vec3 {
        // Average all the vertex positions.
        let sum: Vec3 = self.vertices.iter().sum();
        let denom = Vec3::splat(1.0 / self.vertices.len() as f32);
        sum * denom
    }

    pub fn transform(&mut self, transformation: Mat4) {
        self.vertices.iter_mut().for_each(|vertex| {
            *vertex = transformation.transform_point3(*vertex);
        });

        // Transform the normals, too.
        let normal_matrix = transformation.inverse().transpose();
        for normal in &mut self.normals {
            *normal = normal_matrix.transform_vector3(*normal).normalize();
        }
    }
}

impl Shape for PolyMesh {
    fn transform(&mut self, transformation: Mat4) {
        PolyMesh::transform(self, transformation);
    }

    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest_t = t_max;
        let mut closest_hit = None;

        for i in 0..self.triangles.len() {
            if let Some((t, beta, gamma)) = self.hit_triangle(i, ray, t_min, closest_t) {
                closest_t = t;
                closest_hit = Some(Hit {
                    t: closest_t,
                    point: ray.origin() + closest_t * ray.direction(),
                    normal: self.shading_normal(i, beta, gamma),
                    material: self.material,
                })
            }
        }

        closest_hit
    }
}

impl Default for PolyMesh {
    fn default() -> Self {
        Self {
            vertices: Default::default(),
            normals: Default::default(),
            triangles: Default::default(),
            material: simple_diffuse(Color::from(0xff00ff)),
        }
    }
}
