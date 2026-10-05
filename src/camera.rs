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

        Ray::new(self.origin, direction)
    }
}
