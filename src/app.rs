use crate::types::*;
use anyhow::Result;
use nalgebra_glm as glm;
use sdl3::{
    event::Event,
    event::WindowEvent,
    keyboard::Keycode,
};
use std::{
    path::Path,
    time::Instant
};

pub struct App<RB: RenderBackend<RO>, RO: RenderObject> {
    window: sdl3::video::Window,
    event_pump: sdl3::EventPump,
    start_time: Instant,
    renderer: RB,
    render_objects: Vec<RO>
}

impl<RendererType: RenderBackend<RO>, RO: RenderObject> App<RendererType, RO> {
    pub fn load_object<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let object = Object::from_path(path)?;
        let render_object = self.renderer.load_object(object)?;
        self.render_objects.push(render_object);
        Ok(())
    }

    pub fn iterate(&mut self) -> bool {
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => return false,
                Event::Window {
                    win_event: WindowEvent::PixelSizeChanged(w, h), ..
                } => self.renderer.on_resize(w, h),
                _ => {}
            }
        }
        let time = self.start_time.elapsed().as_secs_f32();
        let (width, height) = self.window.size();

        let mut uniforms = Uniforms {
            model: glm::rotate_z(&glm::identity(), time * f32::to_radians(90.0)),
            view: glm::look_at(&glm::vec3(2.0, 2.0, 2.0), &glm::vec3(0.0, 0.0, 0.0), &glm::vec3(0.0, 0.0, 1.0)),
            proj: glm::perspective(width as f32 / height as f32, f32::to_radians(45.0), 0.1, 10.0)
        };
        uniforms.proj[(1, 1)] *= -1.0;

        self.renderer.start();
        for render_object in &self.render_objects {
            render_object.update_uniforms(&uniforms);
            self.renderer.render(render_object);
        }
        self.renderer.end(&self.window);
        true
    }
}

pub fn init<RB: RenderBackend<RO>, RO: RenderObject>(name: &str, w: u32, h: u32) -> Result<App<RB, RO>> {
    let sdl_context = sdl3::init()?;
    let video = sdl_context.video()?;

    let mut builder = video.window(name, w, h);
    builder.resizable()
        .position_centered()
        .high_pixel_density();
    let (renderer, window) = RB::init(builder, &video)?;
    let event_pump = sdl_context.event_pump()?;

    Ok(App{
        window,
        renderer,
        event_pump,
        start_time: Instant::now(),
        render_objects: Vec::new(),
    })
}

