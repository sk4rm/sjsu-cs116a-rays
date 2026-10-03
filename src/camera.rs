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
}

impl Camera {
    pub fn new(
        origin: Vec3,
        target: Vec3,
        up: Vec3,
        aspect_ratio: f32,
        vertical_fov_degrees: f32,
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

        Self {
            origin,
            u,
            v,
            w,
            viewport_width,
            viewport_height,
            viewport_bottom_left,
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

        Ray::new(self.origin, direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_vec3_near(actual: Vec3, expected: Vec3) {
        let epsilon = 1e-5;

        assert!((actual.x - expected.x).abs() < epsilon);
        assert!((actual.y - expected.y).abs() < epsilon);
        assert!((actual.z - expected.z).abs() < epsilon);
    }

    #[test]
    fn new_camera_builds_camera_basis() {
        let camera = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            16.0 / 9.0,
            90.0,
        );

        assert_vec3_near(camera.forward(), Vec3::new(0.0, 0.0, -1.0));
        assert_vec3_near(camera.right(), Vec3::X);
        assert_vec3_near(camera.up(), Vec3::Y);
        assert!((camera.viewport_height - 2.0).abs() < 1e-5);
        assert!((camera.viewport_width - 32.0 / 9.0).abs() < 1e-5);
    }

    #[test]
    fn screen_to_ray_starts_at_camera_origin() {
        let origin = Vec3::new(2.0, 3.0, 4.0);
        let camera = Camera::new(
            origin,
            origin + Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            2.0,
            90.0,
        );

        let ray = camera.screen_to_ray(0.5, 0.5);

        assert_vec3_near(ray.origin(), origin);
        assert_vec3_near(ray.direction(), Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    fn screen_to_ray_uses_viewport_offsets() {
        let camera = Camera::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0), Vec3::Y, 2.0, 90.0);

        let bottom_left = camera.screen_to_ray(0.0, 0.0);
        let top_right = camera.screen_to_ray(1.0, 1.0);

        assert_vec3_near(bottom_left.direction(), Vec3::new(-2.0, -1.0, -1.0));
        assert_vec3_near(top_right.direction(), Vec3::new(2.0, 1.0, -1.0));
    }

    #[test]
    fn center_ray_points_at_target_across_fovs_and_aspect_ratios() {
        let origin = Vec3::new(2.0, 3.0, 4.0);
        let target = Vec3::new(-1.0, 1.0, -5.0);
        for fov in [35.0, 45.0, 55.0, 60.0, 65.0, 70.0] {
            for aspect_ratio in [1.0, 4.0 / 3.0, 16.0 / 9.0] {
                let camera = Camera::new(origin, target, Vec3::Y, aspect_ratio, fov);
                assert_vec3_near(
                    camera.screen_to_ray(0.5, 0.5).direction().normalize(),
                    (target - origin).normalize(),
                );
            }
        }
    }
}
