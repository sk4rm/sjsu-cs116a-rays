use std::{error::Error, time::Instant};

use scenes::GemFeatures;

mod camera;
mod color;
mod dielectric;
mod film;
mod light;
mod material;
mod ray;
mod render;
mod scenes;
mod shapes;
mod utils;

fn main() -> Result<(), Box<dyn Error>> {
    let scene_name = std::env::args().nth(1).unwrap_or("caustics".to_owned());

    let (mut scene, mut film) = match scene_name.as_str() {
        "earth" => scenes::earth()?,
        "mirror" => scenes::mirror_sphere(),
        "glass" => scenes::glass_sphere(),
        "tinted" => scenes::tinted_sphere(),
        "opaque" => scenes::gems_opaque(),
        "gems" => scenes::gems(),
        // The hero scene with features switched off, for before-and-after pairs.
        "gems_base" => scenes::gems_with(GemFeatures {
            dispersion: false,
            caustics: false,
            ..GemFeatures::ALL
        }),
        "gems_no_dispersion" => scenes::gems_with(GemFeatures {
            dispersion: false,
            ..GemFeatures::ALL
        }),
        "gems_no_caustics" => scenes::gems_with(GemFeatures {
            caustics: false,
            ..GemFeatures::ALL
        }),
        "gems_no_ssaa" => scenes::gems_with(GemFeatures {
            ssaa: false,
            ..GemFeatures::ALL
        }),
        "gems_no_absorption" => scenes::gems_with(GemFeatures {
            absorption: false,
            ..GemFeatures::ALL
        }),
        "handout_gems" => scenes::handout_gems(),
        "prism" => scenes::prism(),
        "caustics" => scenes::caustics(),
        _ => return Err(format!("unknown scene '{scene_name}'").into()),
    };

    // Photon pass
    let start = Instant::now();
    scene.build_caustics();
    println!(
        "{scene_name} took {:.2} ms to shoot photons.",
        start.elapsed().as_secs_f32() * 1000.0
    );

    // Render pass
    let start = Instant::now();
    scene.render(&mut film);
    println!(
        "{scene_name} took {:.2} ms to render.",
        start.elapsed().as_secs_f32() * 1000.0
    );

    film.save_to_image(format!("renders/{scene_name}.png").as_str())?;

    Ok(())
}
