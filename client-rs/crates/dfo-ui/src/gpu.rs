//! Draws a frame's [`Quads`] with wgpu over what the target already holds (the 3D frame), with its own pipeline and
//! WGSL (`ui.wgsl`). The device is dfo-render's [`Gpu`]; dfo-render itself is not touched.

use dfo_render::wgpu::{self, util::DeviceExt};
use dfo_render::Gpu;

use crate::{Quads, TexId};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    pos: [f32; 2],
    uv: [f32; 2],
    color: [f32; 4],
    textured: f32,
}

pub struct UiRenderer {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    /// One bind group a texture, by [`TexId`]; 0 is white, bound for solid quads.
    textures: Vec<wgpu::BindGroup>,
}

impl UiRenderer {
    /// A pipeline for colour targets of `format` (dfo-render's `OFFSCREEN_FORMAT`, or the window surface's).
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> UiRenderer {
        let device = &gpu.device;
        let tex_entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ui texture"),
            entries: &[
                tex_entry(
                    0,
                    wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                ),
                tex_entry(1, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)),
            ],
        });
        // nearest and clamped: classic art at an integer scale stays crisp, and a glyph's cell never bleeds into the next
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("ui"), ..Default::default() });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ui"),
            source: wgpu::ShaderSource::Wgsl(include_str!("ui.wgsl").into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ui"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let blend = wgpu::BlendComponent {
            src_factor: wgpu::BlendFactor::SrcAlpha,
            dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
            operation: wgpu::BlendOperation::Add,
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32],
                })],
            },
            // screen quads draw with culling off, as the JS's 2D pass does
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    // The alpha is source-over (the canvas's): a frame under an opaque world stays opaque, so a
                    // snapshot or a see-through window surface shows the window's own ground, not what is behind it.
                    blend: Some(wgpu::BlendState { color: blend, alpha: wgpu::BlendComponent::OVER }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let mut ui = UiRenderer { pipeline, layout, sampler, textures: Vec::new() };
        ui.upload(gpu, 1, 1, &[255; 4]);
        ui
    }

    /// Uploads an RGBA8 picture, top row first, and answers its id.
    pub fn upload(&mut self, gpu: &Gpu, width: u32, height: u32, rgba: &[u8]) -> TexId {
        assert_eq!(rgba.len(), (width * height * 4) as usize, "RGBA8 is width * height * 4 bytes");
        let tex = gpu.device.create_texture_with_data(
            &gpu.queue,
            &wgpu::TextureDescriptor {
                label: Some("ui"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::LayerMajor,
            rgba,
        );
        self.bind(gpu, &tex.create_view(&Default::default()))
    }

    /// Takes a texture made elsewhere (a frame drawn offscreen, with TEXTURE_BINDING) as a quad picture.
    pub fn bind(&mut self, gpu: &Gpu, view: &wgpu::TextureView) -> TexId {
        self.textures.push(gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ui"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        }));
        TexId(self.textures.len() as u32 - 1)
    }

    /// Draws `quads` in order onto `target` (`width` x `height` pixels), over what it holds, or over `clear` when
    /// given. A quad naming a texture this renderer never made panics.
    pub fn draw(
        &self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        width: u32,
        height: u32,
        quads: &Quads,
        clear: Option<wgpu::Color>,
    ) {
        let (w, h) = (width as f64, height as f64);
        let mut verts = Vec::with_capacity(quads.len() * 6);
        // runs of quads that share a texture, each one draw call
        let mut runs: Vec<(u32, std::ops::Range<u32>)> = Vec::new();
        for q in quads {
            let id = q.tex.map_or(0, |t| t.0);
            assert!((id as usize) < self.textures.len(), "unknown UI texture {id}");
            let [u0, v0, u1, v1] = q.uv.map(|v| v as f32);
            let at = |x: f64, y: f64, u: f32, v: f32| Vertex {
                pos: [(x / w * 2.0 - 1.0) as f32, (1.0 - y / h * 2.0) as f32],
                uv: [u, v],
                color: q.color.map(|c| c.abs() as f32),
                // a negative tint alpha marks the soft arm (Quad::soft)
                textured: match (q.tex.is_some(), q.color[3] < 0.0) {
                    (false, _) => 0.0,
                    (true, false) => 1.0,
                    (true, true) => 2.0,
                },
            };
            let (x0, y0, x1, y1) = (q.x, q.y, q.x + q.w, q.y + q.h);
            let (a, b, c, d) = (at(x0, y0, u0, v0), at(x1, y0, u1, v0), at(x1, y1, u1, v1), at(x0, y1, u0, v1));
            let start = verts.len() as u32;
            verts.extend_from_slice(&[a, b, c, a, c, d]);
            match runs.last_mut() {
                Some((t, r)) if *t == id => r.end = start + 6,
                _ => runs.push((id, start..start + 6)),
            }
        }
        let vbuf = (!verts.is_empty()).then(|| {
            gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("ui quads"),
                contents: bytemuck::cast_slice(&verts),
                usage: wgpu::BufferUsages::VERTEX,
            })
        });
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if let Some(vbuf) = &vbuf {
                pass.set_pipeline(&self.pipeline);
                pass.set_vertex_buffer(0, vbuf.slice(..));
                for (id, range) in runs {
                    pass.set_bind_group(0, &self.textures[id as usize], &[]);
                    pass.draw(range, 0..1);
                }
            }
        }
        gpu.queue.submit([enc.finish()]);
    }
}

/// An offscreen colour target (dfo-render's `OFFSCREEN_FORMAT`) that both renderers can draw into and
/// [`read_rgba`] can read back.
pub fn offscreen_target(gpu: &Gpu, width: u32, height: u32) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ui offscreen"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: dfo_render::OFFSCREEN_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

/// Reads an [`offscreen_target`] back: RGBA8, rows top-down (PNG order).
pub fn read_rgba(gpu: &Gpu, tex: &wgpu::Texture) -> Vec<u8> {
    let size = tex.size();
    let row = size.width * 4;
    let padded = row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ui readback"),
        size: (padded * size.height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = gpu.device.create_command_encoder(&Default::default());
    enc.copy_texture_to_buffer(
        tex.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buf,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(size.height),
            },
        },
        size,
    );
    gpu.queue.submit([enc.finish()]);
    let slice = buf.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.expect("readback map"));
    gpu.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).expect("device poll");
    let data = slice.get_mapped_range().expect("readback range");
    (0..size.height).flat_map(|r| data[(r * padded) as usize..(r * padded + row) as usize].iter().copied()).collect()
}
