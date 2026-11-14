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
        // Sample pixel centers.
        self.subpixel_to_st(x, y, (0.5, 0.5))
    }

    /// Like `pixel_to_st`, for a point inside the pixel. `offset` runs from (0, 0) at the
    /// pixel's top-left corner to (1, 1) at its bottom-right corner.
    pub fn subpixel_to_st(&self, x: u32, y: u32, offset: (f32, f32)) -> (f32, f32) {
        // Convert image-down Y to viewport-up T.
        (
            (x as f32 + offset.0) / self.width as f32,
            1.0 - (y as f32 + offset.1) / self.height as f32,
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
    use glam::{Vec3, vec3};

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
    fn film_initializes_black_and_keeps_pixel_writes_independent() {
        let mut film = Film::new(3, 2);
        assert_eq!((film.width(), film.height()), (3, 2));
        assert_eq!(film.aspect_ratio(), 1.5);
        for y in 0..2 {
            for x in 0..3 {
                assert_color(film.get_pixel_color(x, y), Color::BLACK);
            }
        }
        film.set_pixel_color(2, 0, Color::OIL_1);
        film.set_pixel_color(0, 1, Color::OIL_2);
        assert_color(film.get_pixel_color(2, 0), Color::OIL_1);
        assert_color(film.get_pixel_color(0, 1), Color::OIL_2);
        assert_color(film.get_pixel_color(1, 1), Color::BLACK);
    }

    #[test]
    fn film_samples_pixel_centers_and_flips_vertical_coordinates() {
        let film = Film::new(4, 2);
        assert_eq!(film.pixel_to_st(0, 0), (0.125, 0.75));
        assert_eq!(film.pixel_to_st(3, 1), (0.875, 0.25));
        assert_eq!(Film::new(1, 1).pixel_to_st(0, 0), (0.5, 0.5));
    }

    #[test]
    fn film_subpixel_offsets_cover_the_pixel_from_corner_to_corner() {
        let film = Film::new(4, 2);
        // Pixel (1, 0) spans s from 0.25 to 0.5 and t from 1.0 down to 0.5.
        assert_eq!(film.subpixel_to_st(1, 0, (0.0, 0.0)), (0.25, 1.0));
        assert_eq!(film.subpixel_to_st(1, 0, (1.0, 1.0)), (0.5, 0.5));
        assert_eq!(
            film.subpixel_to_st(1, 0, (0.5, 0.5)),
            film.pixel_to_st(1, 0)
        );
    }

    #[test]
    fn film_png_round_trip_preserves_dimensions_and_row_order() {
        // A process-specific directory avoids collisions between concurrent test runs.
        let dir = std::env::temp_dir().join(format!("rays-film-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("film.png");
        let mut film = Film::new(2, 2);
        for (x, y, hex) in [
            (0, 0, 0xff0000),
            (1, 0, 0x00ff00),
            (0, 1, 0x0000ff),
            (1, 1, 0xffffff),
        ] {
            film.set_pixel_color(x, y, Color::from(hex));
        }
        film.save_to_image(path.to_str().unwrap()).unwrap();
        let loaded = image::open(&path).unwrap().to_rgba8();
        std::fs::remove_file(&path).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        assert_eq!(loaded.dimensions(), (2, 2));
        assert_eq!(loaded.get_pixel(0, 0).0, [255, 0, 0, 255]);
        assert_eq!(loaded.get_pixel(1, 0).0, [0, 255, 0, 255]);
        assert_eq!(loaded.get_pixel(0, 1).0, [0, 0, 255, 255]);
        assert_eq!(loaded.get_pixel(1, 1).0, [255, 255, 255, 255]);
    }

    #[test]
    fn film_reports_unsupported_image_format() {
        assert!(Film::new(1, 1).save_to_image("film.unsupported").is_err());
    }
}
