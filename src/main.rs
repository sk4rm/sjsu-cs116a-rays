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
    let (scene, mut film) = scenes::earth()?;
    scene.render(&mut film);
    film.save_to_image("renders/earth.png")?;

    Ok(())
}
