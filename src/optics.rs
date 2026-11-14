//! The lecture math for light meeting a smooth surface, as plain functions.
//!
//! Conventions shared by everything here:
//! - `d` is the unit direction the light ray is travelling in.
//! - `n` is the unit surface normal on the side the ray arrives from, so `d.dot(n) <= 0`.

use glam::Vec3;

use crate::color::Color;

/// Mirror reflection: r = d - 2 (d . n) n.
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

/// Snell's law in vector form: the direction of the ray after it crosses the surface.
///
/// `eta` is n1 / n2, the index of the side the ray comes from over the index of the
/// side it goes into. Returns `None` on total internal reflection, when no light crosses.
pub fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    let cos_incident = -d.dot(n);
    let sin2_incident = 1.0 - cos_incident * cos_incident;

    // k is the squared cosine of the transmitted angle. When it is negative, Snell's law
    // is asking for a sine above 1, which no angle has.
    let k = 1.0 - eta * eta * sin2_incident;
    if k < 0.0 {
        return None;
    }

    Some(eta * d + (eta * cos_incident - k.sqrt()) * n)
}

/// Schlick's approximation of the Fresnel reflectance: the fraction of light that is
/// reflected, with the rest refracted, where a ray crosses between indices `n1` and `n2`.
///
/// `cos_theta` is the cosine of the angle between the ray and the normal *on the side
/// with the lower index*: the incident angle when entering a gem, the transmitted angle
/// when leaving it. Using the incident angle on the way out underestimates the reflection
/// near the critical angle.
pub fn schlick(cos_theta: f32, n1: f32, n2: f32) -> f32 {
    let r0 = ((n1 - n2) / (n1 + n2)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}

/// Beer-Lambert law: the fraction of light, per colour channel, that survives travelling
/// `distance` through a material with the given absorption coefficient. T(d) = e^(-sigma d).
pub fn transmittance(absorption: Color, distance: f32) -> Color {
    absorption.map(|sigma| (-sigma * distance).exp())
}

/// The absorption coefficient that tints white light to `color` after it has travelled
/// `thickness` through the material: sigma = -ln(c) / d, the Beer-Lambert law solved for sigma.
///
/// Each channel of `color` must be above 0 (nothing absorbs everything) and at most 1.
pub fn absorption_for(color: Color, thickness: f32) -> Color {
    color.map(|c| -c.ln() / thickness)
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

    /// A unit direction heading down onto a floor whose normal is +Y, at `degrees` from it.
    fn incoming_at(degrees: f32) -> Vec3 {
        let angle = degrees.to_radians();
        vec3(angle.sin(), -angle.cos(), 0.0)
    }

    /// The angle in degrees between a direction heading down and the downward normal.
    fn angle_below_floor(direction: Vec3) -> f32 {
        direction.dot(-Vec3::Y).acos().to_degrees()
    }

    const AIR: f32 = 1.0;
    const GLASS: f32 = 1.5;
    const DIAMOND: f32 = 2.417;

    #[test]
    fn refract_passes_straight_through_at_normal_incidence() {
        let straight_down = incoming_at(0.0);
        let refracted = refract(straight_down, Vec3::Y, AIR / GLASS).unwrap();
        assert_vec(refracted, straight_down);
    }

    #[test]
    fn refract_with_equal_indices_leaves_the_direction_unchanged() {
        let d = incoming_at(60.0);
        assert_vec(refract(d, Vec3::Y, 1.0).unwrap(), d);
    }

    #[test]
    fn refract_bends_45_degrees_to_about_28_degrees_entering_glass() {
        let refracted = refract(incoming_at(45.0), Vec3::Y, AIR / GLASS).unwrap();
        assert!((angle_below_floor(refracted) - 28.13).abs() < 0.01);
        assert!((refracted.length() - 1.0).abs() < 1e-6);
    }

    #[test]
    fn refract_bends_away_from_the_normal_when_leaving_glass() {
        let refracted = refract(incoming_at(28.13), Vec3::Y, GLASS / AIR).unwrap();
        assert!((angle_below_floor(refracted) - 45.0).abs() < 0.01);
    }

    #[test]
    fn refract_returns_none_leaving_diamond_at_30_degrees() {
        // Diamond's critical angle is asin(1 / 2.417), about 24.4 degrees.
        assert!(refract(incoming_at(24.0), Vec3::Y, DIAMOND / AIR).is_some());
        assert!(refract(incoming_at(30.0), Vec3::Y, DIAMOND / AIR).is_none());
    }

    #[test]
    fn schlick_head_on_is_4_percent_for_glass_and_17_percent_for_diamond() {
        assert!((schlick(1.0, AIR, GLASS) - 0.04).abs() < 1e-4);
        assert!((schlick(1.0, AIR, DIAMOND) - 0.172).abs() < 1e-3);
    }

    #[test]
    fn schlick_is_the_same_entering_and_leaving() {
        assert_eq!(schlick(0.7, AIR, GLASS), schlick(0.7, GLASS, AIR));
    }

    #[test]
    fn schlick_reflects_everything_at_a_grazing_angle() {
        assert!((schlick(0.0, AIR, GLASS) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn schlick_reflects_nothing_head_on_between_equal_indices() {
        assert_eq!(schlick(1.0, GLASS, GLASS), 0.0);
    }

    fn assert_color(actual: Color, expected: Color) {
        assert_vec(
            vec3(actual.r, actual.g, actual.b),
            vec3(expected.r, expected.g, expected.b),
        );
    }

    const SAPPHIRE_BLUE: Color = Color {
        r: 0.15,
        g: 0.3,
        b: 0.9,
    };

    #[test]
    fn transmittance_is_total_over_no_distance_or_with_no_absorption() {
        let absorption = absorption_for(SAPPHIRE_BLUE, 1.0);
        assert_color(transmittance(absorption, 0.0), Color::WHITE);
        assert_color(transmittance(Color::BLACK, 100.0), Color::WHITE);
    }

    #[test]
    fn absorption_for_gives_the_target_colour_at_the_reference_thickness() {
        let absorption = absorption_for(SAPPHIRE_BLUE, 2.0);
        assert_color(transmittance(absorption, 2.0), SAPPHIRE_BLUE);
    }

    #[test]
    fn a_sapphire_absorbs_red_strongly_and_blue_weakly() {
        let absorption = absorption_for(SAPPHIRE_BLUE, 1.0);
        assert!(absorption.r > absorption.g && absorption.g > absorption.b);
    }

    #[test]
    fn twice_the_thickness_squares_the_transmittance() {
        let absorption = absorption_for(SAPPHIRE_BLUE, 1.0);
        assert_color(
            transmittance(absorption, 2.0),
            SAPPHIRE_BLUE * SAPPHIRE_BLUE,
        );
    }
}
