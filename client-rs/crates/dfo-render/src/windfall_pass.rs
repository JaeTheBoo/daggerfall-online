//! Windfall's particles, drawn (src/render/windfallParticles.js WindfallParticles.draw): the two leaf systems in the
//! season's sheet, then the snow in its flake, each an instanced quad turned in the screen's plane, cut out at 0.5,
//! depth-tested and written, both faces, lit by the flats' light the host hands in (unfogged, as the JS). The
//! simulation is dfo-hosts' `windfall_particles`; this pass takes its instances as plain [`WindfallParticle`]s.
//!
//! The pictures (vendor/windfall/Textures: spring_summer_leaves.png, fall_leaves.png, snowflake.png) are the host's to
//! decode; each goes up once through [`WindfallPass::set_image`], point-filtered and clamped. A system whose picture is
//! not up draws nothing, as in the JS.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// One particle: its place, size, turn (radians) and its sheet's tile (-1: the whole picture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindfallParticle {
    pub at: [f32; 3],
    pub size: f32,
    pub rot: f32,
    pub tile: f32,
}

/// The three pictures (WINDFALL_PICTURES).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindfallSheet {
    SpringSummer = 0,
    Fall = 1,
    Snow = 2,
}

/// A frame's draw: the leaves (both leaf systems) in `sheet`, the snow, the billboards' right and up, the light.
#[derive(Clone, Debug)]
pub struct WindfallFrame<'a> {
    pub sheet: WindfallSheet,
    pub leaves: &'a [WindfallParticle],
    pub snow: &'a [WindfallParticle],
    pub right: [f32; 3],
    pub up: [f32; 3],
    pub light: [f32; 3],
}

/// Floats an instance carries: x, y, z, size, rotation, tile.
const INSTANCE_FLOATS: usize = 6;
/// Two triangles a quad (the JS's strip as a list).
const QUAD: [f32; 12] = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0];

struct Draw {
    sheet: usize,
    first: u32,
    count: u32,
}

/// The pass: [`WindfallPass::set`] each frame, [`WindfallPass::draw`] in the world pass with the frame's group 0 bound.
pub struct WindfallPass {
    layout: wgpu::BindGroupLayout,
    sheet_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    pipeline: wgpu::RenderPipeline,
    quad: wgpu::Buffer,
    sheets: [Option<wgpu::BindGroup>; 3],
    group: Option<wgpu::BindGroup>,
    instances: Option<wgpu::Buffer>,
    draws: Vec<Draw>,
}

impl WindfallPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let f = wgpu::ShaderStages::FRAGMENT;
        let sheet_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("windfall sheet"),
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
        let module = shader(device, "windfall", include_str!("shaders/windfall.wgsl"));
        let corner = wgpu::vertex_attr_array![0 => Float32x2];
        let inst = wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x2];
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "windfall",
                module: &module,
                layouts: &[frame_layout, &layout, &sheet_layout],
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &corner,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: (INSTANCE_FLOATS * 4) as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &inst,
                    }),
                ],
                cull: None,
                depth_write: true,
                depth_compare: wgpu::CompareFunction::Less,
                blend: None,
            },
        );
        // point-filtered, clamped, one level: as the mod imports its pictures
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("windfall"), ..Default::default() });
        WindfallPass {
            layout,
            sheet_layout,
            sampler,
            pipeline,
            quad: buffer(device, bytemuck::cast_slice(&QUAD), wgpu::BufferUsages::VERTEX),
            sheets: [None, None, None],
            group: None,
            instances: None,
            draws: Vec::new(),
        }
    }

    /// setImage: a picture (top-down RGBA8), uploaded once.
    pub fn set_image(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        sheet: WindfallSheet,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) {
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("windfall sheet"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            tex.as_image_copy(),
            rgba,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(width * 4), rows_per_image: Some(height) },
            size,
        );
        let view = tex.create_view(&Default::default());
        self.sheets[sheet as usize] = Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("windfall sheet"),
            layout: &self.sheet_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        }));
    }

    /// The frame's particles. Answers how many will draw (a system with no picture up draws none).
    pub fn set(&mut self, device: &wgpu::Device, f: &WindfallFrame) -> usize {
        self.draws.clear();
        let mut data: Vec<f32> = Vec::new();
        let mut first = 0u32;
        for (sheet, list) in [(f.sheet as usize, f.leaves), (WindfallSheet::Snow as usize, f.snow)] {
            if list.is_empty() || self.sheets[sheet].is_none() {
                continue;
            }
            for p in list {
                data.extend([p.at[0], p.at[1], p.at[2], p.size, p.rot, p.tile]);
            }
            self.draws.push(Draw { sheet, first, count: list.len() as u32 });
            first += list.len() as u32;
        }
        if data.is_empty() {
            self.instances = None;
            return 0;
        }
        let v4 = |a: [f32; 3]| [a[0], a[1], a[2], 0.0];
        let block = [v4(f.right), v4(f.up), v4(f.light)];
        self.group = Some(uniform_group(device, &self.layout, bytemuck::cast_slice(&block)).1);
        self.instances = Some(buffer(device, bytemuck::cast_slice(&data), wgpu::BufferUsages::VERTEX));
        first as usize
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let (Some(inst), Some(group)) = (&self.instances, &self.group) else { return };
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, group, &[]);
        pass.set_vertex_buffer(0, self.quad.slice(..));
        pass.set_vertex_buffer(1, inst.slice(..));
        for d in &self.draws {
            let Some(sheet) = &self.sheets[d.sheet] else { continue };
            pass.set_bind_group(2, sheet, &[]);
            pass.draw(0..6, d.first..d.first + d.count);
        }
    }
}
