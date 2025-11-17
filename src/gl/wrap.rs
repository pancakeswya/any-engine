use std::rc::Rc;
use anyhow::{Result, anyhow, bail, ensure};
use glow::HasContext;
use crate::types;

pub type Context = Rc<glow::Context>;
pub type TextureOffsets = types::ImageOffset;

pub struct Buffer {
    gl: Context,
    handle: glow::Buffer,
    target: u32
}

impl Drop for Buffer {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_buffer(self.handle);
        }
    }
}

impl Buffer {
    pub fn allocate(&self, len: i32, usage: u32) {
        unsafe {
            self.gl.buffer_data_size(self.target, len, usage);
        }
    }

    pub fn write<T>(&self, data: &[T], usage: u32) {
        unsafe {
            self.gl.buffer_data_u8_slice(
                self.target,
                any_slice_as_u8_slice(data),
                usage,
            );
        }
    }

    pub fn update_as_slice<T>(&self, data: &[T]) {
        unsafe {
            self.gl.buffer_sub_data_u8_slice(
                self.target,
                0,
                any_slice_as_u8_slice(data)
            );
        }
    }

    pub fn update<T>(&self, data: &T) {
        self.update_as_slice(any_as_u8_slice(data));
    }

    pub fn bind(&self) {
        unsafe {
            self.gl.bind_buffer(self.target, Some(self.handle));
        }
    }

    #[allow(unused)]
    pub fn unbind(&self) {
        unsafe {
            self.gl.bind_buffer(self.target, None);
        }
    }

    pub fn bind_base(&self, index: u32) {
        unsafe {
            self.gl.bind_buffer_base(self.target, index, Some(self.handle));
        }
    }
}

pub struct VertexArray {
    gl: Context,
    handle: glow::VertexArray
}

impl Drop for VertexArray {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_vertex_array(self.handle);
        }
    }
}

impl VertexArray {
    pub fn bind(&self) {
        unsafe {
            self.gl.bind_vertex_array(Some(self.handle));
        }
    }

    #[allow(unused)]
    pub fn unbind(&self) {
        unsafe {
            self.gl.bind_vertex_array(None);
        }
    }
}

pub struct Shader {
    gl: Context,
    handle: glow::Shader
}

impl Drop for Shader {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_shader(self.handle);
        }
    }
}

pub struct Program {
    gl: Context,
    handle: glow::Program,
}

impl Drop for Program {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_program(self.handle);
        }
    }
}

impl Program {
    pub fn vertex_attribute_f32(&self,
                        name: &str,
                        size: i32,
                        data_type: u32,
                        normalized: bool,
                        stride: i32,
                        offset: i32) -> Result<u32> {
        unsafe {
            if let Some(index) = self.gl.get_attrib_location(self.handle, name) {
                self.gl.vertex_attrib_pointer_f32(index, size, data_type, normalized, stride, offset);
                self.gl.enable_vertex_attrib_array(index);
                Ok(index)
            } else {
                bail!("Invalid location for program {}", name)
            }
        }
    }


    pub fn uniform_block(&self, name: &str, binding: u32) -> Result<u32> {
        unsafe {
            if let Some(index) = self.gl.get_uniform_block_index(self.handle, name) {
                self.gl.uniform_block_binding(self.handle, index, binding);
                Ok(index)
            } else {
                bail!("Invalid uniform block name {}", name)
            }
        }
    }
}

pub struct Texture {
    gl: Context,
    handle: glow::Texture
}

impl Drop for Texture {
    fn drop(&mut self) {
        unsafe {
            self.gl.delete_texture(self.handle);
        }
    }
}

impl Texture {
    pub fn bind(&self) {
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, Some(self.handle));
        }
    }

    #[allow(unused)]
    pub fn unbind(&self) {
        unsafe {
            self.gl.bind_texture(glow::TEXTURE_2D, None);
        }
    }
}

pub struct Factory {
    gl: Context,
}

