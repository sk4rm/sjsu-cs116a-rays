//! A procedurally generated round brilliant cut gemstone.
//!
//! The stone is built from rings of vertices around the y axis:
//!
//! ```text
//!        T T T T          table ring         (8)   y = crown height
//!       M M M M M         crown mid ring     (8)
//!     G G G G G G G G     girdle top ring    (16)  y = 0
//!     H H H H H H H H     girdle bottom ring (16)  y = -girdle thickness
//!        P P P P          pavilion mid ring  (8)
//!           C             culet              (1)   the lowest point
//! ```
//!
//! The facets between the rings are flat-shaded triangles. A flat-shaded
//! triangle (a, b, c) gets its normal from (b - a) x (c - a), so every triangle
//! here lists its corners counter-clockwise as seen from outside the stone.
//! Angles grow counter-clockwise seen from above, which means that for someone
//! looking at the stone from the side, a larger angle is further to the right.

use glam::{Vec3, vec3};

use crate::shapes::{PolyMesh, Triangle};

/// The stone has eightfold symmetry: every facet type repeats 8 (or 16) times.
const SYMMETRY: usize = 8;

/// The girdle rings have two vertices per symmetry step.
const GIRDLE_COUNT: usize = 2 * SYMMETRY;

/// Angle between neighbouring girdle vertices. The other rings have half as
/// many vertices, so their neighbours are twice as far apart (45 degrees).
const GIRDLE_STEP_DEGREES: f32 = 360.0 / GIRDLE_COUNT as f32; // 22.5

/// The girdle diameter is 1, so its radius is one half.
const GIRDLE_RADIUS: f32 = 0.5;

// Where each ring starts in `PolyMesh::vertices`. The rings are pushed in
// this order by `BrilliantCut::vertices`.
const TABLE_START: usize = 0;
const CROWN_MID_START: usize = TABLE_START + SYMMETRY;
const GIRDLE_TOP_START: usize = CROWN_MID_START + SYMMETRY;
const GIRDLE_BOTTOM_START: usize = GIRDLE_TOP_START + GIRDLE_COUNT;
const PAVILION_MID_START: usize = GIRDLE_BOTTOM_START + GIRDLE_COUNT;
const CULET: usize = PAVILION_MID_START + SYMMETRY;

// Vertex index of the k-th vertex in each ring. The index wraps around, so
// "the vertex before k" can be written as k + 7 without going negative.

/// T_k: table corner at angle 45k degrees.
fn table(k: usize) -> usize {
    TABLE_START + k % SYMMETRY
}

/// M_k: crown mid vertex at angle 45k + 22.5 degrees.
fn crown_mid(k: usize) -> usize {
    CROWN_MID_START + k % SYMMETRY
}

/// G_j: girdle top vertex at angle 22.5j degrees.
fn girdle_top(j: usize) -> usize {
    GIRDLE_TOP_START + j % GIRDLE_COUNT
}

/// H_j: girdle bottom vertex at angle 22.5j degrees.
fn girdle_bottom(j: usize) -> usize {
    GIRDLE_BOTTOM_START + j % GIRDLE_COUNT
}

/// P_k: pavilion mid vertex at angle 45k + 22.5 degrees.
fn pavilion_mid(k: usize) -> usize {
    PAVILION_MID_START + k % SYMMETRY
}

/// A point at the given distance from the y axis and the given height.
/// The angle is measured from +z towards +x, so it grows counter-clockwise
/// when the stone is seen from above.
fn point_on_ring(radius: f32, angle_degrees: f32, y: f32) -> Vec3 {
    let angle = angle_degrees.to_radians();
    vec3(radius * angle.sin(), y, radius * angle.cos())
}

/// Pushes `count` evenly spaced vertices, the first one at `first_angle_degrees`.
fn push_ring(
    vertices: &mut Vec<Vec3>,
    count: usize,
    first_angle_degrees: f32,
    radius: f32,
    y: f32,
) {
    let step_degrees = 360.0 / count as f32;
    for i in 0..count {
        let angle_degrees = first_angle_degrees + step_degrees * i as f32;
        vertices.push(point_on_ring(radius, angle_degrees, y));
    }
}

/// A flat-shaded triangle. Corners must be counter-clockwise seen from outside.
fn push_triangle(triangles: &mut Vec<Triangle>, a: usize, b: usize, c: usize) {
    triangles.push(Triangle {
        vertices: [a, b, c],
        uvs: None,
        normals: None,
    });
}

/// A flat four-sided facet, split into two triangles along the diagonal a-c.
/// Corners must be counter-clockwise seen from outside.
fn push_quad(triangles: &mut Vec<Triangle>, a: usize, b: usize, c: usize, d: usize) {
    push_triangle(triangles, a, b, c);
    push_triangle(triangles, a, c, d);
}

