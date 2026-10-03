use std::ops::{Add, AddAssign, Mul};

use glam::Vec3;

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