impl Factory {
    pub fn create_buffer(&self, target: u32) -> Result<Buffer> {
        let handle = unsafe {
            map_glow_result(self.gl.create_buffer())?
        };
        Ok(
            Buffer{
                gl: self.gl.clone(),
                handle,
                target
            }
        )
    }

    pub fn create_vertex_array(&self) -> Result<VertexArray> {
        let handle = unsafe {
            map_glow_result(self.gl.create_vertex_array())?
        };
        Ok(
            VertexArray{
                gl: self.gl.clone(),
                handle
            }
        )
    }

    fn create_shader(&self, shader_type: u32, shader_source: &str) -> Result<Shader> {
        let handle = unsafe { map_glow_result(self.gl.create_shader(shader_type))? };
        unsafe {
            self.gl.shader_source(handle, shader_source);
            self.gl.compile_shader(handle);
        }
        let success = unsafe { self.gl.get_shader_compile_status(handle) };
        if !success || cfg!(debug_assertions) {
            let log = unsafe { self.gl.get_shader_info_log(handle) };
            if !log.is_empty() {
                println!("Shader '{}' info log:\n{}", shader_type, log);
            }
        }
        ensure!(success, "Failed to build the '{}' shader", shader_type);
        Ok(Shader{
            gl: self.gl.clone(),
            handle
        })
    }

    pub fn create_program(&self, sources: &[(u32, &str)]) -> Result<Program> {
        let handle = unsafe { map_glow_result(self.gl.create_program())? };
        let mut shaders = Vec::with_capacity(sources.len());

        for &(shader_type, shader_source) in sources {
            let shader = self.create_shader(shader_type, shader_source)?;
            unsafe { self.gl.attach_shader(handle, shader.handle); };

            shaders.push(shader);
        }
        unsafe { self.gl.link_program(handle) };
        if !unsafe { self.gl.get_program_link_status(handle) } {
            bail!("{}", unsafe { self.gl.get_program_info_log(handle) });
        }
        unsafe { self.gl.use_program(Some(handle)) };
        Ok(Program{
            gl: self.gl.clone(),
            handle
        })
    }

    pub fn create_texture(&self, format: u32, image: &types::Image) -> Result<Texture> {
        unsafe {
            let handle = map_glow_result(self.gl.create_texture())?;
            self.gl.bind_texture(glow::TEXTURE_2D, Some(handle));
            self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_S, glow::REPEAT as i32);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_WRAP_T, glow::REPEAT as i32);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MIN_FILTER, glow::LINEAR as i32);
            self.gl.tex_parameter_i32(glow::TEXTURE_2D, glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32);
            self.gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                format as i32,
                image.width,
                image.height,
                0,
                format,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(image.data.as_slice()))
            );
            self.gl.generate_mipmap(glow::TEXTURE_2D);
            Ok(Texture{
                gl: self.gl.clone(),
                handle,
            })
        }
    }
}

pub fn init(video: &sdl3::VideoSubsystem) -> (Context, Factory) {
    let loader = |name: &str| match video.gl_get_proc_address(name) {
        Some(f) => f as *const core::ffi::c_void,
        None => std::ptr::null(),
    };
    let gl = unsafe { glow::Context::from_loader_function(loader) };
    println!("GL version: {:?}", gl.version());
    
    let context = Context::new(gl);
    let factory = Factory{gl: context.clone()};
    (context, factory)
}

fn map_glow_result<T>(result: Result<T, String>) -> Result<T> {
    result.map_err(|err| anyhow!(err))
}

fn any_as_u8_slice<T: Sized>(p: &T) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            (p as *const T) as *const u8,
            size_of::<T>(),
        )
    }
}

fn any_slice_as_u8_slice<T: Sized>(p: &[T]) -> &[u8] {
    unsafe {
        core::slice::from_raw_parts(
            p.as_ptr() as *const u8,
            size_of::<T>() * p.len(),
        )
    }
}