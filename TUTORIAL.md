# Building the gemstone renderer, step by step

This walks through the `ff` branch in the order it was built, starting from `stage-four`. Each part says what the renderer cannot do yet, adds the smallest thing that fixes it, shows the code as it stood at that commit, and ends with a test and a render that prove it works.

To follow along, check out each commit in turn and read its diff next to the matching part:

```bash
git log --oneline --reverse stage-four..ff
```

| Part | Commit | You end with |
| --- | --- | --- |
| 0 | (inside `8a4caa2`) | One program that can render any named scene |
| 1 | `8a4caa2` | Rays that bounce: a mirror sphere |
| 2 | `0f09fb0` | Materials that can be transparent, hits that know their side |
| 3 | `927c7d0` | A glass sphere |
| 4 | `057a9b2` | Coloured glass |
| 5 | `ee2887b` | A brilliant-cut stone made from code |
| 6a | `5bfed0d` | Something bright to reflect, and shadows that let light through |
| 6b | `cadb18d` | All CPU cores, smooth edges, fewer wasted triangle tests |
| 6c | `0d7a423` | Three refractive gems |
| 7 | `f29e2ae` | Dispersion |
| 8 | `ede316e`, `e099578`, `e6098b7` | A bug fix, final images, measurement |

Always render with `--release`.

---

## Where `stage-four` leaves you

`Scene::render` loops over the pixels. For each one it builds a camera ray, finds the nearest shape, and calls `shade_pixel` once. That function adds ambient, diffuse and specular light from the point lights and checks for shadows.

The whole design assumes one ray per pixel. Nothing can call "what colour does *this other* ray see?", and that question is all a mirror or a piece of glass ever asks. Almost everything below follows from turning that one-shot loop into a function that can call itself.

## Part 0: one program, many scenes

Every step ends in a checkpoint render, and the last step needs several renders from the same code. Replacing `main` each time, as the earlier stages did, will not work here.

So the body of `main` moves, unchanged, into a function in a new `src/scenes.rs`:

```rust
/// Stage four: the Earth with a starfield, the moon and a chicken.
pub fn earth() -> Result<(Scene, Film), Box<dyn Error>> {
    // ...exactly what main used to do, up to building the scene...
    Ok((scene, Film::new(1024, 768)))
}
```

and `main` becomes a lookup:

```rust
let name = std::env::args().nth(1).unwrap_or("earth".to_owned());

let (scene, mut film) = match name.as_str() {
    "earth" => scenes::earth()?,
    "mirror" => scenes::mirror_sphere(),
    _ => return Err(format!("unknown scene '{name}'...").into()),
};

scene.render(&mut film);
film.save_to_image(&format!("renders/{name}.png"))?;
```

Each later part adds one function to `scenes.rs` and one line to the `match`. A bare `cargo run` still renders the Earth.

---

## Part 1: rays that bounce

**Goal:** a mirror sphere. A mirror has no colour of its own. Its colour is whatever a second ray, leaving the surface in the reflected direction, sees.

### Split `render` into three functions

First, pull the "find the nearest shape" loop out so that any ray can use it:

```rust
fn closest_hit(&self, ray: Ray, t_min: f32, t_max: f32) -> Option<Hit<'_>> {
    let mut closest_t = t_max;
    let mut closest_hit = None;

    for shape in &self.shapes {
        if let Some(hit) = shape.hit(ray, t_min, closest_t) {
            closest_t = hit.t;
            closest_hit = Some(hit);
        }
    }

    closest_hit
}
```

This is the loop that was already inside `render`. Passing `closest_t` as the upper bound is what makes it find the nearest hit: a shape further away than the best so far reports no hit at all.

Then write the function that will call itself:

```rust
fn trace(&self, ray: Ray, depth: u32) -> Color {
    if depth >= Self::MAX_DEPTH {
        return self.background;
    }

    // Only camera rays are clipped. A bounced ray already starts just off a surface.
    let (t_min, t_max) = if depth == 0 {
        (self.camera.near_clip, self.camera.far_clip)
    } else {
        (0.0, f32::INFINITY)
    };

    let Some(hit) = self.closest_hit(ray, t_min, t_max) else {
        return self.background;
    };

    let local = self.shade_local(&hit, ray);

    let reflectivity = hit.material.reflectivity;
    if reflectivity == 0.0 {
        return local;
    }

    let reflected = Ray::new(
        hit.point + Self::SHADOW_ACNE_EPSILON * hit.normal,
        reflect(ray.direction(), hit.normal),
    );
    (1.0 - reflectivity) * local + reflectivity * self.trace(reflected, depth + 1)
}
```

Read it top to bottom as a story about one ray:

1. If this ray is the product of too many bounces, give up. Two mirrors facing each other would otherwise recurse forever. `MAX_DEPTH` starts at 5.
2. Find what the ray hits. Nothing means background.
3. Shade the hit the way `stage-four` did. That is `shade_local`, the old `shade_pixel`.
4. If the material is reflective, spawn a second ray and blend what it sees with the local colour.

`render` shrinks to a call: `film.set_pixel_color(x, y, self.trace(ray, 0))`.

