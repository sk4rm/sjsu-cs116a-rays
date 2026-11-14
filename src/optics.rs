//! The lecture math for light meeting a smooth surface, as plain functions.
//!
//! Conventions shared by everything here:
//! - `d` is the unit direction the light ray is travelling in.
//! - `n` is the unit surface normal on the side the ray arrives from, so `d.dot(n) <= 0`.

use glam::Vec3;

/// Mirror reflection: r = d - 2 (d . n) n.
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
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

    #[test]
    fn reflect_bounces_a_ray_off_the_floor() {
        let down_and_right = vec3(1.0, -1.0, 0.0).normalize();
        let up_and_right = vec3(1.0, 1.0, 0.0).normalize();
        assert_vec(reflect(down_and_right, Vec3::Y), up_and_right);
    }

    #[test]
    fn reflect_sends_a_head_on_ray_straight_back() {
        assert_vec(reflect(-Vec3::Y, Vec3::Y), Vec3::Y);
    }

    #[test]
    fn reflect_keeps_the_direction_unit_length() {
        let d = vec3(0.3, -0.8, 0.5).normalize();
        assert!((reflect(d, Vec3::Y).length() - 1.0).abs() < 1e-6);
    }
}
