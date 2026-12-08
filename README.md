# Gemstones: refraction, dispersion and caustics

CS 116A final project, **Project A: Gemstones**. A Rust ray tracer that builds a round brilliant cut from its cut angles and renders three stones (sapphire, diamond and emerald) with refraction, Fresnel reflection, total internal reflection, Beer–Lambert absorption, dispersion and photon-mapped caustics on the floor.

![Hero image: sapphire, diamond and emerald brilliants with caustics](renders/gems.png)

## Build and run

Requires a Rust toolchain with the 2024 edition (built and tested with rustc 1.98.1).

```sh
git clone https://github.com/sk4rm/sjsu-cs116a-rays.git
cd sjsu-cs116a-rays
git checkout final
cargo build --release
cargo run --release -- gems
```

Run it from the repository root, since scenes load files from `assets/`. The argument names the scene. The program writes the image to `renders/<scene>.png`, **overwriting** the copy that is checked in. With no argument it renders `caustics`.

| Scene | What it shows | Output |
|---|---|---|
| `gems` | **The hero scene:** three brilliants with dispersion and caustics, 1920×1080 | `renders/gems.png` |
| `gems_base` | The hero scene with dispersion and caustics off: refraction, Fresnel and absorption only | `renders/gems_base.png` |
| `gems_no_dispersion` | The hero scene traced at one wavelength (the sodium D line) | `renders/gems_no_dispersion.png` |
| `gems_no_caustics` | The hero scene without the photon pass | `renders/gems_no_caustics.png` |
| `gems_no_absorption` | The hero scene with clear stones (no Beer–Lambert absorption) | `renders/gems_no_absorption.png` |
| `gems_no_ssaa` | The hero scene with one sample per pixel | `renders/gems_no_ssaa.png` |
| `handout_gems` | A recreation of the handout's Project A sample image: a paler sapphire, a pink diamond and a paler emerald, tipped over on a pale studio floor that fades to black, 1800×1000 | `renders/handout_gems.png` |
| `caustics` | A glass ball focusing light onto the floor (the photon-mapping test scene) | `renders/caustics.png` |
| `prism` | A slit of white light split into its spectrum by a flint-glass prism (the dispersion test scene) | `renders/prism.png` |
| `opaque` | The gem mesh with opaque materials, used to check the facet geometry | `renders/opaque.png` (checked in as `renders/gems_opaque.png`) |
| `glass`, `tinted` | Steps on the way: a clear glass ball (refraction and Fresnel), then tinted glass (absorption) | `renders/<scene>.png` |
| `mirror`, `earth` | From earlier assignments: a mirror ball (reflection), and a textured earth with an OBJ chicken | `renders/<scene>.png` |

## Course material it builds on

- **Refraction:** Snell's law, Schlick's approximation to Fresnel reflectance, total internal reflection, and Beer–Lambert absorption for the stone colours.
- **Meshes and mesh rendering:** the brilliant cut is a procedurally built flat-faceted triangle mesh with no vertex normals, so every facet is a plane. Meshes are skipped early with a bounding sphere.
- **Sampling:** 2×2 supersampling per pixel for anti-aliasing, several wavelength samples per ray for dispersion, and random sampling for photon emission and the reflect-or-refract choice in the photon pass.
- **Stretch goals:** dispersion (an index of refraction per wavelength) and caustics on the floor via photon mapping.

## What is new for the final project

The project starts from the renderer built in earlier assignments, tagged `base`: the camera, rays, spheres, planes, OBJ triangle meshes, texture mapping, Lambert and Blinn–Phong shading, and shadows. Everything from reflection onwards (14 Nov to 5 Dec 2026) was built on the `final` branch, which has since been merged into `main`. `git diff base final -- src` shows it: over 1,900 lines added across 17 source files. That covers:

- **New files:** `src/shapes/gem.rs`, `src/dielectric.rs`, `src/render/caustics.rs`, `src/shapes/bounding_sphere.rs`, `src/scenes.rs` and `src/utils.rs` (a small seeded random number generator).
- **Extended files:** `src/render.rs` (refraction, Fresnel, total internal reflection, absorption, dispersion, supersampling and parallel rendering) and `src/color.rs` (wavelength to RGB, tone mapping).