### The reflected direction

The lecture formula goes in a new file, `src/optics.rs`, as a plain function:

```rust
/// Mirror reflection: r = d - 2 (d . n) n.
pub fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}
```

Everything in `optics.rs` follows two conventions, stated once at the top of the file: `d` is the unit direction the light travels in, and `n` is the unit normal on the side the ray arrives from. Keeping the math in its own file means it can be tested with three lines and no scene.

### Three things that break once rays bounce

**The view direction.** `shade_pixel` computed it as `camera.origin() - hit.point`. That is only right if the ray came from the camera. For a ray that came off a mirror, "towards the viewer" means towards the mirror. So `shade_local` takes the ray and uses:

```rust
let view_direction = -ray.direction();
```

**Unnormalized directions.** `Camera::screen_to_ray` returned a direction of whatever length the viewport geometry gave. Nothing cared until now. From here on Snell's law, Schlick's formula and absorption all assume a unit direction, and a hit's `t` only equals a distance when the direction has length 1. One line in `camera.rs`:

```rust
Ray::new(self.origin, direction.normalize())
```

Two existing camera tests compared against unnormalized vectors, so their expected values gain `.normalize()`.

**Where a bounced ray starts.** If the reflected ray starts exactly at the hit point, rounding can put it a hair *inside* the surface and it immediately hits the surface it is leaving. This is the same problem as shadow acne, with the same fix: start a small step along the normal. That is why the code reuses `SHADOW_ACNE_EPSILON`.

### The material

`Material` needs a way to say "I am a mirror". It gets one field, and `Default` so that constructors only name what they care about:

```rust
#[derive(Clone, Debug, Default)]
pub struct Material {
    // ...existing fields...
    pub reflectivity: f32,
}

pub fn mirror() -> Material {
    Material {
        reflectivity: 1.0,
        ..Default::default()
    }
}
```

`Color` gets `#[derive(Default)]` too, which is black.

### Proving it

The render tests in `render.rs` share one trick. The scene has no lights and `ambient = 1.0`, so every surface returns exactly its diffuse colour and the expected value of a test is obvious:

```rust
#[test]
fn a_mirror_shows_what_is_behind_the_camera() {
    let mut scene = unlit_scene();
    scene.add_shape(Plane {
        point: vec3(0.0, 0.0, -5.0),
        normal: Vec3::Z,
        material: mirror(),
    });
    scene.add_shape(sphere_at(vec3(0.0, 0.0, 5.0), simple_diffuse(RED)));

    assert_color(color_along(&scene, ray_forward()), RED);
}
```

The camera looks down -Z at a mirror. The red sphere is behind the camera at +Z. The only way to see red is for a second ray to go and find it.

`two_facing_mirrors_stop_at_max_depth_and_return_the_background` is the test for step 1 of the story.

```bash
cargo run --release -- mirror
```

![Mirror sphere](renders/mirror.png)

---

## Part 2: transparent materials, and which side was hit

**Goal:** no visible change. This part only prepares two pieces of information that refraction cannot work without.

### What a transparent material needs to know

Three numbers, which only make sense together, so they go in their own struct:

```rust
pub struct Dielectric {
    /// Index of refraction at 589.3 nm (yellow sodium light).
    pub ior: f32,
    /// The index at 430.8 nm minus the index at 686.7 nm. Used in part 7.
    pub dispersion: f32,
    /// Absorption coefficient per unit length, per colour channel. Used in part 4.
    pub absorption: Color,
}
```

`Material` holds it as `pub dielectric: Option<Dielectric>`. `None` is opaque. An `Option` means there is no way to build an opaque material that has an index of refraction, and the renderer can write `match &hit.material.dielectric` and get the numbers and the yes-or-no answer at once.

### Entering or leaving?

Snell's law needs the index on the side the ray comes from and the index on the side it goes to. So at every hit the renderer must know whether the ray is going into the stone or coming out. The shapes report an outward normal, and the test is one dot product: a ray going in travels *against* the outward normal.

`Hit` gets a field and a method:

```rust
pub fn facing(self, ray: Ray) -> Self {
    let front_face = ray.direction().dot(self.normal) < 0.0;
    let normal = if front_face {
        self.normal
    } else {
        -self.normal
    };

    Self {
        front_face,
        normal,
        ..self
    }
}
```

After `facing`, two things are always true: `normal` points against the incoming ray, and `front_face` says whether that was the outside. `closest_hit` applies it to whatever it returns:

```rust
closest_hit.map(|hit| hit.facing(ray))
```

That is the only call. Every later function can rely on an oriented normal without checking.

Adding a field to `Hit` means the three shapes must write something for it in their literals. They write `front_face: true`, and the doc comment on the field explains that it is a placeholder until `facing` runs.

This all rests on mesh normals pointing outward, which for a flat-shaded mesh comes from the order of each triangle's corners. Part 5 has to get that right.

### Proving it

