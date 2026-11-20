//! The water sheet pass (src/render/waterSurface.js, drawn as renderer.js drawWaterSurfaces draws it: blended, no
//! depth writes, both faces, nudged two depth steps toward the eye over the ground it lies on).

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use crate::scene::{WaterFrame, WaterSheet};

/// waterSurface.js SWELL_TRAINS: [angle off the wind (radians), wavelength (units), share of the amplitude].
pub const SWELL_TRAINS: [[f32; 3]; 3] =
    [[0.0, 48.0, 0.55], [0.54, 31.0, 0.28], [-0.75, 25.6, 0.17]];
/// The trains' g, units a second squared.
pub const SWELL_G: f32 = 9.8;
/// The swell's height at a calm and at a gale.
pub const SWELL_CALM: f32 = 0.05;
pub const SWELL_GALE: f32 = 0.34;
/// WATER_LAYER_UNITS.surface: the sheet's constant depth bias.
pub const SURFACE_BIAS: i32 = -2;

/// swellAmplitude: the swell's height for a wind strength 0..1.
pub fn swell_amplitude(wind_strength: f32) -> f32 {
    SWELL_CALM + (SWELL_GALE - SWELL_CALM) * wind_strength.clamp(0.0, 1.0)
}

/// swellAt: the swell at a world point, the shader's own sum: [height, d/dx, d/dz]. `wind` a unit [x, z].
pub fn swell_at(x: f32, z: f32, t: f32, wind: [f32; 2], amplitude: f32) -> [f32; 3] {
    let mut r = [0.0f32; 3];
    for [ang, len, share] in SWELL_TRAINS {
        let (s, c) = ang.sin_cos();
        let (dx, dz) = (c * wind[0] - s * wind[1], s * wind[0] + c * wind[1]);
        let k = std::f32::consts::TAU / len;
        let w = (SWELL_G * k).sqrt();
        let a = amplitude * share;
        let ph = k * (dx * x + dz * z) - w * t;
        r[0] += a * ph.sin();
        r[1] += a * k * ph.cos() * dx;
        r[2] += a * k * ph.cos() * dz;
    }
    r
}

/// SWELL_GLSL in WGSL, written from SWELL_TRAINS as the JS writes its GLSL.
fn swell_wgsl() -> String {
    let mut s = String::from(
        "fn swell_at(p: vec2<f32>, t: f32, wind: vec2<f32>, amp: f32) -> vec3<f32> {\n  var r = vec3<f32>(0.0);\n",
    );
    for [ang, len, share] in SWELL_TRAINS {
        let k = std::f32::consts::TAU / len;
        let w = (SWELL_G * k).sqrt();
        let (sn, c) = ang.sin_cos();
        s += &format!(
            "  {{ let d = vec2<f32>(({c:.6}) * wind.x - ({sn:.6}) * wind.y, ({sn:.6}) * wind.x + ({c:.6}) * wind.y);\n    \
             let ph = {k:.6} * dot(d, p) - {w:.6} * t; let a = amp * {share:.4};\n    \
             r += vec3<f32>(a * sin(ph), (a * {k:.6} * cos(ph)) * d); }}\n"
        );
    }
    s + "  return r;\n}\n"
}

pub(crate) fn source() -> String {
    include_str!("shaders/water.wgsl").replace("//SWELL", &swell_wgsl())
}

