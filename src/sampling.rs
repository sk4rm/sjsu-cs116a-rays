//! Where inside a pixel to take samples, and the random numbers to choose with.

/// A small pseudo-random number generator (xorshift32).
///
/// Every pixel gets its own generator seeded from its coordinates. That keeps a render
/// identical from run to run, and independent of which thread happens to draw which row.
pub struct Rng {
    state: u32,
}

impl Rng {
    pub fn for_pixel(x: u32, y: u32) -> Self {
        // Multiplying by large odd numbers spreads neighbouring pixels far apart.
        let seed = x.wrapping_mul(0x9e3779b9) ^ y.wrapping_mul(0x85ebca6b) ^ 0x2545f491;

        // Xorshift is stuck at zero forever if it ever starts there.
        let mut rng = Self { state: seed.max(1) };

        // The first few outputs of similar seeds look alike, so throw them away.
        for _ in 0..4 {
            rng.next_f32();
        }
        rng
    }

    /// A number in [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 17;
        self.state ^= self.state << 5;
        (self.state >> 8) as f32 / (1 << 24) as f32
    }

    /// Puts `items` in a random order (Fisher-Yates shuffle).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            let chosen = (self.next_f32() * (last + 1) as f32) as usize;
            items.swap(last, chosen);
        }
    }
}

/// Sample positions inside one pixel, as (x, y) offsets from 0 to 1.
///
/// The pixel is divided into `grid` x `grid` cells, with one sample at a random place in
/// each cell. Sampling every cell (stratifying) spreads the samples evenly; the random
/// place (jittering) turns the regular stair-steps of aliasing into less visible noise.
///
/// A `grid` of 1 gives a single sample at the centre of the pixel, with no randomness.
pub fn jittered_offsets(grid: u32, rng: &mut Rng) -> Vec<(f32, f32)> {
    if grid == 1 {
        return vec![(0.5, 0.5)];
    }

    let cell_size = 1.0 / grid as f32;
    let mut offsets = Vec::new();
    for row in 0..grid {
        for column in 0..grid {
            offsets.push((
                (column as f32 + rng.next_f32()) * cell_size,
                (row as f32 + rng.next_f32()) * cell_size,
            ));
        }
    }
    offsets
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_numbers_are_in_the_unit_interval_and_average_one_half() {
        let mut rng = Rng::for_pixel(3, 7);
        let mut sum = 0.0;
        for _ in 0..10_000 {
            let number = rng.next_f32();
            assert!((0.0..1.0).contains(&number));
            sum += number;
        }
        assert!((sum / 10_000.0 - 0.5).abs() < 0.02);
    }

    #[test]
    fn the_same_pixel_always_gets_the_same_numbers() {
        let mut first = Rng::for_pixel(10, 20);
        let mut second = Rng::for_pixel(10, 20);
        for _ in 0..5 {
            assert_eq!(first.next_f32(), second.next_f32());
        }
    }

    #[test]
    fn neighbouring_pixels_get_different_numbers() {
        let here = Rng::for_pixel(10, 20).next_f32();
        assert_ne!(here, Rng::for_pixel(11, 20).next_f32());
        assert_ne!(here, Rng::for_pixel(10, 21).next_f32());
        assert_ne!(
            Rng::for_pixel(0, 0).next_f32(),
            Rng::for_pixel(0, 1).next_f32()
        );
    }

    #[test]
    fn shuffle_keeps_every_item_and_changes_the_order() {
        let mut items: Vec<u32> = (0..16).collect();
        Rng::for_pixel(1, 2).shuffle(&mut items);

        assert_ne!(items, (0..16).collect::<Vec<u32>>());
        items.sort();
        assert_eq!(items, (0..16).collect::<Vec<u32>>());
    }

    #[test]
    fn a_grid_of_one_samples_the_pixel_centre() {
        let mut rng = Rng::for_pixel(0, 0);
        assert_eq!(jittered_offsets(1, &mut rng), vec![(0.5, 0.5)]);
    }

    #[test]
    fn a_grid_of_four_puts_one_sample_in_each_of_sixteen_cells() {
        let mut rng = Rng::for_pixel(5, 5);
        let offsets = jittered_offsets(4, &mut rng);
        assert_eq!(offsets.len(), 16);

        for (index, (x, y)) in offsets.iter().enumerate() {
            let (row, column) = (index / 4, index % 4);
            // Cell `column` spans x from column / 4 to (column + 1) / 4.
            assert_eq!((x * 4.0).floor() as usize, column);
            assert_eq!((y * 4.0).floor() as usize, row);
        }
    }
}
