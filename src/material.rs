use image::{DynamicImage, GenericImageView};

use crate::color::Color;

pub const SODIUM_D_NM: f32 = 589.3;
const FRAUNHOFER_G_NM: f32 = 430.8;
const FRAUNHOFER_B_NM: f32 = 686.7;

#[derive(Clone, Debug)]
pub struct Material {
    pub lit: bool, // Temporary stand-in for emission.
    pub diffuse: Color,
    pub specular: Color,
    pub phong_exponent: f32,
    pub reflectivity: f32,
    pub dielectric: Option<Dielectric>,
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

#[derive(Clone, Copy, Debug)]
pub struct Dielectric {
    /// Index of refraction at the sodium D line.
    ///
    /// Use `ior_at()` for other wavelengths.
    pub ior: f32,

    /// The wavelengths to be absorbed by the material,
    /// e.g. a blue tint needs absorb yellow light.
    pub absorption: Color,

    /// AKA the B-G interval
    ///
    /// AKA the difference in refractive index between
    /// the Fraunhofer G line (violet) and the Fraunhofer B line (red)
    pub dispersion: f32,
}

impl Dielectric {
    pub fn ior_at(&self, wavelength_nm: f32) -> f32 {
        // Cauchy's equation, n(lambda) = A + B/(lambda^2).

        // Reciprocal square
        let rsq = |lambda: f32| 1.0 / (lambda).powi(2);

        let b = self.dispersion / (rsq(FRAUNHOFER_G_NM) - rsq(FRAUNHOFER_B_NM));
        let a = self.ior - b * rsq(SODIUM_D_NM);

        a + b * rsq(wavelength_nm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DIAMOND: Dielectric = Dielectric {
        ior: 2.417,
        absorption: Color::BLACK,
        dispersion: 0.044,
    };

    #[test]
    fn ior_between_the_lines_follows_cauchy() {
        assert!((DIAMOND.ior_at(550.0) - 2.4227).abs() < 1e-3);
    }

    #[test]
    fn ior_at_sodium_d_is_the_quoted_ior() {
        assert!((DIAMOND.ior_at(SODIUM_D_NM) - 2.417).abs() < 1e-5);
    }

    #[test]
    fn violet_bends_more_than_red_by_the_dispersion() {
        let difference = DIAMOND.ior_at(FRAUNHOFER_G_NM) - DIAMOND.ior_at(FRAUNHOFER_B_NM);
        assert!((difference - 0.044).abs() < 1e-5);
    }
}
