use std::error::Error;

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

/// Renders the scene named by the first argument to `renders/<name>.png`.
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
        _ => {
            return Err(format!(
                "unknown scene '{name}', expected: earth, mirror, glass, tinted, opaque, gems, fire, diamond-plain, diamond-fire"
            )
            .into());
        }
    };

    scene.render(&mut film);
    film.save_to_image(&format!("renders/{name}.png"))?;

    Ok(())
}