```rust
#[test]
fn a_ray_leaving_a_sphere_hits_its_back_face_and_the_normal_is_flipped() {
    let sphere = unit_sphere();
    let from_the_centre = Ray::new(Vec3::ZERO, -Vec3::Z);

    let hit = sphere
        .hit(from_the_centre, 0.0, f32::INFINITY)
        .unwrap()
        .facing(from_the_centre);

    assert!(!hit.front_face);
    assert_eq!(hit.normal, Vec3::Z); // Inward now, still against the ray.
}
```

And the mirror render from part 1 comes out byte-for-byte identical.

---

## Part 3: glass

**Goal:** a glass sphere. At a transparent surface some light reflects and some passes through, bending as it goes. So one ray becomes two, and their colours are blended.

### Bending: Snell's law

```rust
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
```

`eta` is the index of the side the ray comes from divided by the index of the side it enters.

The return type is the important design choice. When light inside a dense material meets the surface at a shallow enough angle, none of it gets out. That is total internal reflection, and it is why a brilliant cut sparkles: light that enters through the top bounces off the bottom facets and comes back up. Returning `Option` forces every caller to decide what to do in that case, and makes it impossible to take the square root of a negative number.

### How much reflects: Schlick

```rust
pub fn schlick(cos_theta: f32, n1: f32, n2: f32) -> f32 {
    let r0 = ((n1 - n2) / (n1 + n2)).powi(2);
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}
```

`r0` is the reflectance looking straight at the surface: 4% for glass, 17% for diamond. The second term raises it towards 100% as the view becomes more grazing.

### Putting them together

`trace` now has two kinds of surface to deal with, so it hands off:

```rust
match &hit.material.dielectric {
    Some(dielectric) => self.shade_dielectric(&hit, dielectric, ray, depth, weight),
    None => self.shade_opaque(&hit, ray, depth, weight),
}
```

`shade_opaque` is the local-plus-mirror code from part 1, moved into its own function. `shade_dielectric` is new:

```rust
let d = ray.direction();
let n = hit.normal; // Points against the ray, see `Hit::facing`.

// n1 is the index on the side the ray comes from, n2 on the side it goes into.
const AIR: f32 = 1.0;
let (n1, n2) = if hit.front_face {
    (AIR, dielectric.ior)
} else {
    (dielectric.ior, AIR)
};

// The reflected ray stays on the near side of the surface, so it starts a little
// above it. The refracted ray crosses, so it starts a little below.
let reflected = Ray::new(hit.point + Self::SHADOW_ACNE_EPSILON * n, reflect(d, n));
let Some(refracted_direction) = refract(d, n, n1 / n2) else {
    // Total internal reflection: nothing crosses, so the reflection keeps all the
    // energy. This is what bounces light around inside a gem.
    return self.trace(reflected, depth + 1, weight);
};
let refracted = Ray::new(
    hit.point - Self::SHADOW_ACNE_EPSILON * n,
    refracted_direction,
);

// Schlick wants the angle on the side with the lower index, which is the air side.
let cos_in_air = if hit.front_face {
    -d.dot(n)
} else {
    -refracted_direction.dot(n)
};
let reflectance = schlick(cos_in_air, n1, n2);
let transmittance = 1.0 - reflectance;

reflectance * self.trace(reflected, depth + 1, weight * reflectance)
    + transmittance * self.trace(refracted, depth + 1, weight * transmittance)
```

Four places where a sign or a choice is easy to get wrong:

- **Which index is which.** This is the only use of `front_face` here. Entering is 1 / ior, leaving is ior / 1.
- **The two ray origins.** Plus epsilon for the ray that stays, minus epsilon for the ray that crosses. With the wrong sign the refracted ray hits the facet it just passed through and the stone fills with speckles.
- **Schlick's cosine.** The formula wants the angle measured in the less dense medium. Going in, that is the incoming angle. Coming out, it is the angle *after* bending. Using the incoming angle on the way out gives too little reflection near the critical angle.
- **Total internal reflection.** The reflected ray keeps the whole `weight`. No energy is lost.

### Keeping the cost down

Two rays per hit, each of which can spawn two more, is up to 2^depth rays for one pixel. Most of them carry almost nothing: a ray that has been through three 4% reflections contributes 0.0064% of the pixel.

So `trace` takes a third argument, `weight`: the fraction of this ray's colour that will survive back to the pixel. Each branch multiplies it by its share, and the first line of `trace` becomes:

```rust
if depth >= Self::MAX_DEPTH || weight < Self::MIN_WEIGHT {
    return self.background;
}
```

with `MIN_WEIGHT` at 0.01.

### Proving it

The unit tests are the four the build guide lists, written as small physics facts:

```rust
#[test]
fn refract_bends_45_degrees_to_about_28_degrees_entering_glass() {
    let refracted = refract(incoming_at(45.0), Vec3::Y, AIR / GLASS).unwrap();
    assert!((angle_below_floor(refracted) - 28.13).abs() < 0.01);
}

#[test]
fn refract_returns_none_leaving_diamond_at_30_degrees() {
    // Diamond's critical angle is asin(1 / 2.417), about 24.4 degrees.
    assert!(refract(incoming_at(24.0), Vec3::Y, DIAMOND / AIR).is_some());
    assert!(refract(incoming_at(30.0), Vec3::Y, DIAMOND / AIR).is_none());
}
```

