//! Port of src/render/shipFlagPass.js: a ship's flag of cloth at her masthead, streaming downwind. The hosts choose
//! which flags fly and where (dfo-hosts `sea::flags::flags_frame`); this pass takes them as plain numbers and asks a
//! painter for a flag's picture the first time its key is drawn (dfo-ui-cards `heraldry::flag::flag_image`).
//! Draw it at [`crate::Stage::Opaque`]: it writes depth and needs the frame's group 0 bound, as every stage has it.

use std::collections::HashMap;

use crate::banner::banner_clock;
use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// The quads along the fly and down the hoist.
pub const FLAG_COLS: u32 = 12;
pub const FLAG_ROWS: u32 = 3;
/// The most flags a frame draws.
pub const FLAGS_MAX: usize = 24;
/// The canvas a flag is drawn on, pixels wide (two thirds as tall).
pub const FLAG_TEX_W: u32 = 96;
/// A flag that would not paint is asked again this long on (s), never every frame.
pub const FLAG_REPAINT_S: f64 = 5.0;
/// How far a dead calm bends the fly down toward the staff (radians at its free edge).
pub const FLAG_SLACK_BEND: f32 = 0.9;
/// The wave's cycles a second and its waves along the cloth (whole over the banners' clock period).
pub const FLAG_WAVE_HZ: f32 = 1.5;
pub const FLAG_WAVES: f32 = 1.6;
/// bannerPass.js BANNER_TEXTURE_IDLE_S: a picture not drawn this long (s) gives its texture back.
pub const BANNER_TEXTURE_IDLE_S: f64 = 120.0;

/// A flag's picture: RGBA8, straight alpha, rows top-down (the canvas's own order; alpha under 0.5 is the shape's cut).
pub struct FlagPicture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// One flag to draw (dfo-hosts `FlagDraw`, in f32).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlagInstance<'a> {
    /// The picture's cache key (`flag_key`).
    pub key: &'a str,
    /// The hoist's top, in the scene (her masthead).
    pub top: [f32; 3],
    /// Her flag node's forward; flattened to the fly by [`fly_of`].
    pub fly: [f32; 3],
    /// Fly and hoist (m).
    pub size: [f32; 2],
    pub phase: f32,
    /// Her SHIP-FADE share, 1 whole.
    pub fade: f32,
}

