use glam::Vec3;

use std::fmt;

#[derive(Default)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new() -> Self {
        Self::default()
    }
}

impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{{ origin: {}, direction: {} }}",
            self.origin, self.direction
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_new_ray() {
        let ray = Ray::new();
        assert!(ray.origin == Vec3::default());
        assert!(ray.direction == Vec3::default());
    }
}