For the whole pipeline there is `a_glass_sphere_shows_the_scene_behind_it_upside_down`. A red floor lies far *below* the sphere. A ray aimed through the sphere's top half sees red; a ray through the bottom half does not. A ball lens flips the image, and only correct refraction does that.

```bash
cargo run --release -- glass
```

![Glass sphere](renders/glass.png)

Through the glass, the pale sphere and the blue sphere have swapped sides.

---

## Part 4: coloured glass

**Goal:** a blue sphere that is darker where it is thicker.

A sapphire is not blue the way paint is blue. Its surface has no colour. Light is absorbed a little with every bit of distance it travels inside, and red is absorbed faster than blue. The Beer-Lambert law says how much survives a distance d:

```rust
pub fn transmittance(absorption: Color, distance: f32) -> Color {
    absorption.map(|sigma| (-sigma * distance).exp())
}
```

`Color::map` is a new three-line helper that applies a function to each channel.

### Where the distance comes from

The renderer already has it. When a ray inside a stone reaches the far wall, that hit's `t` is the distance since the ray was created, and the ray was created at the previous wall. So the hit that ends an inside stretch is exactly a dielectric hit with `front_face == false`. The change in `trace` is small:

```rust
Some(dielectric) => {
    let color = self.shade_dielectric(&hit, dielectric, ray, depth, weight);
    if hit.front_face {
        color
    } else {
        // Hitting the back face means the ray has just travelled `hit.t`
        // through the material, which absorbed some of the light on the way.
        transmittance(dielectric.absorption, hit.t) * color
    }
}
```

Total internal reflection needs no extra code. A ray that bounces five times inside a stone ends five inside stretches, and each multiplies in its own transmittance. Long internal paths come out more saturated, as they do in real stones.

This works only because part 1 made directions unit length. With an unnormalized direction, `hit.t` would not be a distance.

### Choosing the coefficient

Absorption coefficients are not intuitive, so there is an inverse: say what colour white light should become after crossing a given thickness, and get the coefficient.

```rust
pub fn absorption_for(color: Color, thickness: f32) -> Color {
    color.map(|c| -c.ln() / thickness)
}
```

### Proving it

```rust
#[test]
fn absorption_for_gives_the_target_colour_at_the_reference_thickness() {
    let absorption = absorption_for(SAPPHIRE_BLUE, 2.0);
    assert_color(transmittance(absorption, 2.0), SAPPHIRE_BLUE);
}

#[test]
fn twice_the_thickness_squares_the_transmittance() {
    let absorption = absorption_for(SAPPHIRE_BLUE, 1.0);
    assert_color(transmittance(absorption, 2.0), SAPPHIRE_BLUE * SAPPHIRE_BLUE);
}
```

The render tests use a sphere with the index of air, so it tints without bending, and look at a white wall through it. One checks the centre comes out the target colour, another that the edge is paler.

One thing went slightly wrong. The centre came out 0.0002 off the target. The ray inside starts an epsilon below the surface, so its path is a little short. The render tests' tolerance was loosened to 1e-3 with a comment saying why.

```bash
cargo run --release -- tinted
```

![Tinted sphere](renders/tinted.png)

---

## Part 5: a brilliant cut from code

**Goal:** a round brilliant as a `PolyMesh`, generated from its proportions.

A cut stone is nothing but flat facets, and `PolyMesh` already flat-shades any triangle that has no vertex normals. So the generator only needs to produce vertices and triangles, in a new file `src/shapes/gem.rs`.

### Rings

Work in units where the stone is 1 across. From the top down, the vertices sit on six rings around the vertical axis:

```text
       T T T T          table ring         (8)   y = crown height
      M M M M M         crown mid ring     (8)
    G G G G G G G G     girdle top ring    (16)  y = 0
    H H H H H H H H     girdle bottom ring (16)  y = -girdle thickness
       P P P P          pavilion mid ring  (8)
          C             culet              (1)   the lowest point
```

One helper places a point on a ring, another pushes a whole ring:

```rust
fn point_on_ring(radius: f32, angle_degrees: f32, y: f32) -> Vec3 {
    let angle = angle_degrees.to_radians();
    vec3(radius * angle.sin(), y, radius * angle.cos())
}
```

The eight-vertex rings alternate: table corners at 0, 45, 90... degrees, crown mid vertices at 22.5, 67.5... That offset is what makes kites and triangles and not a stack of rectangles.

### The one piece of real math

The crown has eight kite-shaped facets. A kite has four corners: a table corner on top, a girdle vertex at the bottom, and a crown mid vertex on each side. It is stored as two triangles. If the four corners are not in one plane, the two triangles get different normals and a crease shows across the facet.

The kite's plane is fixed by the cut: it passes through the table corner and the girdle vertex, tilted by the crown angle. Looking along the kite's own radial direction, a point at horizontal distance x from the axis is at height

```text
y = (0.5 - x) * tan(crown angle)
```

