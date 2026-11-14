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
    material::{Material, simple_diffuse},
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
    /// A sphere that contains every vertex, kept up to date by `load_obj` and `transform`.
    /// Call `update_bounding_sphere` after changing `vertices` directly. While it is `None`
    /// every ray is tested against every triangle.
    pub bounding_sphere: Option<BoundingSphere>,
}

#[derive(Debug)]
pub struct BoundingSphere {
    pub center: Vec3,
    pub radius: f32,
}

impl BoundingSphere {
    /// True when the ray's whole line stays outside the sphere, so the ray cannot hit
    /// anything inside it.
    pub fn is_missed_by(&self, ray: Ray) -> bool {
        let to_center = self.center - ray.origin();
        let direction = ray.direction().normalize();

        // The cross product's length is the distance from the centre to the line.
        to_center.cross(direction).length() > self.radius
    }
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

        mesh.update_bounding_sphere();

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

        self.update_bounding_sphere();
    }

    pub fn update_bounding_sphere(&mut self) {
        let center = self.position();
        let mut radius: f32 = 0.0;
        for vertex in &self.vertices {
            radius = radius.max(vertex.distance(center));
        }
        self.bounding_sphere = Some(BoundingSphere { center, radius });
    }
}

impl Shape for PolyMesh {
    fn transform(&mut self, transformation: Mat4) {
        PolyMesh::transform(self, transformation);
    }

    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
        // One cheap test can rule out every triangle at once.
        if let Some(bounds) = &self.bounding_sphere
            && bounds.is_missed_by(ray)
        {
            return None;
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
                    front_face: true,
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
            material: simple_diffuse(Color::from(0xff00ff)),
            bounding_sphere: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A single triangle in the plane z = 0, facing +z.
    fn triangle_mesh() -> PolyMesh {
        let mut mesh = PolyMesh {
            vertices: vec![
                vec3(-1.0, -1.0, 0.0),
                vec3(1.0, -1.0, 0.0),
                vec3(0.0, 1.0, 0.0),
            ],
            triangles: vec![Triangle {
                vertices: [0, 1, 2],
                uvs: None,
                normals: None,
            }],
            ..PolyMesh::default()
        };
        mesh.update_bounding_sphere();
        mesh
    }

    #[test]
    fn a_ray_through_the_triangle_hits_it_with_the_winding_normal() {
        let mesh = triangle_mesh();
        let ray = Ray::new(vec3(0.0, 0.0, 5.0), -Vec3::Z);

        let hit = mesh.hit(ray, 0.0, f32::INFINITY).unwrap();

        assert!((hit.t - 5.0).abs() < 1e-5);
        // Counter-clockwise corners seen from +z give a normal of +z.
        assert!(hit.normal.distance(Vec3::Z) < 1e-5);
    }

    #[test]
    fn the_bounding_sphere_contains_every_vertex() {
        let mesh = triangle_mesh();
        let bounds = mesh.bounding_sphere.as_ref().unwrap();

        for vertex in &mesh.vertices {
            assert!(vertex.distance(bounds.center) <= bounds.radius + 1e-6);
        }
    }

    #[test]
    fn the_bounding_sphere_follows_the_mesh_when_it_is_transformed() {
        let mut mesh = triangle_mesh();
        let before = mesh.bounding_sphere.as_ref().unwrap().center;

        mesh.transform(Mat4::from_translation(vec3(10.0, 0.0, 0.0)));

        let after = mesh.bounding_sphere.as_ref().unwrap().center;
        assert!(after.distance(before + vec3(10.0, 0.0, 0.0)) < 1e-5);
        let ray = Ray::new(vec3(10.0, 0.0, 5.0), -Vec3::Z);
        assert!(mesh.hit(ray, 0.0, f32::INFINITY).is_some());
    }

    #[test]
    fn hit_trusts_the_bounding_sphere_so_a_stale_one_hides_the_mesh() {
        let mut mesh = triangle_mesh();
        let through_the_triangle = Ray::new(vec3(0.0, 0.0, 5.0), -Vec3::Z);
        assert!(mesh.hit(through_the_triangle, 0.0, f32::INFINITY).is_some());

        // Moving vertices by hand leaves the sphere behind...
        for vertex in &mut mesh.vertices {
            vertex.x += 10.0;
        }
        let through_the_moved_triangle = Ray::new(vec3(10.0, 0.0, 5.0), -Vec3::Z);
        assert!(
            mesh.hit(through_the_moved_triangle, 0.0, f32::INFINITY)
                .is_none()
        );

        // ...until it is told to catch up.
        mesh.update_bounding_sphere();
        assert!(
            mesh.hit(through_the_moved_triangle, 0.0, f32::INFINITY)
                .is_some()
        );
    }

    #[test]
    fn a_ray_passing_far_from_the_mesh_misses_its_bounding_sphere() {
        let mesh = triangle_mesh();
        let bounds = mesh.bounding_sphere.as_ref().unwrap();

        let far_away = Ray::new(vec3(50.0, 0.0, 5.0), -Vec3::Z);
        let through_the_middle = Ray::new(vec3(0.0, 0.0, 5.0), -Vec3::Z);
        let starting_inside = Ray::new(vec3(0.0, 0.0, 0.1), Vec3::X);

        assert!(bounds.is_missed_by(far_away));
        assert!(!bounds.is_missed_by(through_the_middle));
        assert!(!bounds.is_missed_by(starting_inside));
    }
}