/// The corner table packed as the JS packs uWaterMask (packWaterMask): 8 nibbles a word, 4 words a vec4.
fn pack_mask(corners: &[u8]) -> [[u32; 4]; 8] {
    let mut out = [[0u32; 4]; 8];
    for (i, &c) in corners.iter().enumerate().take(256) {
        out[i >> 5][(i >> 3) & 3] |= (c as u32 & 15) << ((i & 7) * 4);
    }
    out
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SheetUniform {
    model: [f32; 16],
    params: [f32; 4],
    body: [f32; 4],
    mask: [[u32; 4]; 8],
    puddle_layer: [[i32; 4]; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct WaterUniform {
    wind: [f32; 4],
    time: [f32; 4],
    zenith: [f32; 4],
    horizon: [f32; 4],
}

impl WaterUniform {
    fn new(w: &WaterFrame) -> Self {
        WaterUniform {
            wind: [
                w.wind_dir[0],
                w.wind_dir[1],
                w.wind_strength.clamp(0.0, 1.0),
                w.rain.clamp(0.0, 1.0),
            ],
            time: [w.seconds, swell_amplitude(w.wind_strength), 0.0, 0.0],
            zenith: [w.sky_zenith[0], w.sky_zenith[1], w.sky_zenith[2], 0.0],
            horizon: [w.sky_horizon[0], w.sky_horizon[1], w.sky_horizon[2], 0.0],
        }
    }
}

struct GpuSheet {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    index_count: u32,
    group: wgpu::BindGroup,
}

pub(crate) struct WaterPass {
    pipeline: wgpu::RenderPipeline,
    sheet_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    frame_buf: wgpu::Buffer,
    frame_group: wgpu::BindGroup,
    sheets: Vec<GpuSheet>,
}

impl WaterPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        module: &wgpu::ShaderModule,
    ) -> Self {
        let f = wgpu::ShaderStages::FRAGMENT;
        let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let uniform = |binding, visibility| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let sheet_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water sheet"),
            entries: &[
                uniform(0, vf),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: f,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: f,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: f,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let water_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("water frame"),
            entries: &[uniform(0, vf)],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("water"),
            bind_group_layouts: &[Some(frame_layout), Some(&sheet_layout), Some(&water_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("water"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 16,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32],
                })],
            },
            primitive: wgpu::PrimitiveState {
                front_face: wgpu::FrontFace::Cw,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: crate::renderer::DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState {
                    constant: SURFACE_BIAS,
                    slope_scale: 0.0,
                    clamp: 0.0,
                },
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        // The puddle masks as the tile array reads them: linear within the level, over its mips (GRAIN1).
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("puddles"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let frame_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("water frame"),
            contents: bytemuck::bytes_of(&WaterUniform::new(&WaterFrame::default())),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let frame_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water frame"),
            layout: &water_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: frame_buf.as_entire_binding(),
            }],
        });
        WaterPass {
            pipeline,
            sheet_layout,
            sampler,
            frame_buf,
            frame_group,
            sheets: Vec::new(),
        }
    }

    pub(crate) fn set_frame(&self, queue: &wgpu::Queue, w: &WaterFrame) {
        queue.write_buffer(
            &self.frame_buf,
            0,
            bytemuck::bytes_of(&WaterUniform::new(w)),
        );
    }

    pub(crate) fn clear(&mut self) {
        self.sheets.clear();
    }

    /// Upload one sheet; the caller has checked it.
    pub(crate) fn add(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, s: &WaterSheet) {
        let n = s.depths.len();
        if n == 0 || s.indices.is_empty() {
            return;
        }
        let mut verts = Vec::with_capacity(n * 4);
        for i in 0..n {
            verts.extend_from_slice(&s.positions[i * 3..i * 3 + 3]);
            verts.push(s.depths[i]);
        }
        let mut layers = [[-1i32; 4]; 16];
        for (l, p) in s.puddles.iter().enumerate() {
            layers[p.record as usize >> 2][p.record as usize & 3] = l as i32;
        }
        let u = SheetUniform {
            model: s.model,
            params: [
                s.tile_size,
                s.tile_dim as f32,
                if s.open { 1.0 } else { 0.0 },
                s.puddles.len() as f32,
            ],
            body: [s.body_color[0], s.body_color[1], s.body_color[2], 1.0],
            mask: pack_mask(&s.corners),
            puddle_layer: layers,
        };
        let ubuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("water sheet"),
            contents: bytemuck::bytes_of(&u),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let (dim, map) = if s.open {
            (1, vec![0u8])
        } else {
            (s.tile_dim, s.tilemap.clone())
        };
        let tilemap = texture(
            device,
            queue,
            wgpu::TextureFormat::R8Uint,
            dim,
            &[vec![(dim, dim, map)]],
        );
        let puddles: Vec<_> = if s.puddles.is_empty() {
            vec![vec![(1, 1, vec![0u8])]]
        } else {
            s.puddles
                .iter()
                .map(|p| alpha_chain(p.size, &p.alpha))
                .collect()
        };
        let size = puddles[0][0].0;
        let puddle_view = texture(device, queue, wgpu::TextureFormat::R8Unorm, size, &puddles);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("water sheet"),
            layout: &self.sheet_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ubuf.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&tilemap),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::TextureView(&puddle_view),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        let buf = |contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("water"),
                contents,
                usage,
            })
        };
        self.sheets.push(GpuSheet {
            vbuf: buf(bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX),
            ibuf: buf(bytemuck::cast_slice(&s.indices), wgpu::BufferUsages::INDEX),
            index_count: s.indices.len() as u32,
            group,
        });
    }

    pub(crate) fn draw(&self, pass: &mut wgpu::RenderPass) {
        if self.sheets.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(2, &self.frame_group, &[]);
        for s in &self.sheets {
            pass.set_bind_group(1, &s.group, &[]);
            pass.set_vertex_buffer(0, s.vbuf.slice(..));
            pass.set_index_buffer(s.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..s.index_count, 0, 0..1);
        }
    }
}

