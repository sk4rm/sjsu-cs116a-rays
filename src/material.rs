use image::{DynamicImage, GenericImageView, Rgba32FImage};

use crate::color::Color;

pub fn simple_diffuse(color: Color) -> Material {
    Material {
        diffuse: color,
        ..Default::default()
    }
}

/// A surface that shows only the reflection of its surroundings.
pub fn mirror() -> Material {
    Material {
        reflectivity: 1.0,
        ..Default::default()
    }
}

/// The default material is matte black: every field is zero or absent.
#[derive(Clone, Debug, Default)]
pub struct Material {
    pub diffuse: Color,
    pub specular: Color,
    pub phong_exponent: f32,
    pub texture_image: Option<DynamicImage>,
    /// Fraction of the colour that comes from the mirror reflection, from 0 to 1.
    /// The rest comes from the diffuse and specular shading.
    pub reflectivity: f32,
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
