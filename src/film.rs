use crate::color::Color;

#[derive(Debug)]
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

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn aspect_ratio(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn get_pixel_color(&self, x: u32, y: u32) -> Color {
        let offset = self.pixel_to_offset(x, y);
        self.pixels[offset]
    }

    pub fn set_pixel_color(&mut self, x: u32, y: u32, color: Color) {
        let offset = self.pixel_to_offset(x, y);
        self.pixels[offset] = color;
    }

    pub fn save_to_image(&self, path: &str) -> image::ImageResult<()> {
        let mut image = image::RgbaImage::new(self.width, self.height);

        for (dst, src) in image.pixels_mut().zip(&self.pixels) {
            *dst = (*src).into();
        }

        image.save(path)
    }

    pub fn pixel_to_st(&self, x: u32, y: u32) -> (f32, f32) {
        // Sample pixel centers and convert image-down Y to viewport-up T.
        (
            (x as f32 + 0.5) / self.width as f32,
            1.0 - (y as f32 + 0.5) / self.height as f32,
        )
    }

    fn pixel_to_offset(&self, x: u32, y: u32) -> usize {
        let mut offset: usize;
        offset = (y as usize) * (self.width as usize);
        offset += x as usize;

        offset
    }
}
