use glam::{Vec3, Vec4};

#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);

    // Color palette from https://lospec.com/palette-list/oil-6
    pub const OIL_1: Self = Self::from_rgb_hex(0xfbf5ef);
    pub const OIL_2: Self = Self::from_rgb_hex(0xf2d3ab);
    pub const OIL_3: Self = Self::from_rgb_hex(0xc69fa5);
    pub const OIL_4: Self = Self::from_rgb_hex(0x8b6d9c);
    pub const OIL_5: Self = Self::from_rgb_hex(0x494d7e);
    pub const OIL_6: Self = Self::from_rgb_hex(0x272744);

    pub const fn from_rgb_hex(hex: u32) -> Self {
        Self::new(
            ((hex >> 16) & 0xff) as f32 / 255.0,
            ((hex >> 8) & 0xff) as f32 / 255.0,
            (hex & 0xff) as f32 / 255.0,
            1.0,
        )
    }

    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self {
            r: r.clamp(0.0, 1.0),
            g: g.clamp(0.0, 1.0),
            b: b.clamp(0.0, 1.0),
            a: a.clamp(0.0, 1.0),
        }
    }
}

impl From<Color> for image::Rgba<u8> {
    fn from(value: Color) -> Self {
        // Quantize to 8 bits.
        Self([
            (value.r.clamp(0.0, 1.0) * u8::MAX as f32).round() as u8,
            (value.g.clamp(0.0, 1.0) * u8::MAX as f32).round() as u8,
            (value.b.clamp(0.0, 1.0) * u8::MAX as f32).round() as u8,
            (value.a.clamp(0.0, 1.0) * u8::MAX as f32).round() as u8,
        ])
    }
}

impl From<u32> for Color {
    fn from(hex: u32) -> Self {
        Self::from_rgb_hex(hex)
    }
}

impl From<Vec3> for Color {
    fn from(value: Vec3) -> Self {
        Self::new(
            value.x.clamp(0.0, 1.0),
            value.y.clamp(0.0, 1.0),
            value.z.clamp(0.0, 1.0),
            1.0,
        )
    }
}

impl From<Vec4> for Color {
    fn from(value: Vec4) -> Self {
        Self::new(
            value.x.clamp(0.0, 1.0),
            value.y.clamp(0.0, 1.0),
            value.z.clamp(0.0, 1.0),
            value.w.clamp(0.0, 1.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_clamps_each_component() {
        let color = Color::new(-0.5, 0.25, 1.5, 2.0);

        assert_eq!(color.r, 0.0);
        assert_eq!(color.g, 0.25);
        assert_eq!(color.b, 1.0);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn black_is_opaque_black() {
        assert_eq!(Color::BLACK.r, 0.0);
        assert_eq!(Color::BLACK.g, 0.0);
        assert_eq!(Color::BLACK.b, 0.0);
        assert_eq!(Color::BLACK.a, 1.0);
    }

    #[test]
    fn converts_color_to_rounded_eight_bit_rgba() {
        let color = Color::new(0.0, 0.5, 1.0, 0.25);
        let rgba: image::Rgba<u8> = color.into();

        assert_eq!(rgba, image::Rgba([0, 128, 255, 64]));
    }

    #[test]
    fn rgba_conversion_clamps_public_component_values() {
        let color = Color {
            r: -1.0,
            g: 2.0,
            b: 0.5,
            a: 1.5,
        };
        let rgba: image::Rgba<u8> = color.into();

        assert_eq!(rgba, image::Rgba([0, 255, 128, 255]));
    }
}
