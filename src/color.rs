#[derive(Clone, Copy)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);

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
