# Devlog: gemstones, from `stage-four` to dispersion

This is a record of how the `ff` branch was built, written so you can redo it yourself from `stage-four`. Each section is one commit. For each one it says what to change, the test that tells you it works, and what went wrong or was decided along the way.

The order is the build guide's order. The places where this branch departs from the guide are collected at the end, with the reasons.

## Before you start

Three things in the guide were already done or no longer apply at `stage-four`:

- The guide says several tests build `Material { .. }` literals. `2ff9325` removed those tests, so the only literal left is in `simple_diffuse`.
- `Scene` already owns `background` and `ambient` (`3790e17`), and `Hit` already borrows its material (`4612bdd`).
- `PolyMesh` already flat-shades a triangle that has no vertex normals. The gem generator relies on that.

One thing to set up first: every checkpoint needs its own render, and step 8 needs several renders from the same code. So the first commit moves the body of `main` into `scenes::earth()` in a new `src/scenes.rs`, and `main` picks a scene by name (`cargo run --release -- mirror`). Each later step adds one scene function. Your Earth scene is unchanged and is still what a bare `cargo run` renders.

Always render with `--release`. The debug build is far slower.

## Step 1: recursive trace (`8a4caa2`)

Files: `render.rs`, `camera.rs`, `material.rs`, new `optics.rs`.

1. Move the shape loop out of `Scene::render` into `closest_hit(ray, t_min, t_max)`.
2. Write `trace(ray, depth)`: return the background at `MAX_DEPTH`, call `closest_hit`, return the background on a miss, shade otherwise.
3. Rename `shade_pixel` to `shade_local` and pass it the ray. The view direction becomes `-ray.direction()`. The old `camera.origin() - hit.point` is only right for camera rays.
4. Normalize the direction in `Camera::screen_to_ray`. Two camera tests compare against unnormalized vectors and need `.normalize()` added to their expected values.
5. Camera rays keep `near_clip` and `far_clip`. Bounced rays use `t_min = 0` and start a small epsilon off the surface along the normal. I reused `SHADOW_ACNE_EPSILON` for this, since it is the same problem.
6. Add `reflectivity: f32` to `Material`, derive `Default` for `Material` and `Color`, and add a `mirror()` constructor. In `trace`, blend `(1 - k) * local + k * trace(reflected)`.

`reflect` goes in `optics.rs`, which holds all the lecture math as plain functions with no `Scene` involved. That keeps `render.rs` about control flow and makes the math trivial to unit test.

How you know it works: `two_facing_mirrors_stop_at_max_depth_and_return_the_background` terminates, and `a_mirror_shows_what_is_behind_the_camera` sees a sphere placed behind the camera. The render tests use a scene with no lights and `ambient = 1.0`, so every surface returns exactly its diffuse colour and expected values are easy to state.

## Step 2: dielectric fields and `front_face` (`0f09fb0`)

Files: `material.rs`, `shapes/mod.rs`, the three shapes, `render.rs`.

- `Material` gets `dielectric: Option<Dielectric>`, where `Dielectric { ior, dispersion, absorption }`. `None` means opaque. I chose the `Option` over a `bool` so the three fields cannot exist on an opaque material.
- `Hit` gets `front_face: bool` and a method `facing(ray)` that flips the normal against the ray and records which side was struck. `Scene::closest_hit` calls it on the hit it returns, so there is one place that decides.

The awkward part: adding a field to `Hit` means all three shapes must write something in their literal. They write `front_face: true` and the doc comment on the field says that is a placeholder until `facing` runs. The alternative was to compute it as two local variables in `trace`, but then every shading function needs two more arguments.

Consequence to be aware of: because `closest_hit` orients every hit, opaque back faces are now lit as if two-sided, and shadow rays start on the side the ray came from. That is what you want, but a mesh with inconsistent winding will look different from `stage-four`.

How you know it works: the mirror render is byte-identical before and after this commit.

