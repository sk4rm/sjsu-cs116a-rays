use glam::{Mat4, Vec3};

use std::fmt::{self, Display};

#[derive(Copy, Clone, Default, Debug)]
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
        self.origin
    }

    pub fn direction(&self) -> Vec3 {
        self.direction
    }

    pub fn lerp(&self, t: f32) -> Vec3 {
        // f(t) = a + t * b
        self.origin + t * self.direction
    }

    #[allow(unused)]
    pub fn transform(&mut self, transformation: Mat4) {
        self.origin = transformation.transform_point3(self.origin);
        self.direction = transformation.transform_vector3(self.direction);
    }
}

impl Display for Ray {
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
    fn default_ray() {
        let ray = Ray::default();
        assert_eq!(ray.origin, Vec3::default());
        assert_eq!(ray.direction, Vec3::default());
    }

    #[test]
    fn new_ray() {
        let ray = Ray::new(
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

        assert_eq!(
            ray.origin,
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            }
        );

        assert_eq!(
            ray.direction,
            Vec3 {
                x: 4.,
                y: 5.,
                z: 6.,
            }
        );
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

    #[test]
    fn parametric_ray() {
        let ray = Ray::new(
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            },
            Vec3 {
                x: 1.,
                y: 1.,
                z: 1.,
            },
        );

        assert_eq!(
            ray.lerp(0.5),
            Vec3 {
                x: 1.5,
                y: 2.5,
                z: 3.5,
            }
        );
    }

    #[test]
    fn transform_ray() {
        let mut ray = Ray::new(
            Vec3 {
                x: 1.,
                y: 2.,
                z: 3.,
            },
            Vec3 {
                x: 0.,
                y: 0.,
                z: -1.,
            },
        );

        ray.transform(Mat4::from_translation(Vec3::new(10., 20., 30.)));

        assert_eq!(
            ray.origin,
            Vec3 {
                x: 11.,
                y: 22.,
                z: 33.,
            }
        );

        assert_eq!(
            ray.direction,
            Vec3 {
                x: 0.,
                y: 0.,
                z: -1.,
            }
        );

        ray.transform(Mat4::from_scale(Vec3::new(2., 2., 2.)));

        assert_eq!(
            ray.origin,
            Vec3 {
                x: 22.,
                y: 44.,
                z: 66.,
            }
        );

        assert_eq!(
            ray.direction,
            Vec3 {
                x: 0.,
                y: 0.,
                z: -2.,
            }
        );
    }

    #[test]
    fn rotate_ray_transforms_origin_and_direction() {
        let mut ray = Ray::new(
            Vec3 {
                x: 1.,
                y: 0.,
                z: 0.,
            },
            Vec3 {
                x: 0.,
                y: 1.,
                z: 0.,
            },
        );

        ray.transform(Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2));

        assert!((ray.origin.x - 0.).abs() < 1e-5);
        assert!((ray.origin.y - 1.).abs() < 1e-5);
        assert!((ray.origin.z - 0.).abs() < 1e-5);
        assert!((ray.direction.x + 1.).abs() < 1e-5);
        assert!((ray.direction.y - 0.).abs() < 1e-5);
        assert!((ray.direction.z - 0.).abs() < 1e-5);
    }
}
