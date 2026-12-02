use std::{
    error::Error,
    fmt::Display,
    fs::File,
    io::{BufRead, BufReader},
    path::Path,
};

use glam::{Mat4, Vec2, Vec3, vec2, vec3};

use crate::{
    color::Color,
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape},
};

#[derive(Debug)]
pub struct Triangle {
    pub vertices: [usize; 3],
    pub uvs: Option<[usize; 3]>,
    pub normals: Option<[usize; 3]>,
}

#[derive(Debug)]
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub uvs: Vec<Vec2>,
    pub material: Material,

    /// Bounding sphere for optimization.
    pub bounds: Option<BoundingSphere>,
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

    pub fn load_obj(path: impl AsRef<Path> + Display) -> Result<PolyMesh, Box<dyn Error>> {
        let mut mesh = PolyMesh::default();

        let file = File::open(&path)?;
        let reader = BufReader::new(file);

        for (i, line) in reader.lines().enumerate() {
            let line = line?;
            let line_number = i + 1;
            let mut tokens = line.split_whitespace();

            match tokens.next() {
                None => {}

                // Vertex
                Some("v") => {
                    let x: f32 = tokens
                        .next()
                        .ok_or(format!("{path}:{line_number}: missing vertex position x"))?
                        .parse()?;
                    let y: f32 = tokens
                        .next()
                        .ok_or(format!("{path}:{line_number}: missing vertex position y"))?
                        .parse()?;
                    let z: f32 = tokens
                        .next()
                        .ok_or(format!("{path}:{line_number}: missing vertex position z"))?
                        .parse()?;
                    mesh.vertices.push(vec3(x, y, z));
                }

                // Vertex normal
                Some("vn") => {
                    let x: f32 = tokens
                        .next()
                        .ok_or(format!("line {line_number}: missing vertex normal x"))?
                        .parse()?;
                    let y: f32 = tokens
                        .next()
                        .ok_or(format!("line {line_number}: missing vertex normal y"))?
                        .parse()?;
                    let z: f32 = tokens
                        .next()
                        .ok_or(format!("line {line_number}: missing vertex normal z"))?
                        .parse()?;
                    mesh.normals.push(vec3(x, y, z));
                }

                // Triangle / face
                Some("f") => {
                    let mut corners = Vec::new();
                    for token in tokens {
                        let mut parts = token.split('/');
                        let v: usize = parts
                            .next()
                            .ok_or(format!("{path}:{line_number}: missing vertex indices"))?
                            .parse()?;
                        let vt: Option<usize> = parts.next().and_then(|s| s.parse().ok());
                        let vn: Option<usize> = parts.next().and_then(|s| s.parse().ok());
                        corners.push((v - 1, vt.map(|i| i - 1), vn.map(|i| i - 1)));
                    }

                    if corners.len() < 3 {
                        return Err(
                            format!("{path}:{line_number}: face needs at least 3 corners").into(),
                        );
                    }

                    // Fan triangulation for quads.
                    for i in 1..corners.len() - 1 {
                        let (a, b, c) = (corners[0], corners[i], corners[i + 1]);

                        let uvs = match (a.1, b.1, c.1) {
                            (Some(vt_a), Some(vt_b), Some(vt_c)) => Some([vt_a, vt_b, vt_c]),
                            _ => None,
                        };
                        let normals = match (a.2, b.2, c.2) {
                            (Some(vn_a), Some(vn_b), Some(vn_c)) => Some([vn_a, vn_b, vn_c]),
                            _ => None,
                        };

                        mesh.triangles.push(Triangle {
                            vertices: [a.0, b.0, c.0],
                            uvs,
                            normals,
                        });
                    }
                }

                // Texture UVs
                Some("vt") => {
                    let u: f32 = tokens
                        .next()
                        .ok_or("{path}:{line_number}: expected value for u in vt entry")?
                        .parse()?;
                    let v: f32 = tokens
                        .next()
                        .ok_or("{path}:{line_number}: expected value for v in vt entry")?
                        .parse()?;
                    mesh.uvs.push(vec2(u, 1.0 - v)); // Flip v because v=0 is bottom.
                }

                // "#...", "o", "s", "mtllib", etc.
                Some(x) => {
                    if x.starts_with("#") {
                        // Handled here to include comments with no spaces e.g. "#acb123".
                        continue;
                    } else {
                        eprintln!("warn: {path}:{line_number}: unsupported type {x}")
                    }
                }
            }
        }

        // Construct the bounding sphere.
        mesh.update_bounds();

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

        // Update the bounding sphere as well.
        self.update_bounds();
    }

    pub fn centroid(&self) -> Vec3 {
        let mut centroid = Vec3::ZERO;
        for vertex in &self.vertices {
            centroid += vertex;
        }
        centroid / self.vertices.len() as f32
    }

    pub fn update_bounds(&mut self) {
        let centroid = self.centroid();

        let mut furthest_distance = 0.0;
        for vertex in &self.vertices {
            let distance = vertex.distance(centroid);
            if distance > furthest_distance {
                furthest_distance = distance;
            }
        }

        self.bounds = Some(BoundingSphere {
            center: centroid,
            radius: furthest_distance,
        });
    }
}

impl Shape for PolyMesh {
    fn transform(&mut self, transformation: Mat4) {
        PolyMesh::transform(self, transformation);
    }

    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
        // Skip checking triangles if it doesn't even hit the bounding sphere.
        if let Some(bounds) = &self.bounds {
            if bounds.miss(ray) {
                return None;
            }
        }

        let mut closest_t = t_max;
        let mut closest_hit = None;

        for i in 0..self.triangles.len() {
            if let Some((t, beta, gamma)) = self.hit_triangle(i, ray, t_min, closest_t) {
                let alpha = 1.0 - beta - gamma;
                let uv = if let Some([a, b, c]) = self.triangles[i].uvs {
                    let _uv = alpha * self.uvs[a] + beta * self.uvs[b] + gamma * self.uvs[c];
                    Some((_uv[0], _uv[1]))
                } else {
                    None
                };

                closest_t = t;
                closest_hit = Some(Hit {
                    t: closest_t,
                    uv,
                    point: ray.origin() + closest_t * ray.direction(),
                    normal: self.shading_normal(i, beta, gamma),
                    material: &self.material,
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
            uvs: Default::default(),
            material: Material {
                lit: true,
                diffuse: Color::from_rgb_hex(0xff00ff),
                specular: Color::BLACK,
                phong_exponent: 0.0,
                reflectivity: 0.0,
                dielectric: None,
                texture_image: None,
            },
            bounds: Default::default(),
        }
    }
}

#[derive(Debug)]
pub struct BoundingSphere {
    center: Vec3,
    radius: f32,
}

impl BoundingSphere {
    fn miss(&self, ray: Ray) -> bool {
        // Distance from the closest point on the line to the sphere.
        let d = (self.center - ray.origin())
            .cross(ray.direction().normalize())
            .length();

        // If said distance never goes below the radius, we know for sure
        // it never intersects.
        d > self.radius
    }
}
