mod gl;
mod types;
mod app;

use anyhow::Result;

fn main() -> Result<()> {
    let mut app = app::init::<gl::Backend, _>("rust-sdl3 demo", 1280, 720)?;
    app.load_object("resources/obj/tommy/tommy.obj")?;
    while app.iterate() {}
    Ok(())
}