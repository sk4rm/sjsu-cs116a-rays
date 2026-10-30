use glam::Vec3;

use crate::{
    material::Material,
    ray::Ray,
    shapes::{Hit, Shape},
};

pub fn triangle(a: usize, b: usize, c: usize) -> Triangle {
    Triangle::new(a, b, c)
}

pub struct Triangle {
    pub vertices: [usize; 3],
    pub normals: [usize; 3],
}

impl Triangle {
    pub fn new(a: usize, b: usize, c: usize) -> Self {
        Self {
            vertices: [a, b, c],
            normals: [a, b, c],
        }
    }
}

pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub vertex_normals: Vec<Vec3>,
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

    pub fn smooth_shade(&mut self) {
        // TODO: Do we skip if .obj file has explicit vn for the tri?

        let mut vertex_normals = vec![Vec3::ZERO; self.vertices.len()];
        for (triangle_index, triangle) in self.triangles.iter().enumerate() {
            let normal = self.face_normal(triangle_index);
            let [i, j, k] = triangle.vertices;
            vertex_normals[i] += normal;
            vertex_normals[j] += normal;
            vertex_normals[k] += normal;
        }
        self.vertex_normals = vertex_normals.iter().map(|n| n.normalize()).collect();
    }

    fn shading_normal(&self, triangle_index: usize, beta: f32, gamma: f32) -> Vec3 {
        let [i, j, k] = self.triangles[triangle_index].normals;
        let alpha = 1.0 - beta - gamma;
        let n = alpha * self.vertex_normals[i]
            + beta * self.vertex_normals[j]
            + gamma * self.vertex_normals[k];
        n.normalize()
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
}

impl Shape for PolyMesh {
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
