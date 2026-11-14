use image::{DynamicImage, GenericImageView, Rgba32FImage};

use crate::{color::Color, spectrum::SODIUM_D_WAVELENGTH};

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

/// A glowing surface, such as a studio light panel. Values above 1 stay bright even
/// after a gem has reflected only a few percent of them.
pub fn emissive(emission: Color) -> Material {
    Material {
        emission,
        ..Default::default()
    }
}

/// A transparent material that refracts light, such as glass or a gemstone.
/// The colour comes from `absorption` alone, so `diffuse` stays black.
pub fn dielectric(ior: f32, dispersion: f32, absorption: Color) -> Material {
    Material {
        dielectric: Some(Dielectric {
            ior,
            dispersion,
            absorption,
        }),
        ..Default::default()
    }
}

/// The optical properties of a transparent material.
#[derive(Clone, Debug)]
pub struct Dielectric {
    /// Index of refraction at 589.3 nm (yellow sodium light), the wavelength gemology quotes.
    pub ior: f32,
    /// Gemological dispersion: the index at 430.8 nm minus the index at 686.7 nm.
    /// Zero means every wavelength bends the same amount.
    pub dispersion: f32,
    /// Absorption coefficient per unit length, per colour channel. Zero is perfectly clear.
    pub absorption: Color,
}

impl Dielectric {
    /// The index of refraction for light of the given wavelength in nanometres.
    ///
    /// Uses Cauchy's two-term equation n(lambda) = A + B / lambda^2, with A and B solved
    /// from the two numbers gemology gives: `ior` and `dispersion`. Shorter (bluer)
    /// wavelengths get a higher index, so they bend more.
    pub fn ior_at(&self, wavelength: f32) -> f32 {
        /// 1 / lambda^2 with lambda converted to micrometres, as Cauchy's equation is
        /// usually written.
        fn inverse_square(nanometres: f32) -> f32 {
            let micrometres = nanometres / 1000.0;
            1.0 / (micrometres * micrometres)
        }

        // Fraunhofer's G and B lines, the wavelengths gemological dispersion is measured between.
        const VIOLET: f32 = 430.8;
        const RED: f32 = 686.7;

        // dispersion = n(violet) - n(red) = B * (1 / violet^2 - 1 / red^2)
        let b = self.dispersion / (inverse_square(VIOLET) - inverse_square(RED));
        // ior = n(sodium) = A + B / sodium^2
        let a = self.ior - b * inverse_square(SODIUM_D_WAVELENGTH);

        a + b * inverse_square(wavelength)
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
    /// Light the surface gives off by itself, seen directly and in reflections.
    /// It does not light up other surfaces; only the point lights do that.
    pub emission: Color,
    /// `Some` makes the material transparent; `None` leaves it opaque.
    pub dielectric: Option<Dielectric>,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_diffuse_is_opaque_and_matte() {
        let clay = simple_diffuse(Color::OIL_3);
        assert!(clay.dielectric.is_none());
        assert_eq!(clay.reflectivity, 0.0);
        assert_eq!(clay.diffuse.r, Color::OIL_3.r);
    }

    #[test]
    fn dielectric_is_transparent_with_no_surface_colour() {
        let clear = Color::BLACK; // Absorbs nothing.
        let diamond = dielectric(2.417, 0.044, clear);

        let optics = diamond.dielectric.expect("a dielectric is transparent");
        assert_eq!(optics.ior, 2.417);
        assert_eq!(optics.dispersion, 0.044);
        assert_eq!(
            (diamond.diffuse.r, diamond.diffuse.g, diamond.diffuse.b),
            (0.0, 0.0, 0.0)
        );
    }

    fn diamond() -> Dielectric {
        Dielectric {
            ior: 2.417,
            dispersion: 0.044,
            absorption: Color::BLACK,
        }
    }

    #[test]
    fn ior_at_the_sodium_line_is_the_quoted_index() {
        assert!((diamond().ior_at(SODIUM_D_WAVELENGTH) - 2.417).abs() < 1e-5);
    }

    #[test]
    fn diamond_bends_violet_more_than_red() {
        let violet = diamond().ior_at(430.8);
        let red = diamond().ior_at(686.7);

        assert!((violet - 2.451).abs() < 0.001);
        assert!((red - 2.407).abs() < 0.001);
        assert!((violet - red - 0.044).abs() < 1e-5); // The dispersion, by definition.
    }

    #[test]
    fn zero_dispersion_gives_every_wavelength_the_same_index() {
        let glass = Dielectric {
            ior: 1.5,
            dispersion: 0.0,
            absorption: Color::BLACK,
        };
        assert_eq!(glass.ior_at(400.0), 1.5);
        assert_eq!(glass.ior_at(700.0), 1.5);
    }

    #[test]
    fn struct_update_syntax_fills_in_the_fields_you_do_not_care_about() {
        let shiny_red = Material {
            diffuse: Color::from_rgb_hex(0xff0000),
            specular: Color::WHITE,
            phong_exponent: 50.0,
            ..Default::default()
        };
        assert!(shiny_red.texture_image.is_none());
        assert!(shiny_red.dielectric.is_none());
    }
}
