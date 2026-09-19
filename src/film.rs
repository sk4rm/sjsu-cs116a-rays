use crate::color::Color;

pub struct Film {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        let size = (width as usize) * (height as usize);
        let pixels = vec![Color::BLACK; size];

        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn set_pixel_color(&mut self, x: u32, y: u32, color: Color) {
        let mut offset: usize;
        offset = (y as usize) * (self.width as usize);
        offset += x as usize;

        self.pixels[offset] = color;
    }

    pub fn save_to_image(&self, path: &str) -> image::ImageResult<()> {
        let mut image = image::RgbaImage::new(self.width, self.height);

        for (dst, src) in image.pixels_mut().zip(&self.pixels) {
            *dst = (*src).into();
        }

        image.save(path)
    }
}