## Step 3: refraction, Fresnel, total internal reflection (`927c7d0`)

Files: `optics.rs`, `render.rs`.

- `refract(d, n, eta) -> Option<Vec3>`. Compute `k = 1 - eta^2 (1 - cos^2)`, return `None` when it is negative. That `None` is total internal reflection.
- `schlick(cos_theta, n1, n2)`.
- `trace` now matches on `hit.material.dielectric` and calls `shade_dielectric` or `shade_opaque`.
- `trace` gains a `weight` argument, multiplied by R or 1 - R at each branch. Return the background when it falls below 0.01. Without this a diamond pixel can spawn thousands of rays.

Details that are easy to get wrong:

- The index ratio is `1 / ior` entering and `ior / 1` leaving. `front_face` tells you which.
- The reflected ray starts at `+epsilon * n`, the refracted ray at `-epsilon * n`.
- Schlick needs the cosine on the air side. Entering, that is the incident angle. Leaving, it is the transmitted angle: `-refracted.dot(n)`.
- On `None`, the reflected ray keeps the full weight.

How you know it works: the four refract tests from the guide (straight through, ratio of 1, 45 to 28.1 degrees, `None` leaving diamond at 30 degrees), plus `a_glass_sphere_shows_the_scene_behind_it_upside_down`. `renders/glass.png` shows the two spheres behind swapping sides.

## Step 4: Beer-Lambert absorption (`057a9b2`)

Files: `optics.rs`, `color.rs`, `render.rs`.

- `Color::map(f)` applies a function per channel.
- `transmittance(absorption, distance)` is `exp(-sigma * d)` per channel.
- `absorption_for(color, thickness)` solves the same law for sigma, so a scene can say "this stone looks this colour across its width".
- In `trace`, when a dielectric hit has `front_face == false`, multiply the colour by `transmittance(absorption, hit.t)`.

This is five lines in `trace`. It only works because step 1 made directions unit length, so `hit.t` is a distance.

Gotcha: the test that looks through a tinted sphere came out 0.0002 off the exact colour. The ray inside starts an epsilon below the surface, so the path is slightly short. The render tests' tolerance is 1e-3 for that reason.

## Step 5: procedural brilliant cut (`ee2887b`)

Files: new `shapes/gem.rs`, `shapes/mod.rs`.

`BrilliantCut` holds the proportions and `mesh()` returns a `PolyMesh` of 57 vertices and 110 triangles. This file was written by a subagent from a spec and then reviewed, so read it closely before you present it.

The construction is six rings of vertices around the y axis: table (8), crown mid (8), girdle top (16), girdle bottom (16), pavilion mid (8), culet (1). Facets are triangles between neighbouring rings.

The one piece of real math: a kite facet is a quad, so its four corners must be coplanar or it shows a crease. The kite's plane passes through a table corner and a girdle vertex at the crown angle. A crown mid vertex sits 22.5 degrees off that kite's radial direction, so seen along that direction it is only `r * cos(22.5)` far out. Its height is therefore forced:

```
y_mid = (0.5 - r_mid * cos(22.5 deg)) * tan(crown angle)
```

The pavilion mid ring is the same idea upside down. The radius of each mid ring is the free parameter (`star_length`, `lower_girdle_length`).

Things learned:

- Angles are measured from +z towards +x, so they grow counter-clockwise seen from above. With that convention every facet can be listed "top, left, bottom, right" and the winding is correct by construction, with no flip pass.
- A ray fired exactly down the axis lands on an edge shared by two table triangles and can miss both. The test fires slightly off axis. The same thing happens in renders as the "dark pinholes" in the guide's bug table.
- `star_length` below about 0.17 lifts the crown mid ring above the table and the stone stops being convex. `lower_girdle_length = 1.0` collapses the pavilion kites to zero area. Both are documented on the fields, neither is checked in code.
- GIA's reference model uses star 50% and lower girdle 75%. Tolkowsky gave table, crown and pavilion only.