/// flyOf: the fly's flat direction from a forward, unit, or +z for one that points straight up or down.
pub fn fly_of(forward: [f32; 3]) -> [f32; 3] {
    let f = |v: f32| if v.is_finite() { v } else { 0.0 };
    let (x, z) = (f(forward[0]), f(forward[2]));
    let l = x.hypot(z);
    if l > 1e-4 {
        [x / l, 0.0, z / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

/// flagVertices: (along, down) pairs, two triangles a quad, row by row from the top.
pub fn flag_vertices(cols: u32, rows: u32) -> Vec<f32> {
    let mut out = Vec::with_capacity((cols * rows * 12) as usize);
    for j in 0..rows {
        for i in 0..cols {
            let (u0, u1) = (i as f32 / cols as f32, (i + 1) as f32 / cols as f32);
            let (v0, v1) = (j as f32 / rows as f32, (j + 1) as f32 / rows as f32);
            for [u, v] in [[u0, v0], [u1, v0], [u1, v1], [u0, v0], [u1, v1], [u0, v1]] {
                out.extend_from_slice(&[u, v]);
            }
        }
    }
    out
}

/// A cached picture: its bind group (None while it would not paint), when it was last drawn and when it failed.
struct Cached {
    group: Option<wgpu::BindGroup>,
    seen: f64,
    failed: f64,
}

pub struct FlagClothPass {
    pipeline: wgpu::RenderPipeline,
    tex_layout: wgpu::BindGroupLayout,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    vbuf: wgpu::Buffer,
    count: u32,
    textures: HashMap<String, Cached>,
    drawn: Vec<(wgpu::BindGroup, wgpu::BindGroup)>,
}

impl FlagClothPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let f = wgpu::ShaderStages::FRAGMENT;
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("flag cloth"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: f,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: f,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        // The JS's LINEAR_MIPMAP_LINEAR, LINEAR, clamped.
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let body = include_str!("shaders/flag_cloth.wgsl")
            .replace("FLAG_SLACK_BEND", &format!("{FLAG_SLACK_BEND:.2}"))
            .replace("FLAG_WAVE_HZ", &format!("{FLAG_WAVE_HZ:.2}"))
            .replace("FLAG_WAVES", &format!("{FLAG_WAVES:.2}"));
        let module = shader(device, "flag cloth", &body);
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "flag cloth",
                module: &module,
                layouts: &[frame_layout, &tex_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                })],
                cull: None, // both faces
                depth_write: true,
                depth_compare: wgpu::CompareFunction::Less,
                blend: None,
            },
        );
        let verts = flag_vertices(FLAG_COLS, FLAG_ROWS);
        FlagClothPass {
            pipeline,
            tex_layout,
            layout,
            sampler,
            vbuf: buffer(device, bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX),
            count: verts.len() as u32 / 2,
            textures: HashMap::new(),
            drawn: Vec::new(),
        }
    }

    /// This frame's flags (at most [`FLAGS_MAX`], a non-finite top skipped) at `seconds` (any clock) in a `wind` of
    /// 0..1. `paint` is asked for a key's picture the first time it is drawn, and again [`FLAG_REPAINT_S`] after it
    /// answered None; a picture not drawn for [`BANNER_TEXTURE_IDLE_S`] is let go.
    pub fn set(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        flags: &[FlagInstance],
        seconds: f64,
        wind: f32,
        paint: &mut dyn FnMut(&str) -> Option<FlagPicture>,
    ) {
        self.textures.retain(|_, t| seconds - t.seen <= BANNER_TEXTURE_IDLE_S);
        let clock = banner_clock(seconds);
        let wind = if wind.is_finite() { wind.clamp(0.0, 1.0) } else { 0.0 };
        let mut drawn = Vec::new();
        for f in flags.iter().filter(|f| f.top.iter().all(|v| v.is_finite())).take(FLAGS_MAX) {
            let Some(tex) = self.texture_of(device, queue, f.key, seconds, paint) else { continue };
            let fly = fly_of(f.fly);
            let phase = if f.phase.is_finite() { f.phase } else { 0.0 };
            let cut = 1.0 - if f.fade.is_finite() { f.fade.clamp(0.0, 1.0) } else { 1.0 };
            #[rustfmt::skip]
            let block: [f32; 12] = [
                f.top[0], f.top[1], f.top[2], phase,
                fly[0], fly[1], fly[2], cut,
                clock, wind, f.size[0], f.size[1],
            ];
            drawn.push((tex, uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1));
        }
        self.drawn = drawn;
    }

    fn texture_of(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        key: &str,
        seconds: f64,
        paint: &mut dyn FnMut(&str) -> Option<FlagPicture>,
    ) -> Option<wgpu::BindGroup> {
        if let Some(had) = self.textures.get_mut(key) {
            had.seen = seconds;
            if had.group.is_some() || seconds - had.failed < FLAG_REPAINT_S {
                return had.group.clone();
            }
        }
        let pic =
            paint(key).filter(|p| p.width > 0 && p.height > 0 && p.rgba.len() == (p.width * p.height * 4) as usize);
        let group = pic.map(|p| {
            // Premultiplied as the JS uploads it, so a mip's edge texel does not take the cut's colour.
            let mut rgba = p.rgba;
            for px in rgba.chunks_exact_mut(4) {
                for c in 0..3 {
                    px[c] = ((u32::from(px[c]) * u32::from(px[3]) + 127) / 255) as u8;
                }
            }
            let view = crate::textures::upload_mipped(device, queue, p.width, p.height, &rgba);
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("flag cloth"),
                layout: &self.tex_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            })
        });
        self.textures.insert(key.to_string(), Cached { group: group.clone(), seen: seconds, failed: seconds });
        group
    }

    /// The pictures held (painted or remembered as failed).
    pub fn cached(&self) -> usize {
        self.textures.len()
    }

    /// The flags drawn this frame.
    pub fn drawn(&self) -> usize {
        self.drawn.len()
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.drawn.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.vbuf.slice(..));
        for (tex, group) in &self.drawn {
            pass.set_bind_group(1, tex, &[]);
            pass.set_bind_group(2, group, &[]);
            pass.draw(0..self.count, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cloth_is_two_triangles_a_quad_hoist_first() {
        let v = flag_vertices(FLAG_COLS, FLAG_ROWS);
        assert_eq!(v.len(), (FLAG_COLS * FLAG_ROWS * 12) as usize);
        assert_eq!(&v[..4], &[0.0, 0.0, 1.0 / 12.0, 0.0]);
        assert_eq!(&v[v.len() - 2..], &[11.0 / 12.0, 1.0]);
    }

    #[test]
    fn the_fly_is_flat_and_unit() {
        assert_eq!(fly_of([0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
        assert_eq!(fly_of([3.0, 9.0, 4.0]), [0.6, 0.0, 0.8]);
        assert_eq!(fly_of([f32::NAN, 0.0, -2.0]), [0.0, 0.0, -1.0]);
    }
}
