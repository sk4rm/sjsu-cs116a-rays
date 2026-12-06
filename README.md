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
| `caustics` | A glass ball focusing light onto the floor (the photon-mapping test scene) | `renders/caustics.png` |
| `prism` | A slit of white light split into its spectrum by a flint-glass prism (the dispersion test scene) | `renders/prism.png` |
| `opaque` | The gem mesh with opaque materials, used to check the facet geometry | `renders/opaque.png` |
| `glass`, `tinted` | Steps on the way: a clear glass ball (refraction and Fresnel), then tinted glass (absorption) | `renders/<scene>.png` |
| `mirror`, `earth` | From earlier assignments: a mirror ball (reflection), and a textured earth with an OBJ chicken | `renders/<scene>.png` |

## Course material it builds on

- **Refraction:** Snell's law, Schlick's approximation to Fresnel reflectance, total internal reflection, and Beer–Lambert absorption for the stone colours.
- **Meshes and mesh rendering:** the brilliant cut is a procedurally built flat-faceted triangle mesh with no vertex normals, so every facet is a plane. Meshes are skipped early with a bounding sphere.
- **Sampling:** 2×2 supersampling per pixel for anti-aliasing, several wavelength samples per ray for dispersion, and random sampling for photon emission and the reflect-or-refract choice in the photon pass.
- **Stretch goals:** dispersion (an index of refraction per wavelength) and caustics on the floor via photon mapping.

## What is new for the final project

The project starts from the renderer built in earlier assignments, which is the `main` branch: the camera, rays, spheres, planes, OBJ triangle meshes, texture mapping, Lambert and Blinn–Phong shading, and shadows. Everything from reflection onwards (14 Nov to 5 Dec 2026) is on the `final` branch. `git diff main final` shows it: over 1,700 lines added across 17 source files. That covers:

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
- **Bug and fix:** TODO: name the before and after images and explain the cause and the fix.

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

## Video and poster

- Video (5 minutes): TODO: Canvas link
- Poster: TODO: `poster.pdf`

## Assets and credits

The gem meshes are generated in code, so the gem scenes use no external assets. Everything in `assets/` comes from earlier assignments and is only used by the `earth` scene or by older code:

- `assets/earth-map.jpg`: NASA Blue Marble Next Generation (NASA Earth Observatory), public domain.
- `assets/chicken_tris.obj`, `assets/chicken_quads.obj`: "Chicken" by jeremy, CC-BY, via Poly Pizza.
- `assets/vase.obj`, `assets/cylinder_*.obj`, `assets/floor.obj`: made by the author.
