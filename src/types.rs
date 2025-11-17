use nalgebra_glm as glm;
use anyhow::Result;
use std::{
    collections::HashMap,
    path::Path
};
use sdl3::{
    pixels::PixelFormat,
    image::LoadSurface,
    surface::Surface,
    sys::surface,
};

#[allow(dead_code)]
#[repr(align(16))]
pub struct Uniforms {
    pub model: glm::Mat4,
    pub view: glm::Mat4,
    pub proj: glm::Mat4,
}

pub struct Image {
    pub data: Vec<u8>,
    pub width: i32,
    pub height: i32
}

#[derive(Default)]
pub struct ImageOffset {
    pub index: usize,
    pub offset: usize
}

#[repr(C)]
#[derive(Default)]
pub struct Vertex {
    pub position: glm::Vec3,
    pub normal: glm::Vec3,
    pub tex_coord: glm::Vec2
}

pub type Index = u32;

pub struct Object {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<Index>,
    pub images: Vec<Image>,
    pub image_offsets: Vec<ImageOffset>
}

pub trait RenderObject {
    fn update_uniforms(&self, uniforms: &Uniforms) where Self: Sized;
}

pub trait RenderBackend<RO: RenderObject> {
    fn init(builder: sdl3::video::WindowBuilder, video: &sdl3::VideoSubsystem) -> Result<(Self, sdl3::video::Window)> where Self: Sized;
    fn start(&self);
    fn end(&self, window: &sdl3::video::Window);
    fn render(&self, object: &RO);
    fn on_resize(&self, width: i32, height: i32);
    fn load_object(&self, object: Object) -> Result<RO>;
}

impl Default for Image {
    fn default() -> Self {
        Self{
            data: vec![0xff; 16 * 16 * 4],
            width: 16,
            height: 16
        }
    }
}

impl Image {
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<Image> {
        let mut image = Surface::from_file(path.as_ref())?;
        if image.pixel_format() != PixelFormat::RGBA32 {
            image = image.convert_format(PixelFormat::RGBA32)?;
        }
        unsafe { surface::SDL_FlipSurface(image.raw(), surface::SDL_FLIP_VERTICAL) };
        let (w, h) = image.size();
        Ok(Image {
            data: unsafe { image.without_lock() }.
                unwrap().
                to_vec(),
            width: w as i32,
            height: h as i32,
        })
    }
}

impl Object {
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<Object> {
        let data = obj::from_path(path)?;
        let mut images = Vec::with_capacity(data.mtls.len());
        let image_offsets = if data.mtls.is_empty() {
            images.push(Image::default());
            vec![ImageOffset::default()]
        } else {
            for mtl in &data.mtls {
                if let Ok(image) = Image::from_path(&mtl.map_kd) {
                    images.push(image);
                } else {
                    images.push(Image::default());
                }
            }
            data.use_mtls.into_iter()
                .map(|use_mtl| ImageOffset {
                    index: use_mtl.index,
                    offset: use_mtl.offset
                })
                .collect()
        };
        let (vertices, indices) = optimize_and_convert_geometry(&data.vertices, &data.facets);
        Ok(Object{
            vertices,
            indices,
            images,
            image_offsets,
        })
    }
}

fn optimize_and_convert_geometry(vertices: &obj::Vertices, facets: &Vec<obj::Facet>) -> (Vec<Vertex>, Vec<Index>) {
    let mut facet_map: HashMap<obj::Facet, u32> = HashMap::new();
    let mut next_combined_index = 0;
    let mut combined_index;
    let mut result_vertices = Vec::new();
    let mut result_indices = Vec::new();
    for facet in facets {
        if let Some(&index) = facet_map.get(facet) {
            combined_index = index;
        } else {
            combined_index = next_combined_index;
            facet_map.insert(*facet, combined_index);
            let i_v = facet.v as usize * 3;
            let i_n = facet.n as usize * 3;
            let i_t = facet.t as usize * 2;

            let mut vertex = Vertex::default();
            vertex.position.copy_from_slice(&vertices.v[i_v..i_v+3]);
            if !vertices.n.is_empty() {
                vertex.normal.copy_from_slice(&vertices.n[i_n..i_n+3]);
            }
            if !vertices.t.is_empty() {
                vertex.tex_coord.copy_from_slice(&vertices.t[i_t..i_t + 2])
            }
            result_vertices.push(vertex);
            next_combined_index += 1;
        }
        result_indices.push(combined_index);
    }
    (result_vertices, result_indices)
}