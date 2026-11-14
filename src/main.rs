use std::{error::Error, time::Instant};

mod camera;
mod color;
mod film;
mod light;
mod material;
mod optics;
mod ray;
mod render;
mod sampling;
mod scenes;
mod shapes;
mod spectrum;

const SCENE_NAMES: &str =
    "earth, mirror, glass, tinted, opaque, gems, fire, diamond-plain, diamond-fire, hero";

/// Renders the scene named by the first argument to `renders/<name>.png`.
///
/// Set the `RAYON_NUM_THREADS` environment variable to limit the number of threads.
fn main() -> Result<(), Box<dyn Error>> {
    let name = std::env::args().nth(1).unwrap_or("earth".to_owned());

    let (scene, mut film) = match name.as_str() {
        "earth" => scenes::earth()?,
        "mirror" => scenes::mirror_sphere(),
        "glass" => scenes::glass_sphere(),
        "tinted" => scenes::tinted_sphere(),
        "opaque" => scenes::opaque_stones(),
        "gems" => scenes::refractive_stones(),
        "fire" => scenes::dispersive_stones(),
        "diamond-plain" => scenes::diamond_plain(),
        "diamond-fire" => scenes::diamond_fire(),
        "hero" => scenes::hero(),
        _ => return Err(format!("unknown scene '{name}', expected one of: {SCENE_NAMES}").into()),
    };

    let start = Instant::now();
    scene.render(&mut film);
    println!(
        "{name}: {} x {}, {} samples per pixel, {} threads, {:.1} s",
        film.width(),
        film.height(),
        scene.sample_grid * scene.sample_grid,
        rayon::current_num_threads(),
        start.elapsed().as_secs_f32(),
    );

    film.save_to_image(&format!("renders/{name}.png"))?;

    Ok(())
}
