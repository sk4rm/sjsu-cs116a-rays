use std::ops::{Add, AddAssign, Div, Mul};

use glam::Vec3;
use image::Rgba;

#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color {
    pub const WHITE: Self = Self {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    };
    pub const BLACK: Self = Self {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };

    // Color palette from https://lospec.com/palette-list/oil-6
    pub const OIL_1: Self = Self::from_rgb_hex(0xfbf5ef);
    pub const OIL_2: Self = Self::from_rgb_hex(0xf2d3ab);
    pub const OIL_3: Self = Self::from_rgb_hex(0xc69fa5);
    pub const OIL_4: Self = Self::from_rgb_hex(0x8b6d9c);
    pub const OIL_5: Self = Self::from_rgb_hex(0x494d7e);
    pub const OIL_6: Self = Self::from_rgb_hex(0x272744);

    pub const fn from_rgb_hex(hex: u32) -> Self {
        Self {
            r: ((hex >> 16) & 0xff) as f32 / 255.0,
            g: ((hex >> 8) & 0xff) as f32 / 255.0,
            b: (hex & 0xff) as f32 / 255.0,
        }
    }

    /// Get the color from its wavelength via Bruton's approximation.
    /// Hue is determined by the wavelength. Saturation is always `1.0`.
    /// Value is `1.0` mostly except near the edges where fallout occurs.
    pub fn from_wavelength(wavelength_nm: f32) -> Self {
        let w = wavelength_nm;
        let (r, g, b) = match w {
            w if w < 380.0 => (0.0, 0.0, 0.0),
            w if w < 440.0 => ((440.0 - w) / 60.0, 0.0, 1.0),
            w if w < 490.0 => (0.0, (w - 440.0) / 50.0, 1.0),
            w if w < 510.0 => (0.0, 1.0, (510.0 - w) / 20.0),
            w if w < 580.0 => ((w - 510.0) / 70.0, 1.0, 0.0),
            w if w < 645.0 => (1.0, (645.0 - w) / 65.0, 0.0),
            w if w <= 780.0 => (1.0, 0.0, 0.0),
            _ => (0.0, 0.0, 0.0),
        };

        // Fade out near the edge.
        let falloff = if w < 420.0 {
            0.3 + 0.7 * (w - 380.0) / 40.0
        } else if w > 700.0 {
            0.3 + 0.7 * (780.0 - w) / 80.0
        } else {
            1.0
        };

        falloff * Self { r, g, b }
    }

    pub fn mix(a: Color, b: Color, t: f32) -> Color {
        (1.0 - t) * a + t * b
    }

    pub fn tone_map(self) -> Self {
        let peak = self.r.max(self.g).max(self.b);
        if peak > 1.0 {
            (1.0 / peak) * self
        } else {
            self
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
            255,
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
        Self {
            r: value.x.clamp(0.0, 1.0),
            g: value.y.clamp(0.0, 1.0),
            b: value.z.clamp(0.0, 1.0),
        }
    }
}

impl From<Rgba<u8>> for Color {
    fn from(value: Rgba<u8>) -> Self {
        Self {
            r: value.0[0] as f32 / u8::MAX as f32,
            g: value.0[1] as f32 / u8::MAX as f32,
            b: value.0[2] as f32 / u8::MAX as f32,
        }
    }
}

impl Add for Color {
    type Output = Color;

    fn add(self, rhs: Self) -> Self::Output {
        Color {
            r: self.r + rhs.r,
            g: self.g + rhs.g,
            b: self.b + rhs.b,
        }
    }
}

impl AddAssign for Color {
    fn add_assign(&mut self, rhs: Self) {
        self.r = self.r + rhs.r;
        self.g = self.g + rhs.g;
        self.b = self.b + rhs.b;
    }
}

impl Mul<Color> for f32 {
    type Output = Color;

    fn mul(self, rhs: Color) -> Self::Output {
        Color {
            r: self * rhs.r,
            g: self * rhs.g,
            b: self * rhs.b,
        }
    }
}

impl Mul for Color {
    type Output = Color;

    fn mul(self, rhs: Self) -> Self::Output {
        Color {
            r: self.r * rhs.r,
            g: self.g * rhs.g,
            b: self.b * rhs.b,
        }
    }
}

impl Div for Color {
    type Output = Color;

    fn div(self, rhs: Color) -> Self::Output {
        Color {
            r: self.r / rhs.r,
            g: self.g / rhs.g,
            b: self.b / rhs.b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn assert_vec(actual: Vec3, expected: Vec3) {
        assert!(
            (actual - expected).length() < 1e-5,
            "{actual:?} != {expected:?}"
        );
    }

    fn assert_color(actual: Color, expected: Color) {
        assert_vec(
            vec3(actual.r, actual.g, actual.b),
            vec3(expected.r, expected.g, expected.b),
        );
    }

    #[test]
    fn hex_colors_decode_channels_and_ignore_high_byte() {
        assert_color(
            Color::from_rgb_hex(0xab804020),
            Color {
                r: 128.0 / 255.0,
                g: 64.0 / 255.0,
                b: 32.0 / 255.0,
            },
        );
        assert_color(Color::from(0xffffff), Color::WHITE);
        assert_color(Color::from(0), Color::BLACK);
    }

    #[test]
    fn vector_colors_clamp_each_channel() {
        assert_color(
            Color::from(vec3(-0.5, 0.25, 2.0)),
            Color {
                r: 0.0,
                g: 0.25,
                b: 1.0,
            },
        );
    }

    #[test]
    fn rgba_conversion_clamps_rounds_and_sets_opaque_alpha() {
        assert_eq!(
            image::Rgba::from(Color {
                r: -1.0,
                g: 0.5,
                b: 2.0
            })
            .0,
            [0, 128, 255, 255]
        );
        assert_eq!(
            image::Rgba::from(Color::from_rgb_hex(0x123456)).0,
            [0x12, 0x34, 0x56, 255]
        );
    }

    #[test]
    fn color_arithmetic_preserves_unclamped_lighting_values() {
        let a = Color {
            r: 0.25,
            g: 0.5,
            b: 0.75,
        };
        let b = Color {
            r: 0.5,
            g: 0.25,
            b: 1.0,
        };
        let sum = Color {
            r: 0.75,
            g: 0.75,
            b: 1.75,
        };
        assert_color(a + b, sum);
        let mut accumulated = a;
        accumulated += b;
        assert_color(accumulated, sum);
        assert_color(
            2.0 * a,
            Color {
                r: 0.5,
                g: 1.0,
                b: 1.5,
            },
        );
        assert_color(
            a * b,
            Color {
                r: 0.125,
                g: 0.125,
                b: 0.75,
            },
        );
    }
}
