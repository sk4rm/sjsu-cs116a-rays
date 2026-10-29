use glam::Vec3;

use crate::{
    ray::Ray,
    shapes::{Hit, Shape},
};

type Vertex = Vec3;

#[derive(Default)]
pub struct PolyMesh {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[usize; 3]>,
    pub vertex_normals: Vec<Vec3>,
}

impl PolyMesh {
    fn triangle_vertices(&self, t: usize) -> [Vertex; 3] {
        let [i, j, k] = self.triangles[t];
        [self.vertices[i], self.vertices[j], self.vertices[k]]
    }
}

impl Shape for PolyMesh {
    fn hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit> {
        todo!()
    }
}
