# rays

A ray tracer written from scratch in Rust. The final project renders cut gemstones: recursive reflection and refraction, Fresnel reflectance, total internal reflection, absorption inside the stone, a procedurally generated brilliant cut, and dispersion.

![Three brilliant-cut stones with dispersion](renders/hero.png)

## Build and run

Needs Rust 1.88 or later (edition 2024 with `if let` chains); it was built with 1.98. From a clean clone:

```bash
cargo run --release -- gems
```

The argument names a scene and the image is written to `renders/<name>.png`. Rendering uses every CPU thread; set `RAYON_NUM_THREADS` to use fewer.

| Scene | What it renders |
| --- | --- |
| `earth` | Stage four: textured Earth, moon and chicken (the default with no argument) |
| `mirror` | A mirror sphere on the floor |
| `glass` | A glass sphere showing the scene behind it inverted |
| `tinted` | The same sphere in blue glass |
| `opaque` | Three brilliant cuts with matte materials |
| `gems` | Sapphire, diamond and emerald, refractive |
| `fire` | The same with dispersion |
| `diamond-plain`, `diamond-fire` | The diamond up close, without and with dispersion |
| `hero` | `fire` at 1920 x 1080 with 36 samples per pixel |

Run the tests with:

```bash
cargo test
```

Each file's tests sit at the bottom of that file and are written to read as usage examples.

## Techniques and where they live

<!-- TODO: add the lecture each technique comes from. -->

| Technique | File | Entry point |
| --- | --- | --- |
| Recursive ray tracing | `src/render.rs` | `Scene::trace` |
| Mirror reflection | `src/optics.rs` | `reflect` |
| Refraction and total internal reflection | `src/optics.rs` | `refract` |
| Fresnel reflectance | `src/optics.rs` | `schlick` |
| Beer-Lambert absorption | `src/optics.rs` | `transmittance`, `absorption_for` |
| Front and back faces | `src/shapes/mod.rs` | `Hit::facing` |
| Procedural brilliant cut | `src/shapes/gem.rs` | `BrilliantCut::mesh` |
| Stratified, jittered sampling | `src/sampling.rs` | `jittered_offsets` |
| Multithreading | `src/render.rs` | `Scene::render` |
| Bounding-sphere culling | `src/shapes/polymesh.rs` | `BoundingSphere::is_missed_by` |
| Tinted shadows (approximation, no caustics) | `src/render.rs` | `Scene::light_reaching` |
| Wavelength-dependent index of refraction | `src/material.rs` | `Dielectric::ior_at` |
| Wavelength to RGB | `src/spectrum.rs` | `rgb_response` |
| Dispersion | `src/render.rs` | `Scene::trace_dispersed` |

`TUTORIAL.md` walks through the build step by step, with the code and the reasoning at each commit. `DEVLOG.md` is the short version, with a table of where the branch differs from the build guide.

## Images

**Before and after, same camera.** Matte stones, then refractive ones.

| `opaque` | `gems` |
| --- | --- |
| ![Matte stones](renders/opaque.png) | ![Refractive stones](renders/gems.png) |

**Dispersion off and on, same camera.**

| `diamond-plain` | `diamond-fire` |
| --- | --- |
| ![Diamond without dispersion](renders/diamond-plain.png) | ![Diamond with dispersion](renders/diamond-fire.png) |

**A bug and its fix.** On the left the surface normal is not flipped when a ray leaves a stone, so Snell's law is applied with the normal pointing the wrong way. The fix is `Hit::facing` in `src/shapes/mod.rs`, which turns the normal against the ray. This image was produced by removing that flip on purpose.

| Normal not flipped on exit | Fixed |
| --- | --- |
| ![Bug](renders/bug-normal-not-flipped.png) | ![Fixed](renders/gems.png) |

## Measurement

Render time of the `gems` scene at 1 thread against all threads.

| Threads | Time |
| --- | --- |
| 1 | 22.1 s |
| 12 | 3.7 s (two runs: 3.6 s and 3.7 s) |

- Resolution: 960 x 540
- Samples per pixel: 16, no dispersion
- Geometry: 340 triangles (three stones of 110, five light panels of 2) and one infinite plane
- Hardware: Intel Core i5-12400F, 6 cores and 12 threads
- Speed-up: about 6 times, matching the 6 physical cores
- For comparison, the same scene without the bounding-sphere test took 86.9 s on 1 thread and 16.0 s on 12, so the culling alone is about 4 times faster
- Command: `RAYON_NUM_THREADS=1 cargo run --release -- gems`

## Limitations

- Shadows of transparent stones are dimmed and tinted along a straight line. There are no caustics.
- Light panels are visible directly and in reflections but do not illuminate diffuse surfaces. Two point lights do that.
- Sapphire and emerald are birefringent in reality. Each is rendered with a single index of refraction.
- Colours are written without gamma correction or tone mapping and are clamped at white.

## References

1. Turner Whitted. "An improved illumination model for shaded display." *Communications of the ACM* 23(6), 343-349, 1980. DOI [10.1145/358876.358882](https://doi.org/10.1145/358876.358882). The recursive `trace` and its tree of reflected and refracted rays.
2. Christophe Schlick. "An Inexpensive BRDF Model for Physically-based Rendering." *Computer Graphics Forum* 13(3), 233-246, 1994. DOI [10.1111/1467-8659.1330233](https://doi.org/10.1111/1467-8659.1330233). The `schlick` reflectance function.
3. Stéphane Guy and Cyril Soler. "Graphics gems revisited: fast and physically-based rendering of gemstones." *ACM Transactions on Graphics* 23(3), 231-238, 2004. DOI [10.1145/1015706.1015708](https://doi.org/10.1145/1015706.1015708). The stone model: index, absorption, convex facet geometry.
4. Spencer W. Thomas. "Dispersive refraction in ray tracing." *The Visual Computer* 2(1), 3-8, 1986. DOI [10.1007/BF01890982](https://doi.org/10.1007/BF01890982). Wavelength-dependent refraction.
5. Chris Wyman, Peter-Pike Sloan and Peter Shirley. "Simple Analytic Approximations to the CIE XYZ Color Matching Functions." *Journal of Computer Graphics Techniques* 2(2), 1-11, 2013. No DOI; <https://jcgt.org/published/0002/02/01/>. The fits in `src/spectrum.rs`.

Cut proportions follow Tolkowsky's (table 53%, crown 34.5 degrees, pavilion 40.75 degrees) with the star and lower-girdle lengths from T. S. Hemphill et al., "Modeling the Appearance of the Round Brilliant Cut Diamond: An Analysis of Brilliance", *Gems & Gemology* 34(3), 158-183, 1998.

## Video

<!-- TODO: link the video here. -->
