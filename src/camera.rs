use glam::Vec3;

use crate::ray::Ray;

#[derive(Debug)]
pub struct Camera {
    origin: Vec3,

    // Basis vectors. Cached for performance reasons.
    u: Vec3,
    v: Vec3,
    w: Vec3,

    // Viewport dimensions in world space units.
    // Not to be confused with image resolution which are in pixels.
    viewport_width: f32,
    viewport_height: f32,

    // Cached for frequent screen-to-ray computations.
    viewport_bottom_left: Vec3,

    pub near_clip: f32,
    pub far_clip: f32,
}

impl Camera {
    pub fn new(
        origin: Vec3,
        target: Vec3,
        up: Vec3,
        aspect_ratio: f32,
        vertical_fov_degrees: f32,
        near_clip: f32,
        far_clip: f32,
    ) -> Self {
        let w = (origin - target).normalize(); // Camera back.
        assert!(
            up.cross(w).length_squared() > 1e-8,
            "camera up vector must not be parallel to view direction"
        );

        let u = up.cross(w).normalize(); // Camera right.
        let v = w.cross(u); // Camera up.

        let theta = vertical_fov_degrees.to_radians();
        let viewport_height = 2.0 * (theta * 0.5).tan();
        let viewport_width = viewport_height * aspect_ratio;

        let mut viewport_bottom_left = origin;
        viewport_bottom_left -= w; // Move d=1 steps forward.
        viewport_bottom_left -= 0.5 * viewport_width * u; // Move half-width steps to the left.
        viewport_bottom_left -= 0.5 * viewport_height * v; // Move half-height steps downward.

        assert!(near_clip < far_clip);

        Self {
            origin,
            u,
            v,
            w,
            viewport_width,
            viewport_height,
            viewport_bottom_left,
            near_clip,
            far_clip,
        }
    }

    pub fn forward(&self) -> Vec3 {
        -self.w
    }

    pub fn right(&self) -> Vec3 {
        self.u
    }

    pub fn up(&self) -> Vec3 {
        self.v
    }

    pub fn origin(&self) -> Vec3 {
        self.origin
    }

    pub fn screen_to_ray(&self, s: f32, t: f32) -> Ray {
        let mut direction = self.viewport_bottom_left - self.origin;
        direction += s * self.viewport_width * self.right();
        direction += t * self.viewport_height * self.up();

        // Unit length, so a hit's `t` is the distance travelled along the ray.
        Ray::new(self.origin, direction.normalize())
    }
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

    fn camera(near: f32, far: f32) -> Camera {
        Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 2.0, 90.0, near, far)
    }

    #[test]
    fn camera_basis_tracks_a_translated_rotated_view() {
        let origin = vec3(2.0, 3.0, 4.0);
        let camera = Camera::new(origin, origin + Vec3::X, Vec3::Y, 1.0, 60.0, 0.1, 10.0);
        assert_vec(camera.origin(), origin);
        assert_vec(camera.forward(), Vec3::X);
        assert_vec(camera.right(), Vec3::Z);
        assert_vec(camera.up(), Vec3::Y);
        let ray = camera.screen_to_ray(0.5, 0.5);
        assert_vec(ray.origin(), origin);
        assert_vec(ray.direction(), Vec3::X);
    }

    #[test]
    fn camera_corner_rays_use_field_of_view_and_aspect_ratio() {
        let camera = camera(0.1, 10.0);
        assert_vec(
            camera.screen_to_ray(0.0, 0.0).direction(),
            vec3(-2.0, -1.0, -1.0).normalize(),
        );
        assert_vec(
            camera.screen_to_ray(1.0, 1.0).direction(),
            vec3(2.0, 1.0, -1.0).normalize(),
        );
        let narrow = Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Y, 1.0, 60.0, 0.1, 10.0);
        assert_vec(
            narrow.screen_to_ray(1.0, 1.0).direction(),
            vec3(1.0 / 3.0_f32.sqrt(), 1.0 / 3.0_f32.sqrt(), -1.0).normalize(),
        );
    }

    #[test]
    fn camera_rays_have_unit_length_directions() {
        let camera = camera(0.1, 10.0);
        for (s, t) in [(0.0, 0.0), (0.5, 0.5), (1.0, 0.25)] {
            let length = camera.screen_to_ray(s, t).direction().length();
            assert!((length - 1.0).abs() < 1e-6, "length was {length}");
        }
    }

    #[test]
    #[should_panic(expected = "camera up vector must not be parallel")]
    fn camera_rejects_parallel_up_vector() {
        Camera::new(Vec3::ZERO, -Vec3::Z, Vec3::Z, 1.0, 60.0, 0.1, 10.0);
    }

    #[test]
    #[should_panic]
    fn camera_rejects_equal_clip_bounds() {
        camera(1.0, 1.0);
    }

    #[test]
    #[should_panic]
    fn camera_rejects_reversed_clip_bounds() {
        camera(10.0, 1.0);
    }
}
