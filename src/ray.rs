use glam::Vec3;

use std::fmt;

#[derive(Default)]
pub struct Ray {
    origin: Vec3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        Self {
            origin: origin,
            direction: direction,
        }
    }

    pub fn origin(&self) -> Vec3 {
        self.origin.clone()
    }

    pub fn direction(&self) -> Vec3 {
        self.direction.clone()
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
        let ray = Ray::default();
        assert!(ray.origin == Vec3::default());
        assert!(ray.direction == Vec3::default());
    }

    #[test]
    fn display_ray() {
        let ray = Ray::default();
        assert_eq!(
            format!("{}", ray),
            "{ origin: ".to_owned()
                + &ray.origin.to_string()
                + ", direction: "
                + &ray.direction.to_string()
                + " }"
        );
    }

    #[test]
    #[allow(unused)]
    fn get_ray_origin() {
        let mut ray = Ray::new(
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            },
            Vec3 {
                x: 4.,
                y: 5.,
                z: 6.,
            },
        );

        let origin = ray.origin();

        assert_eq!(
            origin,
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            }
        );

        ray.origin.x = 0.;

        assert_eq!(
            origin,
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            }
        );
    }

    #[test]
    #[allow(unused)]
    fn get_ray_direction() {
        let mut ray = Ray::new(
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            },
            Vec3 {
                x: 4.,
                y: 5.,
                z: 6.,
            },
        );

        let direction = ray.direction();

        assert_eq!(
            direction,
            Vec3 {
                x: 4.,
                y: 5.,
                z: 6.,
            }
        );

        ray.direction.x = 0.;

        assert_eq!(
            direction,
            Vec3 {
                x: 4.,
                y: 5.,
                z: 6.,
            }
        );
    }
}
