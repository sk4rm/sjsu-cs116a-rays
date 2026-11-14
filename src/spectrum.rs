//! Wavelengths of visible light, and the colour each one looks.
//!
//! Dispersion is simulated by tracing every camera ray at three single wavelengths.
//! This module picks those wavelengths and says how much red, green and blue each is worth.

use crate::{color::Color, sampling::Rng};

/// The range of wavelengths sampled, in nanometres, from violet to red.
pub const SHORTEST_WAVELENGTH: f32 = 400.0;
pub const LONGEST_WAVELENGTH: f32 = 700.0;

/// The yellow sodium D line. Gemology quotes a stone's index of refraction at this
/// wavelength, so tracing at it reproduces a render without dispersion.
pub const SODIUM_D_WAVELENGTH: f32 = 589.3;

/// One piece of the fits below: a bell curve around `peak` with a different width on
/// each side. `left` and `right` are the inverse widths below and above the peak.
fn lopsided_bell(wavelength: f32, peak: f32, left: f32, right: f32) -> f32 {
    let inverse_width = if wavelength < peak { left } else { right };
    let t = (wavelength - peak) * inverse_width;
    (-0.5 * t * t).exp()
}

/// The CIE 1931 colour matching functions: how strongly light of one wavelength (in
/// nanometres) excites the standard observer's X, Y and Z responses.
///
/// These are the multi-lobe fits from Wyman, Sloan and Shirley, "Simple Analytic
/// Approximations to the CIE XYZ Color Matching Functions", JCGT 2(2), 2013.
fn cie_xyz(wavelength: f32) -> (f32, f32, f32) {
    let x = 0.362 * lopsided_bell(wavelength, 442.0, 0.0624, 0.0374)
        + 1.056 * lopsided_bell(wavelength, 599.8, 0.0264, 0.0323)
        - 0.065 * lopsided_bell(wavelength, 501.1, 0.0490, 0.0382);
    let y = 0.821 * lopsided_bell(wavelength, 568.8, 0.0213, 0.0247)
        + 0.286 * lopsided_bell(wavelength, 530.9, 0.0613, 0.0322);
    let z = 1.217 * lopsided_bell(wavelength, 437.0, 0.0845, 0.0278)
        + 0.681 * lopsided_bell(wavelength, 459.0, 0.0385, 0.0725);
    (x, y, z)
}

/// How much red, green and blue light of one wavelength (in nanometres) is worth.
///
/// A single wavelength is a more saturated colour than a screen can show, which comes
/// out as a negative amount of some channel. Those are clamped to zero.
pub fn rgb_response(wavelength: f32) -> Color {
    let (x, y, z) = cie_xyz(wavelength);

    // The standard matrix from CIE XYZ to linear sRGB.
    Color {
        r: 3.2406 * x - 1.5372 * y - 0.4986 * z,
        g: -0.9689 * x + 1.8758 * y + 0.0415 * z,
        b: 0.0557 * x - 0.2040 * y + 1.0570 * z,
    }
    .map(|channel| channel.max(0.0))
}

/// `count` wavelengths between `shortest` and `longest`, in a random order.
///
/// The range is cut into `count` equal bands with one wavelength at a random place in
/// each: stratified and jittered, exactly like the sample positions inside a pixel.
/// The shuffle stops any band from always landing on the same corner of the pixel.
fn stratified_wavelengths(shortest: f32, longest: f32, count: usize, rng: &mut Rng) -> Vec<f32> {
    let band_width = (longest - shortest) / count as f32;

    let mut wavelengths = Vec::new();
    for band in 0..count {
        wavelengths.push(shortest + (band as f32 + rng.next_f32()) * band_width);
    }

    rng.shuffle(&mut wavelengths);
    wavelengths
}

/// For each of a pixel's `count` samples, three wavelengths to trace it at: one from the
/// blue third of the spectrum, one from the green third and one from the red third.
///
/// Three per sample means every sample measures red, green and blue, so the edge of a
/// shape gets no colour noise. Different wavelengths for every sample means the pixel
/// as a whole sees `3 * count` of them, so a rainbow comes out smooth and not as three
/// hard bands.
pub fn wavelength_triples(count: usize, rng: &mut Rng) -> Vec<[f32; 3]> {
    let third = (LONGEST_WAVELENGTH - SHORTEST_WAVELENGTH) / 3.0;
    let blue_to_green = SHORTEST_WAVELENGTH + third;
    let green_to_red = LONGEST_WAVELENGTH - third;

    let blues = stratified_wavelengths(SHORTEST_WAVELENGTH, blue_to_green, count, rng);
    let greens = stratified_wavelengths(blue_to_green, green_to_red, count, rng);
    let reds = stratified_wavelengths(green_to_red, LONGEST_WAVELENGTH, count, rng);

    let mut triples = Vec::new();
    for sample in 0..count {
        triples.push([blues[sample], greens[sample], reds[sample]]);
    }
    triples
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_of_the_spectrum_looks_the_colour_you_expect() {
        let blue = rgb_response(450.0);
        assert!(blue.b > blue.r && blue.b > blue.g);

        let green = rgb_response(540.0);
        assert!(green.g > green.r && green.g > green.b);

        let red = rgb_response(620.0);
        assert!(red.r > red.g && red.r > red.b);
    }

    #[test]
    fn sodium_light_is_yellow() {
        let sodium = rgb_response(SODIUM_D_WAVELENGTH);
        assert!(sodium.r > 0.0 && sodium.g > 0.0);
        assert_eq!(sodium.b, 0.0); // More saturated than a screen can show, so clamped.
    }

    #[test]
    fn no_response_is_ever_negative() {
        for nanometres in 380..=780 {
            let response = rgb_response(nanometres as f32);
            assert!(response.r >= 0.0 && response.g >= 0.0 && response.b >= 0.0);
        }
    }

    #[test]
    fn the_luminance_fit_peaks_in_the_green_near_555_nm() {
        let (_, y, _) = cie_xyz(555.0);
        assert!((y - 1.0).abs() < 0.02);
    }

    #[test]
    fn stratified_wavelengths_put_one_in_every_band() {
        let mut rng = Rng::for_pixel(4, 2);
        let mut wavelengths = stratified_wavelengths(400.0, 700.0, 6, &mut rng);
        assert_eq!(wavelengths.len(), 6);

        // Six bands of 50 nm: 400-450, 450-500, ... 650-700.
        wavelengths.sort_by(f32::total_cmp);
        for (band, wavelength) in wavelengths.iter().enumerate() {
            let band_start = 400.0 + 50.0 * band as f32;
            assert!((band_start..band_start + 50.0).contains(wavelength));
        }
    }

    #[test]
    fn each_triple_has_a_blue_a_green_and_a_red_wavelength() {
        let mut rng = Rng::for_pixel(4, 2);
        let triples = wavelength_triples(16, &mut rng);
        assert_eq!(triples.len(), 16);

        for [blue, green, red] in triples {
            assert!((400.0..500.0).contains(&blue));
            assert!((500.0..600.0).contains(&green));
            assert!((600.0..700.0).contains(&red));
        }
    }

    #[test]
    fn every_triple_gives_every_channel_some_weight() {
        // `Scene::trace_dispersed` divides by these sums, so none may be zero.
        for pixel in 0..100 {
            let mut rng = Rng::for_pixel(pixel, 0);
            for triple in wavelength_triples(16, &mut rng) {
                let mut sum = Color::BLACK;
                for wavelength in triple {
                    sum += rgb_response(wavelength);
                }
                assert!(sum.r > 0.01 && sum.g > 0.01 && sum.b > 0.01, "{triple:?}");
            }
        }
    }
}