A crown mid vertex is 22.5 degrees to one side of that direction. At radius r, it is only `r * cos(22.5 deg)` far out *along* it. So its height is not a free choice:

```rust
let half_step_cos = GIRDLE_STEP_DEGREES.to_radians().cos();

let crown_mid_y = (GIRDLE_RADIUS - crown_mid_radius * half_step_cos) * self.crown_slope();
```

The radius is the free parameter, exposed as `star_length`. The pavilion mid ring is the same calculation upside down, with `lower_girdle_length`.

### Facets

With the rings in place, a facet is a list of vertex indices. Small functions turn "the k-th vertex of this ring" into an index and wrap around, so the last facet can refer to "the next vertex" without a special case:

```rust
fn table(k: usize) -> usize {
    TABLE_START + k % SYMMETRY
}
```

and the facets read almost like the gemmological description:

```rust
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
```

### Winding

Part 2 depends on every normal pointing outward, and a flat-shaded triangle (a, b, c) gets its normal from (b - a) x (c - a). So the corners must go counter-clockwise as seen from outside.

Angles here are measured from +z towards +x, which makes them grow counter-clockwise seen from above. Standing outside and looking at the stone, a larger angle is further to the right. Every facet can then be listed in the same order (top, left, bottom, right) and comes out correctly wound with no fix-up pass.

### Proving it

A convex shape makes geometry easy to test. If the normal of a triangle points away from the centre, it points outward:

```rust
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
```

`stone_is_convex` checks that no vertex pokes out in front of any facet's plane. `crown_kites_are_planar_and_tilted_by_the_crown_angle` checks that the two halves of each kite share a normal and that the normal is 34.5 degrees from vertical, which confirms the math above.

Two things came up:

- A ray fired exactly down the axis lands on an edge shared by two table triangles and can miss both. The test fires slightly off the axis. In a render the same thing appears as dark pinholes along facet edges.
- A `star_length` under about 0.17 lifts the crown mid ring above the table, and the stone is no longer convex. A `lower_girdle_length` of 1.0 shrinks the pavilion kites to nothing. Both limits are written on the fields. Neither is checked in code.

```bash
cargo run --release -- opaque
```

![Matte stones](renders/opaque.png)

This matte render is the "before" image.

---

## Part 6: making it look like a gem

Parts 1 to 5 are the whole technique. Put a dielectric material on that mesh now and the result is disappointing: dark glass with black blobs for shadows, rendered slowly, with jagged edges. Part 6 fixes each of those in turn.

### 6a: something to reflect, and shadows that let light through

**Sparkle is facets mirroring bright things.** A point light has no size, so no reflected ray ever hits one. The stones need bright *shapes* around them. `Material` gets an `emission` colour, which `shade_opaque` adds to the local shading:

```rust
let local = hit.material.emission + self.shade_local(hit, ray);
```

An emission of 12 is not a mistake. A facet reflecting 5% of a panel that bright still returns 0.6.

The panels are only seen directly and in reflections. They do not light the floor; the point lights still do that.

**Empty surroundings should not be one flat colour**, or every facet facing nothing reflects the same value. `Scene` gets an optional second background colour and blends by how far up the ray points:

```rust
fn background_seen_by(&self, ray: Ray) -> Color {
    let Some(top) = self.background_top else {
        return self.background;
    };

    // 0 for a ray pointing straight down, 1 for a ray pointing straight up.
    let height = 0.5 * (ray.direction().y + 1.0);
    (1.0 - height) * self.background + height * top
}
```

**Shadows.** The old shadow test asked "is anything in the way?", so a clear diamond cast the same black shadow as a rock. The honest answer is caustics, which is a different project. The approximation here: let the shadow ray carry on through transparent shapes and dim it.

```rust
fn light_reaching(&self, point: Vec3, light: &Light) -> Color {
    let to_light = light.position - point;
    let light_distance = to_light.length();
    let shadow_ray = Ray::new(point, to_light / light_distance);

    let mut reaching = Color::WHITE;
    // Distance along the shadow ray of the last transparent surface it passed through.
    let mut crossed_at = 0.0;

    for _ in 0..Self::MAX_DEPTH {
        let t_min = crossed_at + Self::SHADOW_ACNE_EPSILON;
        let Some(hit) = self.closest_hit(shadow_ray, t_min, light_distance) else {
            return reaching;
        };
        let Some(dielectric) = &hit.material.dielectric else {
            return Color::BLACK;
        };

        if !hit.front_face {
            // Leaving the material: Beer-Lambert over the stretch that was inside it.
            let distance_inside = hit.t - crossed_at;
            reaching = reaching * transmittance(dielectric.absorption, distance_inside);
        }
        // Each surface also reflects some of the light away.
        let head_on_reflectance = schlick(1.0, 1.0, dielectric.ior);
        reaching = (1.0 - head_on_reflectance) * reaching;

        crossed_at = hit.t;
    }

    Color::BLACK
}
```

It walks from surface to surface towards the light. Nothing left in the way: return what has survived. An opaque shape: black. A transparent one: absorb over the stretch inside, lose a little to reflection at each surface, and keep going. It reuses `front_face`, `transmittance` and `schlick` from the earlier parts.

