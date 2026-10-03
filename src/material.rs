use crate::color::Color;

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub phong_exponent: f32,
    pub metallic: f32,
}