/// Proportions of a round brilliant, in units where the girdle diameter is 1.
pub struct BrilliantCut {
    /// Width of the table (the flat top) as a fraction of the diameter.
    pub table_width: f32,
    /// Tilt of the eight kite-shaped crown facets, measured from horizontal.
    pub crown_angle_degrees: f32,
    /// Tilt of the eight pavilion main facets, measured from horizontal.
    pub pavilion_angle_degrees: f32,
    /// Height of the vertical band around the widest part of the stone.
    pub girdle_thickness: f32,
    /// How far the star facets reach from the table edge (0) to the girdle (1).
    /// Very small values lift the crown mid ring above the table, which makes
    /// the stone non-convex; with the default table that happens below ~0.17.
    pub star_length: f32,
    /// How far the lower girdle facets reach from the girdle (0) to the
    /// culet (1). Must stay below 1, or the pavilion kites shrink to nothing.
    pub lower_girdle_length: f32,
}

impl Default for BrilliantCut {
    /// The "ideal" proportions.
    fn default() -> Self {
        Self {
            table_width: 0.53,
            crown_angle_degrees: 34.5,
            pavilion_angle_degrees: 40.75,
            girdle_thickness: 0.025,
            star_length: 0.5,
            lower_girdle_length: 0.75,
        }
    }
}

impl BrilliantCut {
    /// Height of the table above the top of the girdle.
    pub fn crown_height(&self) -> f32 {
        (GIRDLE_RADIUS - self.table_radius()) * self.crown_slope()
    }

    /// Distance from the bottom of the girdle down to the culet.
    pub fn pavilion_depth(&self) -> f32 {
        GIRDLE_RADIUS * self.pavilion_slope()
    }

    /// Builds the stone: 57 vertices and 110 flat-shaded triangles.
    /// The top of the girdle is at y = 0 and the stone's axis is the y axis.
    pub fn mesh(&self) -> PolyMesh {
        let mut mesh = PolyMesh {
            vertices: self.vertices(),
            triangles: Self::triangles(),
            ..PolyMesh::default()
        };
        mesh.update_bounding_sphere();
        mesh
    }

    fn table_radius(&self) -> f32 {
        self.table_width / 2.0
    }

    /// Height gained per unit moved towards the axis on a crown kite facet.
    fn crown_slope(&self) -> f32 {
        self.crown_angle_degrees.to_radians().tan()
    }

    /// Depth gained per unit moved towards the axis on a pavilion main facet.
    fn pavilion_slope(&self) -> f32 {
        self.pavilion_angle_degrees.to_radians().tan()
    }

    fn vertices(&self) -> Vec<Vec3> {
        // The mid rings sit half a step (22.5 degrees) away from the kite
        // they belong to. Seen along the kite's own radial direction, a mid
        // vertex at radius r is therefore only r * cos(22.5 degrees) far out.
        let half_step_cos = GIRDLE_STEP_DEGREES.to_radians().cos();

        // Crown mid ring. Its radius is chosen by star_length, between the
        // middle of a table edge and the girdle.
        let table_edge_midpoint_radius = self.table_radius() * half_step_cos;
        let crown_mid_radius = table_edge_midpoint_radius
            + (GIRDLE_RADIUS - table_edge_midpoint_radius) * self.star_length;
        // Its height is not free: the vertex must lie in the plane of the
        // kite facet, which drops from the table to y = 0 at the girdle.
        let crown_mid_y = (GIRDLE_RADIUS - crown_mid_radius * half_step_cos) * self.crown_slope();

        // Pavilion mid ring, the same idea upside down.
        let girdle_bottom_y = -self.girdle_thickness;
        let pavilion_mid_radius = GIRDLE_RADIUS * (1.0 - self.lower_girdle_length);
        let pavilion_mid_y = girdle_bottom_y
            - (GIRDLE_RADIUS - pavilion_mid_radius * half_step_cos) * self.pavilion_slope();

        let culet_y = girdle_bottom_y - self.pavilion_depth();

        // The order here must match the *_START constants at the top.
        let mut vertices = Vec::new();
        push_ring(
            &mut vertices,
            SYMMETRY,
            0.0,
            self.table_radius(),
            self.crown_height(),
        );
        push_ring(
            &mut vertices,
            SYMMETRY,
            GIRDLE_STEP_DEGREES,
            crown_mid_radius,
            crown_mid_y,
        );
        push_ring(&mut vertices, GIRDLE_COUNT, 0.0, GIRDLE_RADIUS, 0.0);
        push_ring(
            &mut vertices,
            GIRDLE_COUNT,
            0.0,
            GIRDLE_RADIUS,
            girdle_bottom_y,
        );
        push_ring(
            &mut vertices,
            SYMMETRY,
            GIRDLE_STEP_DEGREES,
            pavilion_mid_radius,
            pavilion_mid_y,
        );
        vertices.push(vec3(0.0, culet_y, 0.0));
        vertices
    }

