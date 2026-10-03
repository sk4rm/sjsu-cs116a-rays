use crate::color::Color;

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub metallic: f32,
}