`shade_local` multiplies each light by this colour where it used to skip blocked lights. `MAX_DEPTH` also goes from 5 to 12 here, because light bounces many times inside a diamond before it finds a way out.

```rust
#[test]
fn clear_glass_casts_a_faint_shadow_from_its_two_reflections() {
    let mut scene = unlit_scene();
    scene.add_shape(sphere_at(vec3(0.0, 5.0, 0.0), dielectric(1.5, 0.0, CLEAR)));

    // 4% is reflected away going in and 4% coming out: 0.96 * 0.96.
    assert_color(
        scene.light_reaching(Vec3::ZERO, &overhead_light()),
        0.9216 * Color::WHITE,
    );
}
```

### 6b: all the cores, smooth edges, fewer wasted tests

**Threads.** Each pixel is independent of every other, so rows can be handed to different threads. Two obstacles in the existing code:

- The scene stores `Box<dyn Shape>`, and Rust will not share that between threads unless told it is safe. The trait becomes `pub trait Shape: Send + Sync`.
- `Film::set_pixel_color` needs `&mut`, and threads cannot share that. So each row *returns* its colours and the film is filled afterwards.

```rust
let rows: Vec<Vec<Color>> = {
    let film = &*film; // A read-only view the threads can share.
    (0..film.height())
        .into_par_iter()
        .map(|y| {
            (0..film.width())
                .map(|x| self.render_pixel(film, x, y))
                .collect()
        })
        .collect()
};

for (y, row) in rows.into_iter().enumerate() {
    for (x, color) in row.into_iter().enumerate() {
        film.set_pixel_color(x as u32, y as u32, color);
    }
}
```

`into_par_iter` is from `rayon`, and is the only change from a plain loop over rows.

**Samples.** One ray through the centre of each pixel gives stair-stepped edges. The fix is several rays per pixel, averaged. Where they go matters. A regular grid still shows patterns. Fully random points clump. The standard answer is both: divide the pixel into a grid (*stratify*) and put one sample at a random place in each cell (*jitter*).

```rust
pub fn jittered_offsets(grid: u32, rng: &mut Rng) -> Vec<(f32, f32)> {
    if grid == 1 {
        return vec![(0.5, 0.5)];
    }

    let cell_size = 1.0 / grid as f32;
    let mut offsets = Vec::new();
    for row in 0..grid {
        for column in 0..grid {
            offsets.push((
                (column as f32 + rng.next_f32()) * cell_size,
                (row as f32 + rng.next_f32()) * cell_size,
            ));
        }
    }
    offsets
}
```

A grid of 1 returns the pixel centre, so every earlier scene renders exactly as before.

The random numbers come from a small xorshift generator in the new `src/sampling.rs`, the same algorithm the star field in the Earth scene uses. The detail that matters is the seed:

```rust
pub fn for_pixel(x: u32, y: u32) -> Self {
    // Multiplying by large odd numbers spreads neighbouring pixels far apart.
    let seed = x.wrapping_mul(0x9e3779b9) ^ y.wrapping_mul(0x85ebca6b) ^ 0x2545f491;
    // ...
}
```

Every pixel gets its own generator, seeded from its coordinates. One shared generator would give different numbers depending on which thread drew which row, and the image would change from run to run. This way a render is identical every time, on any number of threads.

`Film` gains `subpixel_to_st(x, y, offset)`, and `pixel_to_st` becomes a call to it with (0.5, 0.5). `Scene` gains `sample_grid`, and a new `render_pixel` averages the samples.

**Culling.** Every ray is tested against every triangle of every mesh. Most rays miss a given stone entirely, and one test against a sphere around the stone can find that out:

```rust
pub fn is_missed_by(&self, ray: Ray) -> bool {
    let to_center = self.center - ray.origin();
    let direction = ray.direction().normalize();

    // The cross product's length is the distance from the centre to the line.
    to_center.cross(direction).length() > self.radius
}
```

It treats the ray as an infinite line, so it sometimes says "might hit" when the stone is behind the ray. That is safe. It never says "missed" when there is a hit.

`PolyMesh` keeps the sphere in a field, refreshed by `load_obj`, `transform` and the gem generator, and checks it first thing in `hit`:

```rust
if let Some(bounds) = &self.bounding_sphere
    && bounds.is_missed_by(ray)
{
    return None;
}
```

Keep an eye on those five lines. They come back in part 8.

### 6c: the scene

`scenes.rs` gets `stone_table()`: the floor, camera, two point lights and five light panels shared by every gemstone render, so that before-and-after images line up. Stones are placed by a small `brilliant(material, position)` helper, and the materials use the numbers gemology quotes:

```rust
fn diamond() -> Material {
    let clear = Color::BLACK; // An absorption of zero.
    dielectric(2.417, 0.044, clear)
}

fn sapphire() -> Material {
    let blue = Color { r: 0.25, g: 0.45, b: 0.95 };
    dielectric(1.77, 0.018, absorption_for(blue, STONE_WIDTH))
}
```