    /// The facets only depend on how the rings are connected, not on the
    /// proportions, so this needs no `self`.
    ///
    /// The comments describe each facet as seen from outside, standing
    /// upright: "left" is the smaller angle and "right" the larger one.
    fn triangles() -> Vec<Triangle> {
        let mut triangles = Vec::new();

        // Table: an octagon, cut into a fan of 6 triangles around T_0.
        for k in 1..SYMMETRY - 1 {
            push_triangle(&mut triangles, table(0), table(k), table(k + 1));
        }

        // Star facets: a table edge on top and a crown mid vertex below it.
        for k in 0..SYMMETRY {
            push_triangle(&mut triangles, crown_mid(k), table(k + 1), table(k));
        }

        // Kite (bezel) facets: top, left, bottom, right.
        for k in 0..SYMMETRY {
            push_quad(
                &mut triangles,
                table(k),
                crown_mid(k + SYMMETRY - 1),
                girdle_top(2 * k),
                crown_mid(k),
            );
        }

        // Upper girdle facets: two per crown mid vertex, which sits directly
        // above girdle vertex 2k + 1.
        for k in 0..SYMMETRY {
            let below = 2 * k + 1;
            push_triangle(
                &mut triangles,
                crown_mid(k),
                girdle_top(below - 1),
                girdle_top(below),
            );
            push_triangle(
                &mut triangles,
                crown_mid(k),
                girdle_top(below),
                girdle_top(below + 1),
            );
        }

        // Girdle band: top left, bottom left, bottom right, top right.
        for j in 0..GIRDLE_COUNT {
            push_quad(
                &mut triangles,
                girdle_top(j),
                girdle_bottom(j),
                girdle_bottom(j + 1),
                girdle_top(j + 1),
            );
        }

        // Lower girdle facets: the upper girdle facets mirrored, so the
        // corners go round the other way.
        for k in 0..SYMMETRY {
            let above = 2 * k + 1;
            push_triangle(
                &mut triangles,
                pavilion_mid(k),
                girdle_bottom(above),
                girdle_bottom(above - 1),
            );
            push_triangle(
                &mut triangles,
                pavilion_mid(k),
                girdle_bottom(above + 1),
                girdle_bottom(above),
            );
        }

        // Pavilion main facets, also kites: top, left, bottom, right.
        for k in 0..SYMMETRY {
            push_quad(
                &mut triangles,
                girdle_bottom(2 * k),
                pavilion_mid(k + SYMMETRY - 1),
                CULET,
                pavilion_mid(k),
            );
        }

        triangles
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ray::Ray, shapes::Shape};

    /// The three corner positions of a triangle given by vertex indices.
    fn corners(mesh: &PolyMesh, indices: [usize; 3]) -> [Vec3; 3] {
        let [i, j, k] = indices;
        [mesh.vertices[i], mesh.vertices[j], mesh.vertices[k]]
    }

    /// The flat-shading normal, computed the same way the renderer does.
    fn face_normal(mesh: &PolyMesh, indices: [usize; 3]) -> Vec3 {
        let [a, b, c] = corners(mesh, indices);
        (b - a).cross(c - a).normalize()
    }

    fn centroid(mesh: &PolyMesh, indices: [usize; 3]) -> Vec3 {
        let [a, b, c] = corners(mesh, indices);
        (a + b + c) / 3.0
    }

    fn angle_between_degrees(a: Vec3, b: Vec3) -> f32 {
        a.angle_between(b).to_degrees()
    }

    #[test]
    fn default_proportions_give_the_ideal_crown_height_and_pavilion_depth() {
        let cut = BrilliantCut::default();

        assert!((cut.crown_height() - 0.162).abs() < 0.001);
        assert!((cut.pavilion_depth() - 0.431).abs() < 0.001);
    }

    #[test]
    fn mesh_has_57_vertices_and_110_flat_shaded_triangles() {
        let mesh = BrilliantCut::default().mesh();

        assert_eq!(mesh.vertices.len(), 57);
        assert_eq!(mesh.triangles.len(), 110);

        // Flat shading: no vertex normals stored, none referenced.
        assert!(mesh.normals.is_empty());
        for triangle in &mesh.triangles {
            assert!(triangle.normals.is_none());
        }
    }

