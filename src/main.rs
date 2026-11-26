use std::error::Error;

mod camera;
mod color;
mod film;
mod light;
mod material;
mod ray;
mod render;
mod scenes;
mod shapes;

fn main() -> Result<(), Box<dyn Error>> {
    let scene_name = std::env::args().nth(1).unwrap_or("gems".to_owned());

    let (scene, mut film) = match scene_name.as_str() {
        "earth" => scenes::earth()?,
        "mirror" => scenes::mirror_sphere(),
        "glass" => scenes::glass_sphere(),
        "tinted" => scenes::tinted_sphere(),
        "opaque" => scenes::gems_opaque(),
        "gems" => scenes::gems(),
        _ => return Err(format!("unknown scene '{scene_name}'").into()),
    };

    scene.render(&mut film);
    film.save_to_image(format!("renders/{scene_name}.png").as_str())?;

    Ok(())
}
