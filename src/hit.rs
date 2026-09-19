use glam::Vec3;

#[derive(Debug)]
pub struct Hit {
    pub t: f32,
    pub p: Vec3,
    pub normal: Vec3,
}