    #[test]
    fn every_triangle_has_a_finite_normal_that_faces_outward() {
        let mesh = BrilliantCut::default().mesh();
        let centre = mesh.position();

        for triangle in &mesh.triangles {
            let normal = face_normal(&mesh, triangle.vertices);
            // A zero-area triangle would give a NaN normal.
            assert!(normal.is_finite(), "{triangle:?} has no area");

            let outward = centroid(&mesh, triangle.vertices) - centre;
            assert!(normal.dot(outward) > 0.0, "{triangle:?} faces inward");
        }
    }

    #[test]
    fn stone_is_convex() {
        let mesh = BrilliantCut::default().mesh();

        // Convex means: no vertex pokes out in front of any facet's plane.
        for triangle in &mesh.triangles {
            let normal = face_normal(&mesh, triangle.vertices);
            let point_on_plane = mesh.vertices[triangle.vertices[0]];

            for vertex in &mesh.vertices {
                let height_above_plane = normal.dot(*vertex - point_on_plane);
                assert!(
                    height_above_plane < 1e-5,
                    "{vertex} is in front of {triangle:?}"
                );
            }
        }
    }

    #[test]
    fn crown_kites_are_planar_and_tilted_by_the_crown_angle() {
        let cut = BrilliantCut::default();
        let mesh = cut.mesh();

        for k in 0..SYMMETRY {
            let top = table(k);
            let left = crown_mid(k + SYMMETRY - 1);
            let bottom = girdle_top(2 * k);
            let right = crown_mid(k);

            // Planar: both halves of the kite point the same way.
            let left_half = face_normal(&mesh, [top, left, bottom]);
            let right_half = face_normal(&mesh, [top, bottom, right]);
            assert!(left_half.distance(right_half) < 1e-5);

            // A facet tilted by some angle from horizontal has a normal
            // tilted by the same angle from straight up.
            let tilt = angle_between_degrees(left_half, Vec3::Y);
            assert!((tilt - cut.crown_angle_degrees).abs() < 0.01);
        }
    }

    #[test]
    fn pavilion_kites_are_planar_and_tilted_by_the_pavilion_angle() {
        let cut = BrilliantCut::default();
        let mesh = cut.mesh();

        for k in 0..SYMMETRY {
            let top = girdle_bottom(2 * k);
            let left = pavilion_mid(k + SYMMETRY - 1);
            let bottom = CULET;
            let right = pavilion_mid(k);

            let left_half = face_normal(&mesh, [top, left, bottom]);
            let right_half = face_normal(&mesh, [top, bottom, right]);
            assert!(left_half.distance(right_half) < 1e-5);

            // The pavilion faces down, so measure from straight down.
            let tilt = angle_between_degrees(left_half, Vec3::NEG_Y);
            assert!((tilt - cut.pavilion_angle_degrees).abs() < 0.01);
        }
    }

    #[test]
    fn girdle_diameter_is_one() {
        let mesh = BrilliantCut::default().mesh();

        let mut widest_radius: f32 = 0.0;
        for vertex in &mesh.vertices {
            let distance_from_axis = vec3(vertex.x, 0.0, vertex.z).length();
            widest_radius = widest_radius.max(distance_from_axis);
        }

        assert!((widest_radius - 0.5).abs() < 1e-6);
    }

    #[test]
    fn ray_fired_straight_down_hits_the_table() {
        let cut = BrilliantCut::default();
        let mesh = cut.mesh();

        // Start a hair off the axis: the axis itself runs exactly along an
        // edge shared by two table triangles, and a ray on an edge can slip
        // between them because of rounding.
        let start_height = 2.0;
        let ray = Ray::new(vec3(0.01, start_height, 0.02), Vec3::NEG_Y);

        let hit = mesh.hit(ray, 0.0, f32::INFINITY).expect("ray misses");

        assert!((hit.t - (start_height - cut.crown_height())).abs() < 1e-5);
        assert!(hit.normal.distance(Vec3::Y) < 1e-5);
    }

    #[test]
    fn shallower_pavilion_angle_gives_a_shallower_stone() {
        let ideal = BrilliantCut::default();
        let shallow = BrilliantCut {
            pavilion_angle_degrees: 30.0,
            ..BrilliantCut::default()
        };

        assert!(shallow.pavilion_depth() < ideal.pavilion_depth());

        // The culet moves up by exactly the difference in depth.
        let ideal_culet = ideal.mesh().vertices[CULET];
        let shallow_culet = shallow.mesh().vertices[CULET];
        assert!(
            (shallow_culet.y - (-shallow.girdle_thickness - shallow.pavilion_depth())).abs() < 1e-6
        );
        assert!(shallow_culet.y > ideal_culet.y);
    }
}