How you know it works: `every_triangle_has_a_finite_normal_that_faces_outward`, `stone_is_convex`, and the two `kites_are_planar` tests.

## Step 6: studio scene, shadows, threads, samples (`5bfed0d`, `cadb18d`, `0d7a423`)

Three commits, because these are three separate ideas.

**Light to reflect, and shadows (`5bfed0d`).** `Material` gets `emission`, added to the local shading. `Scene` gets `background_top: Option<Color>` for a vertical gradient. `MAX_DEPTH` goes from 5 to 12. The shadow test becomes `light_reaching(point, light) -> Color`: it walks the shadow ray from surface to surface, returns black at an opaque shape, and at a dielectric dims the light by Beer-Lambert over the stretch inside plus the head-on Fresnel loss at each surface. This is an approximation and should be called one on the poster: real light bends and makes caustics.

**Speed and anti-aliasing (`cadb18d`).**

- `Shape: Send + Sync`, add `rayon`, and render rows with `into_par_iter`. Each row returns a `Vec<Color>` and the film is filled afterwards.
- `Film::subpixel_to_st(x, y, offset)`. `pixel_to_st` now calls it with (0.5, 0.5).
- New `sampling.rs`: a per-pixel xorshift `Rng` seeded from the pixel coordinates, and `jittered_offsets(grid, rng)`. Seeding per pixel makes a render identical from run to run whatever the thread count. A grid of 1 returns the pixel centre with no jitter, so old scenes render exactly as before.
- `PolyMesh` gets a `bounding_sphere`, updated by `load_obj`, `transform` and the gem generator, and tested at the top of `hit`. If you change `vertices` by hand, call `update_bounding_sphere()`.

**The scene (`0d7a423`).** `stone_table()` builds the floor, camera, point lights and light panels shared by every gemstone render, so before-and-after pairs line up. One large soft panel gives broad reflections. Small intense panels (emission 12) give the sparkle. The first version had a nearly black background and the diamond looked like dark glass; raising `background_top` and enlarging the overhead panel fixed it. This is the guide's "nothing bright to reflect" row.

Note that panels are only seen directly and in reflections. They do not light the floor; the point lights do that.

## Step 7: dispersion (`f29e2ae`)

Files: `material.rs`, new `spectrum.rs`, `render.rs`, `color.rs`.

- `Dielectric::ior_at(wavelength)` solves Cauchy's A and B from `ior` and `dispersion`. Test: diamond gives 2.451 at 430.8 nm and 2.407 at 686.7 nm.
- `spectrum::rgb_response(wavelength)` is the Wyman, Sloan and Shirley fit to CIE XYZ, then the XYZ to linear sRGB matrix, with negatives clamped.
- `trace` gains a `wavelength` argument. It is used in exactly one place: `dielectric.ior_at(wavelength)` in `shade_dielectric`.
- `Scene` gets `dispersion: bool`.

**What I tried first, and why it is not what is committed.** The guide's stage B gives each of a pixel's samples one wavelength and weights its colour by that wavelength's RGB response. It costs nothing extra. I built it and wrote a test that measures how colourful a small render of a diamond sphere is. The result was 7.01 with the material's dispersion set to zero and 7.07 with it at 0.044. Nearly all the colour was noise, not dispersion.

The cause: a single wavelength only counts towards one or two channels. Where the samples in a pixel see different things, which is every facet edge in a diamond, the red channel is averaged from one subset of the samples and the blue channel from another. The edge gets a random tint. It averages out with enough samples, but at 16 it is as large as the effect being rendered, and it looks like fire.

**What is committed.** Every camera ray is traced at three wavelengths, one from each third of the spectrum (`trace_dispersed`). The three results are weighted by `rgb_response` and each channel is divided by its own weight sum. So every sample measures all three channels, and where the three traces agree the colour comes back exactly. The wavelengths are stratified across the pixel's samples and jittered (`wavelength_triples`), so 16 samples still cover 48 wavelengths and a rainbow is smooth. With the same test, the result is 0.000 without dispersion and 0.137 with it.