## Where the technique lives

| File | What it does |
|---|---|
| `src/shapes/gem.rs` | `brilliant_diamond()` builds the round brilliant: the girdle, pavilion kites and lower girdle facets, crown kites, star and upper girdle facets, and the table, from a 40.75° pavilion angle and a 34.5° crown angle |
| `src/dielectric.rs` | `Dielectric` holds a stone's index of refraction, absorption and dispersion. `ior_at()` gives the index at any wavelength from Cauchy's equation, fitted to the quoted index at the sodium D line and the B–G dispersion interval |
| `src/render.rs` | `trace_with_wavelength()` is the recursive Whitted tracer: `reflect()`, `refract()` (returns `None` on total internal reflection), `schlick()` and `transmittance()` (Beer–Lambert). `trace()` splits each ray into wavelength bands for dispersion; `render_pixel()` does the supersampling; `render()` parallelises rows with rayon |
| `src/render/caustics.rs` | Photon mapping: `build_caustics()` shoots photons from each light inside cones aimed at each object, `trace_photon()` follows them through the stones, `PhotonGrid` stores where they land, and `caustic_light()` estimates the power per area around a shaded point |
| `src/color.rs` | `from_wavelength()` turns a wavelength into an RGB tint; `tone_map()` scales a colour down by its brightest channel so bright highlights keep their hue |
| `src/scenes.rs` | `gems()` sets up the hero scene: the three stones' indices, absorption and dispersion, the studio panels, lights and floor |

The three stones:

| Stone | Index of refraction (sodium D) | Dispersion (B–G) | Absorption (R, G, B per unit length) |
|---|---|---|---|
| Sapphire | 1.77 | 0.018 | 1.386, 0.799, 0.051 |
| Diamond | 2.417 | 0.044 | none |
| Emerald | 1.58 | 0.014 | 1.204, 0.105, 0.693 |

## Hard cases

How the renderer handles the cases a refractive ray tracer has to get right:

| Case | How it is handled | Where |
|---|---|---|
| Total internal reflection | `refract()` returns `None` when k = 1 − η²(1 − cos²θ) < 0, and all the light goes to the reflected ray. Light bouncing inside a stone is still absorbed on every segment | `refract()`, `trace_with_wavelength()` and `trace_photon()` in `src/render.rs` and `src/render/caustics.rs` |
| Back faces | `facing_normal` flips the normal to face the incoming ray, and the two indices swap when the ray is leaving a stone. Planes flip their normal the same way. Photons arriving at the back of a surface are not gathered | `trace_with_wavelength()`, `Plane::hit()`, `caustic_light()` |
| Degenerate triangles | `hit_triangle()` rejects any triangle whose determinant is below 10⁻⁸ in size. That covers both zero-area triangles and rays parallel to a triangle | `src/shapes/polymesh.rs` |
| The epsilon fix | New rays start `EPSILON` = 0.001 away from the surface along `facing_normal`: outside for reflected and shadow rays, inside for refracted rays | `src/render.rs` |
| Running out of depth | A ray that reaches the depth limit returns the background, not local shading. The gems use depth 12 because light bounces inside them many times | `trace_with_wavelength()` |

## Other techniques

