use std::{collections::HashMap, f32::consts::PI};

use glam::{IVec3, Vec3, vec3};

use crate::{color::Color, dielectric::SODIUM_D_NM, ray::Ray, render::Scene, utils::Rng};

#[derive(Clone, Copy, Debug)]
pub struct Photon {
    pub position: Vec3,
    pub direction: Vec3,
    pub power: Color,
}

/// Acceleration structure for storing and querying photons.
#[derive(Default)]
pub struct PhotonGrid {
    /// Width, height, and depth of a cell.
    cell_size: f32,

    /// Maps cell ID to all photons in that cell.
    /// Uses a hashmap mainly for optimization,
    /// so we don't linear search a million times.
    cells: HashMap<IVec3, Vec<Photon>>,
}

impl PhotonGrid {
    pub fn new(cell_size: f32) -> Self {
        Self {
            cell_size,
            cells: HashMap::new(),
        }
    }

    /// Count of all photons in the grid.
    pub fn len(&self) -> usize {
        self.cells.values().map(Vec::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// Finds the nearest cell for a given point.
    fn cell(&self, point: Vec3) -> IVec3 {
        (point / self.cell_size).floor().as_ivec3()
    }

    pub fn insert(&mut self, photon: Photon) {
        let cell = self.cell(photon.position);
        self.cells.entry(cell).or_default().push(photon);
    }

    /// Gets all photons within a certain radius, which must be less
    /// than the grid's cell size. For optimization.
    pub fn within(&self, point: Vec3, radius: f32) -> impl Iterator<Item = &Photon> {
        debug_assert!(radius <= self.cell_size);

        let center = self.cell(point);
        let neighbor_cells = (-1..=1).flat_map(move |x| {
            (-1..=1).flat_map(move |y| (-1..=1).map(move |z| center + IVec3::new(x, y, z)))
        });

        neighbor_cells
            .filter_map(move |cell| self.cells.get(&cell))
            .flatten()
            .filter(move |photon| photon.position.distance_squared(point) < radius * radius)
    }
}

impl Scene {
    pub fn build_caustics(&mut self) {
        let mut grid = PhotonGrid::new(self.caustics_radius);
        let mut rng = Rng::new(0);

        for light in &self.lights {
            let power =
                (4.0 * PI * light.intensity / self.caustics_photon_count as f32) * light.color;

            for _ in 0..self.caustics_photon_count {
                // We can uniformly sample from a sphere by treating the sphere
                // as a cylinder, then sample uniformly using cylindrical coordinates.

                // Uniformly sample cylinder height = r cos theta. r = 1 because unit sphere.
                let cos_theta = 1.0 - 2.0 * rng.next_f32();
                let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

                // Uniformly sample cylinder angle.
                let phi = 2.0 * PI * rng.next_f32();

                let direction = vec3(sin_theta * phi.cos(), cos_theta, sin_theta * phi.sin());
                let ray = Ray::new(light.position, direction);

                if let Some(photon) = self.trace_photon(
                    ray,
                    power,
                    SODIUM_D_NM,
                    light.position,
                    false,
                    self.trace_depth,
                    &mut rng,
                ) {
                    grid.insert(photon);
                }
            }
        }

        self.caustics = grid;

        println!("stored {} photons.", self.caustics.len());
    }

    /// Trace a photon just like `trace_with_wavelength()`, but backwards (light to eye).
    pub fn trace_photon(
        &self,
        ray: Ray,
        power: Color,
        wavelength_nm: f32,
        light_position: Vec3,
        bent: bool,
        depth: u32,
        rng: &mut Rng,
    ) -> Option<Photon> {
        if depth == 0 {
            return None;
        }

        let hit = self.closest_hit(ray)?;

        let incident_direction = ray.direction().normalize();

        if rng.next_f32() >= hit.material.reflectivity {
            // Photon never reflected or refracted, which meant direct Lambertian lights
            // would have also lit the surface, so drop the photon to prevent double counting.
            if !bent {
                return None;
            }

            // Photon mapping already accounts for inverse square distance falloff,
            // and cosine angle falloff, but Lambertian shading doesn't do the former.
            // So, we have to undo the distance falloff to be consistent with `shade_local`.
            let power = light_position.distance_squared(hit.point) * power;

            return Some(Photon {
                position: hit.point,
                direction: incident_direction,
                power,
            });
        }

        let facing = incident_direction.dot(hit.normal) < 0.0;
        let facing_normal = if facing { hit.normal } else { -hit.normal };

        let reflected_ray = Ray::new(
            hit.point + Self::EPSILON * facing_normal,
            Self::reflect(incident_direction, facing_normal),
        );

        let Some(dielectric) = hit.material.dielectric else {
            // No refraction.
            return self.trace_photon(
                reflected_ray,
                power,
                wavelength_nm,
                light_position,
                true,
                depth - 1,
                rng,
            );
        };

        let (ior_src, ior_dst) = if facing {
            (Self::IOR_AIR, dielectric.ior_at(wavelength_nm))
        } else {
            (dielectric.ior_at(wavelength_nm), Self::IOR_AIR)
        };

        let ray = match Self::refract(incident_direction, facing_normal, ior_src / ior_dst) {
            Some(refracted_direction) => {
                let cos_air = if facing {
                    -incident_direction.dot(facing_normal)
                } else {
                    -refracted_direction.dot(facing_normal)
                };

                let reflectance = Self::schlick(cos_air, ior_src, ior_dst);

                // Instead of color mix, it gambas :P
                // AKA reflectance = chance to reflect.
                if rng.next_f32() < reflectance {
                    reflected_ray
                } else {
                    Ray::new(
                        hit.point - Self::EPSILON * facing_normal,
                        refracted_direction,
                    )
                }
            }
            None => reflected_ray, // Total internal reflection.
        };

        // Absorbed on the way through, like in `trace`.
        let power = if !facing {
            power * Self::transmittance(dielectric.absorption, hit.t)
        } else {
            power
        };

        self.trace_photon(
            ray,
            power,
            wavelength_nm,
            light_position,
            true,
            depth - 1,
            rng,
        )
    }

    pub(super) fn caustic_light(&self, point: Vec3, normal: Vec3) -> Color {
        if self.caustics.is_empty() {
            return Color::BLACK;
        }

        let radius = self.caustics_radius;

        let mut power = Color::BLACK;
        for photon in self.caustics.within(point, radius) {
            // Ignore backface hits.
            if photon.direction.dot(normal) < 0.0 {
                power += photon.power;
            }
        }

        // Power per area formula.
        (1.0 / (PI * radius * radius)) * power
    }
}