The price is three times the render time when `dispersion` is on. This is the guide's stage A and stage B combined: A's three traces per ray, B's jittered wavelengths.

How you know it works: `dispersion_adds_no_tint_where_nothing_disperses` and `dispersion_colours_a_diamond_only_if_its_material_disperses`. Compare `renders/diamond-plain.png` and `renders/diamond-fire.png`: the colour is at facet edges that face the small panels.

## Step 8: images and measurement

See the README for the image list, the measurement and the references.

The bug image (`renders/bug-normal-not-flipped.png`) is the guide's first bug-table row. I did not hit it by accident. I made it on purpose by removing the flip in `Hit::facing`, rendering `gems`, and restoring the line. The guide asks for a bug you actually hit, so if you redo this and hit a real one, save that render and use it in place of this one.

## Where this differs from the guide

| Guide | This branch | Why |
| --- | --- | --- |
| Lecture math in `render.rs` | In `optics.rs` | Testable without building a scene |
| `front_face` set at the top of `trace` | Set in `closest_hit` via `Hit::facing` | Shadow rays need it too |
| One wavelength per sample | Three per camera ray | Measured: one per sample is mostly edge noise |
| `MAX_DEPTH` returns background | Same, and so does the weight cutoff | Avoids dark patches |
| Bounding-sphere test | `Option<BoundingSphere>` kept by `transform` | `PolyMesh` fields are public, so it cannot be computed once |
| Scenes replace `main` each time | `scenes.rs`, chosen by name | Step 8 needs several renders from one build |

## What I would look at next

- `Hit.front_face: true` in three shape literals is a placeholder. A `Hit::new` constructor would hide it, at the cost of touching every shape.
- `shade_local` now runs a full `closest_hit` per light. The old `.any()` stopped at the first blocker, which is less work for opaque scenes. I did not measure the difference.
- There is no gamma correction or tone mapping. Colours are written as they are and clamped, as on `stage-four`, so the large panel reflections clip to white.
- Corundum and beryl are birefringent. Sapphire and emerald are rendered with a single index.
- The other cuts the guide mentions (emerald cut) are not built. All three stones are brilliants.

## What the review at the end found

An independent read of the whole branch turned up one real bug and some limits worth knowing.

- **The bounding sphere was not connected.** `BoundingSphere::is_missed_by` existed and had passing tests, but `PolyMesh::hit` never called it, so nothing was being culled. Renders were correct, only slower. Connecting it took the `gems` render from 16.0 s to 3.7 s with a byte-identical image. The tests exercised the helper and not the wiring. The fix is the `if let` at the top of `hit`, and `hit_trusts_the_bounding_sphere_so_a_stale_one_hides_the_mesh` now fails if the call is removed. When you redo this, write the test that observes the cull through `hit` first.
- **The weight cutoff loses a little sparkle.** `trace` drops a ray whose weight is under 0.01 and returns the background. But a light panel has an emission of 12, so a dropped ray could have added up to about 0.1 to the pixel. Lowering `MIN_WEIGHT` fixes it and costs render time. I left it at the guide's value.
- **A ray inside a stone that hits something opaque is not tinted.** Absorption is applied only when the next hit is the stone's own back face. Stones that overlap each other or sink into the floor would be wrong. The fix is to carry the current medium through `trace`. No scene here needs it.
- **`schlick` with equal indices still reflects at grazing angles.** With `n1 == n2` the formula gives `(1 - cos)^5`, not zero. Only the test spheres with the index of air are affected, and those tests look head-on.
- **`Plane` flips its own normal**, so it always reports `front_face = true` and cannot be a dielectric. The doc comment on `Hit::front_face` says so.