- **The cut's proportions** are Tolkowsky's: a 34.5° crown, a 40.75° pavilion and a table 53% of the diameter. From the pavilion angle, the culet sits ½ tan 40.75° below the girdle. The crown's mid ring sits at an octagon edge's midpoint, r cos(π/8). The table is fan-triangulated. The facets are flat because the mesh has no vertex normals, so `shading_normal()` falls back to `face_normal()`.
- **Cauchy's equation, fitted to the quoted values:** B = Δn<sub>BG</sub> / (1/λ<sub>G</sub>² − 1/λ<sub>B</sub>²) and A = n<sub>D</sub> − B/λ<sub>D</sub>². Unit tests in `src/dielectric.rs` check that it gives back n<sub>D</sub> and Δn<sub>BG</sub>.
- **White balance:** `trace()` divides the sum of the wavelength samples by the sum of their tints, so white light stays white. Wavelengths become RGB through Bruton's piecewise-linear approximation (`Color::from_wavelength()`).
- **Choosing one path per photon:** at each surface a photon either stops, with probability 1 − `reflectivity`, or bounces. If it bounces, it reflects with the Fresnel reflectance as the probability, and otherwise refracts. Its power is not rescaled, because each probability equals the fraction of light it stands for.
- **Aiming photons:** directions are sampled uniformly inside a cone around each stone's bounding sphere: cos θ = 1 − ξ₁(1 − cos θ<sub>max</sub>) and φ = 2πξ₂, with cos θ<sub>max</sub> = √(1 − (r/d)²). Each photon carries the cone's solid angle, 2π(1 − cos θ<sub>max</sub>), times the light's intensity, divided by the photon count.
- **Only caustic paths are stored:** light → stone → floor (L S⁺ D in Heckbert's notation). Light going straight from the lamp to the floor is left to Lambert shading, so it isn't counted twice.
- **Matching the direct lighting:** `shade_local()` has no 1/d² falloff, so a stored photon's power is multiplied by its squared distance from the light. That way caustics and direct light are in the same units.
- **The photon grid:** a hash map from cell coordinates to photons, with the cell size equal to the gather radius, so the 27 cells around a point always hold every photon within reach.
- **Two ways to sample the spectrum:** camera rays split into fixed wavelength bands. Each photon picks one band at random and is tinted by that band's colour divided by the average tint.
- **Peak-scaling tone mapping:** a colour brighter than 1 is divided by its largest channel, which keeps its hue. Clipping each channel at 1 instead shifts bright colours towards white. Compare `renders/prism_3_clipped.png` with `renders/prism_128_tonemapped.png`.
- **The studio panels** are unlit (`lit: false`) quads that glow. Point lights can't be seen in a mirror, so the stones' sparkle comes from reflecting and refracting these panels.
- **Prism at minimum deviation:** `prism()` places the camera and the slit using δ/2 = asin(n sin 30°) − 30°, the angle a ray turns at each face of a 60° prism when it passes through symmetrically.
- **Reproducible renders:** a seeded SplitMix64 generator (`src/utils.rs`) drives the photon pass. The photon map is built before rendering starts and is only read during it, so the same scene always produces the same image.
- **Studio light for `handout_gems`:** a 7×7 grid of dim point lights stands in for a softbox, which softens the shadows. `Scene::light_falloff` turns on inverse-square falloff, (d₀/d)², so the floor fades into the black background with distance; it is off in every other scene. With it on, stored photons are scaled by d₀² instead of their own squared distance, so caustics stay in the same units as direct light. Shadow rays still treat the stones as opaque, so their shadows are darker than in the handout's image.
- **No BVH:** the gem scene has 340 triangles, and each mesh is tested against its bounding sphere first, which is fast enough. A BVH would matter at the triangle counts of a full jewellery scene.

## Images

All images are full resolution and in `renders/`.

- **Hero image:** `renders/gems.png`
- **Before and after:** every variant uses the hero scene's camera, lights and stones and switches off one feature, set in `GemFeatures` in `src/scenes.rs`. Compare each one with `renders/gems.png`:

  | Before | What it isolates |
  |---|---|
  | `renders/gems_base.png` | The whole project over the base refraction renderer: dispersion and caustics together |
  | `renders/gems_no_dispersion.png` | **Dispersion:** without it, there are no coloured flashes ("fire") in the diamond |
  | `renders/gems_no_caustics.png` | **Caustics:** without the photon pass, the stones throw no coloured light into their shadows |
  | `renders/gems_no_absorption.png` | **Beer–Lambert absorption:** without it, the sapphire and emerald are as clear as the diamond |
  | `renders/gems_no_ssaa.png` | **Supersampling:** with one sample per pixel, the facet edges are jagged |
- **Bug and fix:** `renders/miles_morales.png` (before) and `renders/glass.png` (after). Schlick's approximation was called with `incident · n`, which is negative because the normal faces the incoming ray. So (1 − cos θ)⁵ reached 32 instead of staying between 0 and 1, and `mix(refracted, reflected, R)` stopped being a blend. Each bounce multiplied the error, and the 8-bit conversion clamped the results to black, white and red. The fix negates the dot product, so cos θ is between 0 and 1. The bug was fixed before the glass ball's first commit, `f6761a1`, and the screenshot of it was kept. Later the angle was also taken on the air side, so that it is valid when the ray is leaving the glass (`5a92e7c`).

## Measurement

Render time of the hero scene (`cargo run --release -- gems`), measured with `std::time::Instant` around each pass in `src/main.rs`:

| Pass | Time | Threads |
|---|---|---|
| Photon pass (`build_caustics`) | 28.5 s | 1 (single-threaded) |
| Render pass (`render`) | 31.8 s | 12 (rayon, one task per row) |

Conditions:

- **Resolution:** 1920×1080
- **Samples:** 2×2 supersampling (4 camera rays per pixel), each traced at 3 wavelengths, so 12 traced paths per pixel; trace depth 12
- **Photons:** 1,000,000 per light per stone (2 lights × 3 stones = 6,000,000 shot), of which 3,308,088 landed on the floor after bending through a stone and were stored; gather radius 0.05
- **Geometry:** 340 triangles (3 gems × 110 facets, plus 5 two-triangle light panels) and one infinite floor plane; meshes are tested against a bounding sphere first, with no BVH
- **Hardware:** Intel Core i5-12400F (6 cores, 12 threads), 16 GB RAM, Windows 11, rustc 1.98.1, release build
- One run on an otherwise idle machine, measured on 2026-12-05.

What each feature costs, from the variant scenes (same machine and conditions, one run each, one feature switched off):

| Scene | Photon pass | Render pass |
|---|---|---|
| `gems` (everything on) | 28.5 s | 31.8 s |
| `gems_no_caustics` | none | 9.6 s |
| `gems_no_dispersion` (1 wavelength instead of 3) | 27.7 s | 11.3 s |
| `gems_no_ssaa` (1 sample per pixel instead of 4) | 27.4 s | 8.1 s |
| `gems_no_absorption` | 27.3 s | 32.1 s |
| `gems_base` (no caustics, no dispersion) | none | 3.2 s |

Gathering photons at each shaded point takes about two thirds of the render pass. Dispersion and supersampling each multiply the number of traced paths, by 3 and by 4. Absorption is nearly free.

## References

Each entry says what the work took from the paper, and where it does something simpler.

1. Turner Whitted. "An improved illumination model for shaded display." *Communications of the ACM* 23(6), 1980, pp. 343–349. https://doi.org/10.1145/358876.358882
   - **Used:** the illumination model I = I<sub>a</sub> + k<sub>d</sub> Σ(N·L<sub>j</sub>) + k<sub>s</sub>S + k<sub>t</sub>T, evaluated over a tree of reflected and transmitted rays. `trace_with_wavelength()` recurses into the reflected ray S and the transmitted ray T and mixes them with `shade_local()`.
   - **Also in the paper:** flipping the normal to face the incoming ray and swapping the indices when leaving an object (`facing_normal`, `ior_src`/`ior_dst`). When there is total internal reflection there is no transmitted ray (`refract()` returns `None`). It also tests rays against a bounding sphere before the object itself, as `BoundingSphere` does here.
   - **Where it differs:** Whitted holds k<sub>s</sub> and k<sub>t</sub> constant but notes they should follow the Fresnel law. Here they do, through Schlick (below).
2. Christophe Schlick. "An inexpensive BRDF model for physically-based rendering." *Computer Graphics Forum* 13(3), 1994, pp. 233–246. https://doi.org/10.1111/1467-8659.1330233
   - **Used:** the approximation of the Fresnel factor in section 4.2, F = F<sub>0</sub> + (1 − F<sub>0</sub>)(1 − cos θ)<sup>5</sup>, in `schlick()`. F<sub>0</sub> comes from the two indices of refraction, and θ is taken on the air side of the surface.
   - **Where it is used:** it is the k<sub>s</sub>/k<sub>t</sub> split between reflected and refracted light in the tracer. In the photon pass, it is the probability that a photon reflects instead of refracting.
3. Stéphane Guy and Cyril Soler. "Graphics gems revisited: fast and physically-based rendering of gemstones." *ACM Transactions on Graphics* 23(3), 2004, pp. 231–238. https://doi.org/10.1145/1015706.1015708
   - **Used:** absorption as the Bouguer–Lambert law with one absorbance per colour channel, R(x) = R(0)e<sup>−rx</sup> (section 3.2), applied to each straight path between internal reflections. That is `transmittance()`, applied with the length of each segment inside the stone.
   - **Where it differs:** the paper derives r, g and b from measured absorbance spectra. Here they are −ln of a chosen transmittance per unit length (see `gems()` in `src/scenes.rs`). The paper also models birefringence and polarization, which this renderer ignores. Every stone has a single index of refraction.
4. Spencer W. Thomas. "Dispersive refraction in ray tracing." *The Visual Computer* 2(1), 1986, pp. 3–8. https://doi.org/10.1007/BF01890982
   - **Used:** describing a stone the way gem references do, by its index at the sodium D line (589 nm) and its dispersion between the B (687 nm) and G (431 nm) lines. These are the `ior` and `dispersion` fields of `Dielectric`. The paper's brilliant cut has the same 57 facets as `brilliant_diamond()` (table, 8 star, 8 crown kite, 16 upper girdle, 8 pavilion kite and 16 lower girdle), not counting the girdle band. The solid angle of a cone that the paper uses for a light's extent, 2π(1 − cos θ), is also how `build_caustics()` sets each photon's power.
   - **Where it differs:** Thomas interpolates the index between those lines; `ior_at()` fits Cauchy's equation through them instead. Thomas splits a ray adaptively at each refracting surface, so that the spread of each part stays small. `trace()` splits every camera ray into a fixed number of wavelength bands up front, which is simpler and costs a constant factor (3× here).
5. Henrik Wann Jensen. "Global illumination using photon maps." *Rendering Techniques '96* (Proceedings of the 7th Eurographics Workshop on Rendering), 1996, pp. 21–30. https://doi.org/10.1007/978-3-7091-7484-5_3
   - **Used:** a separate caustics photon map. It is built by emitting photons towards the specular objects, which are the light cones in `build_caustics()`, and storing them where they land on diffuse surfaces after at least one specular bounce. It is then shown directly through the radiance estimate, the photons' flux divided by the area πr². This is `caustic_light()`.
   - **Where it differs:** Jensen stores photons in a balanced kd-tree and grows a sphere until it holds the N nearest photons. Here photons go into a hashed uniform grid (`PhotonGrid`) and are gathered within a fixed radius. There is no global photon map, so the only indirect light is the caustics.
6. Marcel Tolkowsky. *Diamond Design: A Study of the Reflection and Refraction of Light in a Diamond.* E. & F. N. Spon, London / Spon & Chamberlain, New York, 1919. https://lccn.loc.gov/31013446
   - **Used:** the proportions of the round brilliant in `brilliant_diamond()`: a crown angle of 34°30′, a pavilion angle of 40°45′ and a table 53% of the diameter. Tolkowsky derives the pavilion angle from diamond's critical angle, 24°26′ for n = 2.417, the same index used here. A steep enough pavilion totally reflects light entering through the table, sending it back out the top. That is the brilliance in the hero image.
   - **Where it differs:** Tolkowsky works in a two-dimensional cross-section, following a few rays by hand, whereas this renderer traces every ray in three dimensions. The girdle thickness, the length of the lower girdle facets and the position of the crown's mid ring are this project's own choices.
7. Paul S. Heckbert. "Adaptive radiosity textures for bidirectional ray tracing." *ACM SIGGRAPH Computer Graphics* 24(4) (SIGGRAPH '90), 1990, pp. 145–154. https://doi.org/10.1145/97880.97895
   - **Used:** the notation L(S|D)\*E, which labels each light path by its diffuse and specular bounces, and the two-pass idea. Rays shot from the light handle L S\* D paths, which eye rays can't find. Eye rays then read the result at the first diffuse surface they hit. The caustics map stores only L S⁺ D paths, and the camera pass reads it in `shade_local()`. The paper also points out that rays shot in all directions from a distant light mostly miss what matters, which is the problem the light cones solve.
   - **Where it differs:** Heckbert stores power in adaptive textures on each surface, quadtrees that subdivide where the photons are dense, and splits a light ray at every specular bounce. Here photons are stored as points in a grid, and each one follows a single random path.
8. James Arvo and David Kirk. "Particle transport and image synthesis." *ACM SIGGRAPH Computer Graphics* 24(4) (SIGGRAPH '90), 1990, pp. 63–66. https://doi.org/10.1145/97880.97886
   - **Used:** treating light as particles, with two choices from the paper:
     - Section 3 treats a surface's albedo as the probability that a particle survives the collision. The photon pass uses `reflectivity` that way rather than scaling the photon's power.
     - Section 4 compares following one path with branching a tree. The photon pass follows one path, choosing reflection or refraction with the Fresnel reflectance as the probability. The camera pass branches a Whitted tree, which the paper calls splitting.
   - **Where it differs:** paths are also cut off at a fixed depth, which the paper points out adds bias. With a depth of 12 the light lost this way is small. There is no weight threshold or Russian roulette on low-power photons.
9. Tomas Möller and Ben Trumbore. "Fast, minimum storage ray-triangle intersection." *Journal of Graphics Tools* 2(1), 1997, pp. 21–28. https://doi.org/10.1080/10867651.1997.10487468
   - **Used:** the algorithm itself in `hit_triangle()`, which is Cramer's rule written with cross and dot products: p = d × e₂, det = e₁·p, β = (s·p)/det, q = s × e₁, γ = (d·q)/det and t = (e₂·q)/det. It exits as soon as β or γ falls outside the triangle. It is the paper's two-sided version, with no culling, because refracted rays hit facets from inside the stone.
   - **Where it differs:** the threshold on the determinant is 10⁻⁸; the paper uses 10⁻⁶.
10. Guy L. Steele Jr., Doug Lea and Christine H. Flood. "Fast splittable pseudorandom number generators." *Proceedings of the 2014 ACM International Conference on Object Oriented Programming Systems Languages & Applications* (OOPSLA '14), 2014, pp. 453–472. https://doi.org/10.1145/2660193.2660195
    - **Used:** SplitMix64 in `Rng::next_f32()`. The state advances by GOLDEN_GAMMA, 0x9E3779B97F4A7C15, the odd integer closest to 2⁶⁴/φ. Each output goes through David Stafford's Mix13 variant of the MurmurHash3 finalizer (`mix64variant13` in the paper), with the same shifts and constants. The paper builds a double from the top 53 bits; `next_f32()` builds an f32 the same way from the top 24.
    - **Where it differs:** there is no `split()`. The photon pass is single-threaded with one generator. Splitting it per thread is how the photon pass could be parallelised.

## Video and poster

- Video (5 minutes): [`video/Main Timeline.mp4`](https://github.com/sk4rm/sjsu-cs116a-rays/blob/final/video/Main%20Timeline.mp4) (also uploaded to Canvas). The three spinning diagrams in it (dispersion, light cones, photon grid) are rendered by `video/*_spin.swift`, e.g. `swift video/photongrid_spin.swift video/photongrid_spin.mp4`.
- Poster: [`poster/poster.pdf`](poster/poster.pdf), built from the instructor's template by `poster/make_poster_pptx.py` (source: `poster/poster.pptx`)

## Assets and credits

The gem meshes are generated in code, so the gem scenes use no external assets. Everything in `assets/` comes from earlier assignments and is only used by the `earth` scene or by older code:

- `assets/earth-map.jpg`: NASA Blue Marble Next Generation (NASA Earth Observatory), public domain.
- `assets/chicken_tris.obj`, `assets/chicken_quads.obj`: "Chicken" by jeremy, CC-BY, via Poly Pizza.
- `assets/vase.obj`, `assets/cylinder_*.obj`, `assets/floor.obj`: made by the author.