The first render had a nearly black background and one small overhead panel. The diamond looked like dark glass. Nothing was wrong with the code: the stone was faithfully reflecting a dark room. A lighter `background_top` and a larger overhead panel fixed it.

```bash
cargo run --release -- gems
```

![Refractive stones](renders/gems.png)

This is the "after" image, and the minimum demo.

---

## Part 7: dispersion

**Goal:** fire, the flashes of colour in a diamond.

The physics is one sentence: the index of refraction is slightly higher for blue light than for red, so blue bends more. In code that sentence is one line. The work is in feeding that line a wavelength and turning the results back into red, green and blue.

### The index as a function of wavelength

Gemology gives two numbers per stone: the index at 589.3 nm, and the dispersion, which is the index at 430.8 nm minus the index at 686.7 nm. Cauchy's equation, n = A + B / wavelength², has two unknowns, so those two numbers pin it down:

```rust
pub fn ior_at(&self, wavelength: f32) -> f32 {
    // ...
    // dispersion = n(violet) - n(red) = B * (1 / violet^2 - 1 / red^2)
    let b = self.dispersion / (inverse_square(VIOLET) - inverse_square(RED));
    // ior = n(sodium) = A + B / sodium^2
    let a = self.ior - b * inverse_square(SODIUM_D_WAVELENGTH);

    a + b * inverse_square(wavelength)
}
```

```rust
#[test]
fn diamond_bends_violet_more_than_red() {
    let violet = diamond().ior_at(430.8);
    let red = diamond().ior_at(686.7);

    assert!((violet - 2.451).abs() < 0.001);
    assert!((red - 2.407).abs() < 0.001);
}
```

### The one-line change

`trace` and the two shading functions gain a `wavelength` argument and pass it down. It is used in exactly one place, in `shade_dielectric`:

```rust
// The gem's index depends on the wavelength. That is all dispersion is.
let gem = dielectric.ior_at(wavelength);
```

Everything else in parts 1 to 6 is untouched.

### From a wavelength to a colour

A ray traced at 450 nm tells you what blue-violet light does. To build a pixel from several such rays, each needs a weight per channel: how much red, green and blue is light of this wavelength worth?

The new `src/spectrum.rs` answers that in two steps. First the CIE colour matching functions, using a closed-form fit from Wyman, Sloan and Shirley (2013) in place of a lookup table. Then the standard matrix from CIE XYZ to linear sRGB:

```rust
pub fn rgb_response(wavelength: f32) -> Color {
    let (x, y, z) = cie_xyz(wavelength);

    Color {
        r: 3.2406 * x - 1.5372 * y - 0.4986 * z,
        g: -0.9689 * x + 1.8758 * y + 0.0415 * z,
        b: 0.0557 * x - 0.2040 * y + 1.0570 * z,
    }
    .map(|channel| channel.max(0.0))
}
```

A single wavelength is a purer colour than a screen can show, which comes out as a negative amount of some channel. Those are clamped to zero.

### First attempt: one wavelength per sample

The build guide suggests reusing the samples from part 6: there are already 16 rays per pixel, so give each a different wavelength and weight its colour by `rgb_response`. Sixteen wavelengths at no extra cost.

I built that. It rendered, and the diamond had coloured fringes. Then I wrote a test to check the colour was really dispersion: render a small diamond sphere in front of bright stripes, add up how far apart the red and blue channels are, and compare a diamond with dispersion 0.044 against the same diamond with dispersion 0.

| | Colour measured |
| --- | --- |
| Dispersion 0 | 7.01 |
| Dispersion 0.044 | 7.07 |

Almost all of the colour was there with dispersion switched off.

The cause is in the weighting. A 450 nm sample has weight in the blue channel and none in red. So the pixel's red value is the average of only the samples that happened to get a reddish wavelength, and the blue value is the average of a *different* set. Wherever the samples in a pixel see different things, the two channels disagree and the pixel gets a random tint. In a diamond that is every facet edge. It was noise that looked like fire.

### What is committed: three wavelengths per ray

The fix is to make every sample measure all three channels. Each camera ray is traced three times: once at a bluish wavelength, once greenish, once reddish.

```rust
fn trace_dispersed(&self, ray: Ray, wavelengths: [f32; 3]) -> Color {
    let mut sum = Color::BLACK;
    let mut response_sum = Color::BLACK;

    for wavelength in wavelengths {
        let response = rgb_response(wavelength);
        sum += response * self.trace(ray, 0, 1.0, wavelength);
        response_sum += response;
    }

    sum / response_sum
}
```

Dividing each channel by its own total weight is what keeps white things white. If the three traces all return the same colour, as they do everywhere that nothing disperses, the weights cancel and that colour comes back exactly. (`Color` gets a per-channel `Div` for this.)

The three wavelengths are not the same three every time. That would give three hard-edged copies of each highlight. Each third of the spectrum is stratified across the pixel's samples and jittered, the same idea as the sample positions:

```rust
pub fn wavelength_triples(count: usize, rng: &mut Rng) -> Vec<[f32; 3]> {
    let third = (LONGEST_WAVELENGTH - SHORTEST_WAVELENGTH) / 3.0;
    let blue_to_green = SHORTEST_WAVELENGTH + third;
    let green_to_red = LONGEST_WAVELENGTH - third;

    let blues = stratified_wavelengths(SHORTEST_WAVELENGTH, blue_to_green, count, rng);
    let greens = stratified_wavelengths(blue_to_green, green_to_red, count, rng);
    let reds = stratified_wavelengths(green_to_red, LONGEST_WAVELENGTH, count, rng);
    // ...zip them into triples...
}
```

With 16 samples a pixel sees 48 different wavelengths, so a spread of colour comes out smooth.

`render_pixel` picks between the two paths with a new `Scene::dispersion` flag:

```rust
sum += if self.dispersion {
    self.trace_dispersed(ray, wavelengths[index])
} else {
    // The wavelength the materials' indices of refraction are quoted for.
    self.trace(ray, 0, 1.0, SODIUM_D_WAVELENGTH)
};
```

The same test now gives:

| | Colour measured |
| --- | --- |
| Dispersion 0 | 0.000 |
| Dispersion 0.044 | 0.137 |

The price is three times the render time when `dispersion` is on.

### Proving it

That measurement is the test `dispersion_colours_a_diamond_only_if_its_material_disperses`. Its companion renders a plain grey wall with dispersion on and asserts every pixel is exactly grey:

```rust
#[test]
fn dispersion_adds_no_tint_where_nothing_disperses() { /* ... */ }
```

```bash
cargo run --release -- diamond-plain
```

```bash
cargo run --release -- diamond-fire
```

| Off | On |
| --- | --- |
| ![Diamond without dispersion](renders/diamond-plain.png) | ![Diamond with dispersion](renders/diamond-fire.png) |

The colour appears at facet edges that face the small intense panels. Only the diamond shows much. Sapphire and emerald disperse less than half as much and their body colour hides it.

---

## Part 8: a review, final images, a measurement

### The bug that did not show

With everything working, a second pass over the whole branch found that the five lines from part 6b, the bounding-sphere check at the top of `PolyMesh::hit`, were not in the file. The edit that should have added them had not applied.

Nothing had failed. `is_missed_by` existed and its tests passed. The renders were correct. Every ray was simply still being tested against every triangle.

The tests had checked the helper and not whether anything called it. The fix was the five lines, plus a test that can only pass if `hit` consults the sphere:

```rust
#[test]
fn hit_trusts_the_bounding_sphere_so_a_stale_one_hides_the_mesh() {
    let mut mesh = triangle_mesh();

    // Moving vertices by hand leaves the sphere behind...
    for vertex in &mut mesh.vertices {
        vertex.x += 10.0;
    }
    let through_the_moved_triangle = Ray::new(vec3(10.0, 0.0, 5.0), -Vec3::Z);
    assert!(mesh.hit(through_the_moved_triangle, 0.0, f32::INFINITY).is_none());

    // ...until it is told to catch up.
    mesh.update_bounding_sphere();
    assert!(mesh.hit(through_the_moved_triangle, 0.0, f32::INFINITY).is_some());
}
```

The `gems` render went from 16.0 s to 3.7 s, and the image was byte-for-byte the same.

### The bug image

The assignment asks for a render of a bug next to its fix. I did not hit this one by accident: I made it by changing `-self.normal` to `self.normal` in `Hit::facing`, rendering `gems`, and changing it back. With the normal left pointing outward as a ray leaves, Snell's law is applied the wrong way round and light scatters inside the stone.

| Normal not flipped on exit | Fixed |
| --- | --- |
| ![Bug](renders/bug-normal-not-flipped.png) | ![Fixed](renders/gems.png) |

If you hit a real bug while redoing this, save that render and use it here.

### The measurement

`main` prints the resolution, samples, thread count and time after each render, and rayon reads its thread count from an environment variable:

```bash
RAYON_NUM_THREADS=1 cargo run --release -- gems
```

| Threads | Time for `gems` (960 x 540, 16 samples) |
| --- | --- |
| 1 | 22.1 s |
| 12 | 3.7 s |

About 6 times faster on a 6-core, 12-thread i5-12400F.

### The hero image

```bash
cargo run --release -- hero
```

1920 x 1080, 36 samples per pixel, dispersion on. It took 410 s, rendered before the culling fix.

![Hero](renders/hero.png)

---

## What is still approximate

- **Shadows** of transparent stones are straight-line and dimmed. There are no caustics.
- **The weight cutoff** drops rays under 1% and returns the background. A dropped ray that would have reached a panel of emission 12 could have added about 0.1 to the pixel, so a little sparkle is lost.
- **Absorption** is applied only when a ray inside a stone reaches that stone's own far wall. Stones that overlap, or sink into the floor, would be wrong.
- **Light panels** do not illuminate diffuse surfaces.
- **Sapphire and emerald** are birefringent. Each is rendered with one index.
- **No gamma or tone mapping.** Colours are clamped at white, as on `stage-four`.

`DEVLOG.md` has the short version of all this, with a table of where the branch differs from the build guide.
