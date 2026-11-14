use image::{DynamicImage, GenericImageView};

use crate::color::Color;

pub fn simple_diffuse(color: Color) -> Material {
    Material {
        diffuse: color,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 0.0,
        texture_image: None,
    }
}

pub fn simple_mirror() -> Material {
    Material {
        diffuse: Color::WHITE,
        specular: Color::BLACK,
        phong_exponent: 0.0,
        reflectivity: 1.0,
        texture_image: None,
    }
}

#[derive(Clone, Debug)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub phong_exponent: f32,
    pub reflectivity: f32,
    pub texture_image: Option<DynamicImage>,
}

impl Material {
    pub fn albedo(&self, u: f32, v: f32) -> Color {
        if let Some(texture) = &self.texture_image {
            let x = ((u * texture.width() as f32) as u32).clamp(0, texture.width() - 1);
            let y = ((v * texture.height() as f32) as u32).clamp(0, texture.height() - 1);
            self.diffuse * texture.get_pixel(x, y).into()
        } else {
            self.diffuse
        }
    }
}