/// One mask's mip chain, a byte a texel (the RGBA chain's own averaging).
fn alpha_chain(size: u32, alpha: &[u8]) -> Vec<(u32, u32, Vec<u8>)> {
    let rgba: Vec<u8> = alpha.iter().flat_map(|&a| [a, 0, 0, 0]).collect();
    crate::textures::mip_chain(size, size, &rgba)
        .into_iter()
        .map(|(w, h, d)| (w, h, d.chunks(4).map(|c| c[0]).collect()))
        .collect()
}

/// A one-byte-a-texel 2D array texture, one layer per entry of `layers`, each its own mip chain (all the same size).
fn texture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
    size: u32,
    layers: &[Vec<(u32, u32, Vec<u8>)>],
) -> wgpu::TextureView {
    let levels = layers[0].len() as u32;
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("water"),
        size: wgpu::Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: layers.len() as u32,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (layer, chain) in layers.iter().enumerate() {
        for (level, (w, h, data)) in chain.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                data,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(*w),
                    rows_per_image: Some(*h),
                },
                wgpu::Extent3d {
                    width: *w,
                    height: *h,
                    depth_or_array_layers: 1,
                },
            );
        }
    }
    let dimension = if format == wgpu::TextureFormat::R8Uint {
        wgpu::TextureViewDimension::D2
    } else {
        wgpu::TextureViewDimension::D2Array
    };
    tex.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(dimension),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_packs_as_the_js() {
        let mut c = vec![0u8; 256];
        c[0] = 0xf;
        c[9] = 0x3;
        c[255] = 0x8;
        let m = pack_mask(&c);
        assert_eq!(m[0][0], 0xf);
        assert_eq!(m[0][1], 0x3 << 4);
        assert_eq!(m[7][3], 0x8 << 28);
    }

    #[test]
    fn swell_matches_its_derivative() {
        let (w, t, a) = ([0.6, 0.8], 3.0, swell_amplitude(0.5));
        let [h, gx, gz] = swell_at(10.0, -4.0, t, w, a);
        let e = 1e-2;
        let hx = swell_at(10.0 + e, -4.0, t, w, a)[0];
        let hz = swell_at(10.0, -4.0 + e, t, w, a)[0];
        assert!(((hx - h) / e - gx).abs() < 2e-3 && ((hz - h) / e - gz).abs() < 2e-3);
        assert!(swell_wgsl().contains("fn swell_at"));
    }
}
