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

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_color_components(color: Color, r: f32, g: f32, b: f32, a: f32) {
        assert_eq!(color.r, r);
        assert_eq!(color.g, g);
        assert_eq!(color.b, b);
        assert_eq!(color.a, a);
    }

    #[test]
    fn new_film_fills_pixels_with_black() {
        let film = Film::new(3, 2);

        assert_eq!(film.width, 3);
        assert_eq!(film.height, 2);
        assert_eq!(film.pixels.len(), 6);
        for pixel in film.pixels {
            assert_color_components(pixel, 0.0, 0.0, 0.0, 1.0);
        }
    }

    #[test]
    fn aspect_ratio_uses_film_dimensions() {
        let film = Film::new(16, 9);

        assert!((film.aspect_ratio() - 16.0 / 9.0).abs() < 1e-5);
    }

    #[test]
    fn pixel_coordinates_sample_centers_with_upward_t() {
        let film = Film::new(4, 2);
        assert_eq!(film.pixel_to_st(0, 0), (0.125, 0.75));
        assert_eq!(film.pixel_to_st(3, 1), (0.875, 0.25));
        assert_eq!(Film::new(3, 3).pixel_to_st(1, 1), (0.5, 0.5));
    }

    #[test]
    fn set_pixel_color_uses_row_major_coordinates() {
        let mut film = Film::new(3, 2);
        let first = Color::new(1.0, 0.0, 0.0, 1.0);
        let middle = Color::new(0.0, 1.0, 0.0, 1.0);
        let last = Color::new(0.0, 0.0, 1.0, 1.0);

        film.set_pixel_color(0, 0, first);
        film.set_pixel_color(1, 1, middle);
        film.set_pixel_color(2, 1, last);

        assert_color_components(film.pixels[0], 1.0, 0.0, 0.0, 1.0);
        assert_color_components(film.pixels[4], 0.0, 1.0, 0.0, 1.0);
        assert_color_components(film.pixels[5], 0.0, 0.0, 1.0, 1.0);
    }

    #[test]
    fn save_to_image_writes_rgba_pixels() {
        let mut film = Film::new(2, 1);
        film.set_pixel_color(0, 0, Color::new(1.0, 0.5, 0.0, 0.25));

        let path = std::env::temp_dir().join(format!(
            "rays-film-test-{}-{}.png",
            std::process::id(),
            "rgba"
        ));
        let path_string = path.to_string_lossy().into_owned();

        film.save_to_image(&path_string).unwrap();

        let saved = image::open(&path).unwrap().to_rgba8();
        assert_eq!(saved.dimensions(), (2, 1));
        assert_eq!(*saved.get_pixel(0, 0), image::Rgba([255, 128, 0, 64]));
        assert_eq!(*saved.get_pixel(1, 0), image::Rgba([0, 0, 0, 255]));

        std::fs::remove_file(path).unwrap();
    }
}
