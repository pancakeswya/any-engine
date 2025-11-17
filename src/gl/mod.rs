mod wrap;

use crate::types;
use anyhow::Result;
use glow::HasContext;
use sdl3::video::SwapInterval;
use std::mem::offset_of;

macro_rules! field_size_of {
    ($t:ty, $field:ident) => {{
        let m = core::mem::MaybeUninit::<$t>::uninit();
        let p = unsafe {
            core::ptr::addr_of!((*(&m as *const _ as *const $t)).$field)
        };
        const fn size_of_raw<T>(_: *const T) -> usize {
            core::mem::size_of::<T>()
        }
        size_of_raw(p)
    }};
}

macro_rules! vertex_attribute_f32 {
    ($program: expr, $data_type: expr, $type: ty, $field: ident) => {
        $program.vertex_attribute_f32(
            stringify!($field),
            (field_size_of!($type, $field) / size_of::<f32>()) as i32,
            $data_type,
            false,
            size_of::<$type>() as i32,
            offset_of!($type, $field) as i32,
        )
    };
}

macro_rules! preprocess_shader_sources {
    ($shader: expr $( ,$e:expr)*) => {
            $shader.$(replace(concat!("#include \"", $e, '\"'), include_str!(concat!("shaders/", $e))) )*.as_str()
    };
}

macro_rules! preprocess_shader {
    ($shader: expr) => { preprocess_shader_sources!($shader, "frag_data.glsl") };
}

const SHADER_VERTEX: &'_ str = include_str!("shaders/simple.vert");
const SHADER_FRAGMENT: &'_ str = include_str!("shaders/simple.frag");

#[allow(dead_code)]
pub struct Object {
    vao: wrap::VertexArray,
    vbo: wrap::Buffer,
    ebo: wrap::Buffer,
    ubo: wrap::Buffer,
    textures: Vec<wrap::Texture>,
    texture_offsets: Vec<wrap::TextureOffsets>
}

#[allow(dead_code)]
pub struct Backend {
    context: sdl3::video::GLContext,
    gl: wrap::Context,
    factory: wrap::Factory,
    program: wrap::Program
}

impl types::RenderObject for Object {
    fn update_uniforms(&self, uniforms: &types::Uniforms) where Self: Sized {
        self.ubo.bind();
        self.ubo.update(uniforms);
    }
}

impl types::RenderBackend<Object> for Backend {
    fn init(mut builder: sdl3::video::WindowBuilder, video: &sdl3::VideoSubsystem) -> Result<(Self, sdl3::video::Window)> {
        let window = builder.opengl().build()?;

        let attr = video.gl_attr();
        attr.set_context_profile(sdl3::video::GLProfile::Core);
        attr.set_context_version(3, 3);
        attr.set_context_flags()
            .forward_compatible()
            .set();
        let context = window.gl_create_context()?;
        window.gl_make_current(&context)?;
        video.gl_set_swap_interval(SwapInterval::VSync)?;

        let (gl, factory) = wrap::init(video);
        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.active_texture(glow::TEXTURE0);
        }
        let program = factory.create_program(&[
            (glow::VERTEX_SHADER, preprocess_shader!(SHADER_VERTEX)),
            (glow::FRAGMENT_SHADER, preprocess_shader!(SHADER_FRAGMENT))
        ])?;
        Ok((Self{
            gl,
            context,
            factory,
            program
        }, window))
    }

    fn start(&self) {
        unsafe {
            self.gl.clear_color(0.0, 0.0, 0.0, 1.0);
            self.gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
        }
    }

    fn end(&self, window: &sdl3::video::Window) {
        window.gl_swap_window();
    }

    fn render(&self, object: &Object) {
        let mut prev_offset = 0;
        for &wrap::TextureOffsets{index, offset} in &object.texture_offsets {
            object.textures[index].bind();
            unsafe {
                self.gl.draw_elements(
                    glow::TRIANGLES,
                    (offset - prev_offset) as i32,
                    glow::UNSIGNED_INT,
                    (prev_offset * size_of::<u32>()) as i32
                );
            }
            prev_offset = offset;
        }
    }

    fn on_resize(&self, width: i32, height: i32) {
        unsafe { self.gl.viewport(0, 0, width, height) }
    }

    fn load_object(&self, object: types::Object) -> Result<Object> {
        let vao = self.factory.create_vertex_array()?;
        vao.bind();

        let ebo = self.factory.create_buffer(glow::ELEMENT_ARRAY_BUFFER)?;
        ebo.bind();
        ebo.write(object.indices.as_slice(), glow::STATIC_DRAW);

        let vbo = self.factory.create_buffer(glow::ARRAY_BUFFER)?;
        vbo.bind();
        vbo.write(object.vertices.as_slice(), glow::STATIC_DRAW);

        vertex_attribute_f32!(self.program, glow::FLOAT, types::Vertex, position)?;
        vertex_attribute_f32!(self.program, glow::FLOAT, types::Vertex, normal)?;
        vertex_attribute_f32!(self.program, glow::FLOAT, types::Vertex, tex_coord)?;

        let ubo = self.factory.create_buffer(glow::UNIFORM_BUFFER)?;
        ubo.bind();
        ubo.allocate(size_of::<types::Uniforms>() as i32, glow::DYNAMIC_DRAW);
        let ubo_index = self.program.uniform_block("ubo", 0)?;
        ubo.bind_base(ubo_index);

        let mut textures = Vec::with_capacity(object.images.len());
        for image in &object.images {
            let texture = self.factory.create_texture(glow::RGBA, image)?;
            textures.push(texture);
        }
        Ok(Object{
            vao,
            vbo,
            ebo,
            ubo,
            textures,
            texture_offsets: object.image_offsets,
        })
    }
}