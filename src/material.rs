use crate::color::Color;

pub fn simple_diffuse(color: Color) -> Material {
    Material {
        diffuse: color,
        specular: Color::BLACK,
        phong_exponent: 0.0,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub phong_exponent: f32,
}
