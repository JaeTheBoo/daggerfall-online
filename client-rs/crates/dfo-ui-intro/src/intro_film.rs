//! The intro film's whole frame (`src/ui/intro/introLandscape.js` render, `src/ui/intro/introShaders.js`), on wgpu: the sun's shadow map, the
//! sky, the continent and its sea at their own scale, then the city over it (ground and lake, landmarks, houses,
//! trees, birds, the cloud deck), resolved from 4x MSAA, mipmapped for the bloom, and the last pass. WGSL in
//! `intro_film.wgsl` and `intro_film_post.wgsl`.
//!
//! The built city and continent (`src/ui/intro/introCity.js` buildIntroCity, `src/ui/intro/introTamriel.js` buildTamrielField) are the app's to
//! make and hand in as `FilmData`; this crate does not build them. Matrices are made as the JS's `src/world/mat4.js` makes them
//! (GL clip space) and turned to WebGPU's depth range only where they reach the GPU's position output.

use dfo_render::wgpu::util::DeviceExt;
use dfo_render::{wgpu, Gpu};

use crate::intro_cue::{intro_atmosphere_at, intro_camera_at, Land};
use crate::intro_landscape::{
    box_index, deck_cover, deck_order, intro_ground_grid, intro_terrain_grid, passes_at, render_size, tree_mesh, BIRDS,
    BOX, DECK_BAND, GROUND_REACH, ROOF, ROOF_INDEX, SHADOW_HALF, SHADOW_SIZE,
};

pub const FILM_WGSL: &str = include_str!("intro_film.wgsl");
pub const FILM_POST_WGSL: &str = include_str!("intro_film_post.wgsl");

type M4 = [f64; 16];

/// `src/world/mat4.js` multiply: `a * b`, column-major.
pub fn multiply(a: &M4, b: &M4) -> M4 {
    let mut r = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            r[col * 4 + row] = dfo_js::sum((0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]));
        }
    }
    r
}
/// `src/world/mat4.js` perspective (GL clip space).
pub fn perspective(fovy: f64, aspect: f64, near: f64, far: f64) -> M4 {
    let f = 1.0 / (fovy / 2.0).tan();
    let mut o = [0.0; 16];
    o[0] = f / aspect;
    o[5] = f;
    o[10] = (far + near) / (near - far);
    o[11] = -1.0;
    o[14] = (2.0 * far * near) / (near - far);
    o
}
/// `src/world/mat4.js` lookAt (right-handed).
pub fn look_at(eye: [f64; 3], center: [f64; 3], up: [f64; 3]) -> M4 {
    let z0 = [eye[0] - center[0], eye[1] - center[1], eye[2] - center[2]];
    let zl = (z0[0] * z0[0] + z0[1] * z0[1] + z0[2] * z0[2]).sqrt();
    let z = [z0[0] / zl, z0[1] / zl, z0[2] / zl];
    let x0 = [up[1] * z[2] - up[2] * z[1], up[2] * z[0] - up[0] * z[2], up[0] * z[1] - up[1] * z[0]];
    let xl = (x0[0] * x0[0] + x0[1] * x0[1] + x0[2] * x0[2]).sqrt();
    let x = [x0[0] / xl, x0[1] / xl, x0[2] / xl];
    let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
    let dot = |a: [f64; 3]| a[0] * eye[0] + a[1] * eye[1] + a[2] * eye[2];
    [x[0], y[0], z[0], 0.0, x[1], y[1], z[1], 0.0, x[2], y[2], z[2], 0.0, -dot(x), -dot(y), -dot(z), 1.0]
}
/// `src/world/mat4.js` ortho(halfW, halfH, near, far).
pub fn ortho(hw: f64, hh: f64, near: f64, far: f64) -> M4 {
    let mut o = [0.0; 16];
    o[0] = 1.0 / hw;
    o[5] = 1.0 / hh;
    o[10] = -2.0 / (far - near);
    o[14] = -(far + near) / (far - near);
    o[15] = 1.0;
    o
}
/// GL's clip z (-w..w) to WebGPU's (0..w).
pub fn to_wgpu(m: &M4) -> M4 {
    let mut fix = [0.0; 16];
    fix[0] = 1.0;
    fix[5] = 1.0;
    fix[10] = 0.5;
    fix[14] = 0.5;
    fix[15] = 1.0;
    multiply(&fix, m)
}

fn sstep(a: f64, b: f64, v: f64) -> f64 {
    let k = ((v - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The built city and continent, as `src/ui/intro/introBuild.js` hands them to the landscape.
pub struct FilmData {
    pub landmark_positions: Vec<f32>,
    pub landmark_normals: Vec<f32>,
    pub landmark_uvs: Vec<f32>,
    pub landmark_material: Vec<u8>,
    pub landmark_indices: Vec<u32>,
    /// `BUILDING_FLOATS` (14) a house.
    pub buildings: Vec<f32>,
    pub building_count: u32,
    /// `TREE_FLOATS` (4) a tree.
    pub trees: Vec<f32>,
    /// The ground's tiles, n x n (0 water, 1 sand, 2 grass, 3 stone, else open).
    pub ground: Vec<u8>,
    pub plan: Vec<u8>,
    pub cells: u32,
    pub cell_m: f64,
    pub ground_span: f64,
    pub roofs: [[f64; 3]; 6],
    pub field_w: u32,
    pub field_h: u32,
    pub field_rgba: Vec<u8>,
    pub field_border: Vec<u8>,
    /// `fieldColourAt` by the city, 0..255.
    pub far_ground: [f64; 3],
    pub picture: [f64; 2],
    pub unit_m: f64,
    pub byte_m: f64,
    pub shore: f64,
    pub ic: [f64; 2],
    pub rivers: Vec<[f64; 4]>,
    pub cities: Vec<[f64; 2]>,
    pub land: Land,
}

const U_FLOATS: usize = 408;
const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const SAMPLES: u32 = 4;

/// Mips by 2x2 box, as `generateMipmap` makes them.
fn mips(w: u32, h: u32, data: &[u8], ch: usize) -> Vec<(u32, u32, Vec<u8>)> {
    let mut out = vec![(w, h, data.to_vec())];
    while out.last().is_some_and(|l| l.0 > 1 || l.1 > 1) {
        let (pw, ph, prev) = out.last().unwrap();
        let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
        let mut next = vec![0u8; (nw * nh) as usize * ch];
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..ch {
                    let mut s = 0u32;
                    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let sx = (x * 2 + dx).min(pw - 1);
                        let sy = (y * 2 + dy).min(ph - 1);
                        s += prev[((sy * pw + sx) as usize) * ch + c] as u32;
                    }
                    next[((y * nw + x) as usize) * ch + c] = ((s + 2) / 4) as u8;
                }
            }
        }
        out.push((nw, nh, next));
    }
    out
}

fn texture(gpu: &Gpu, levels: &[(u32, u32, Vec<u8>)], format: wgpu::TextureFormat, ch: u32) -> wgpu::TextureView {
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("intro film"),
        size: wgpu::Extent3d { width: levels[0].0, height: levels[0].1, depth_or_array_layers: 1 },
        mip_level_count: levels.len() as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (i, (w, h, data)) in levels.iter().enumerate() {
        gpu.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &tex,
                mip_level: i as u32,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            data,
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * ch), rows_per_image: Some(*h) },
            wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 },
        );
    }
    tex.create_view(&Default::default())
}

fn target(
    gpu: &Gpu,
    w: u32,
    h: u32,
    format: wgpu::TextureFormat,
    samples: u32,
    levels: u32,
    extra: wgpu::TextureUsages,
) -> wgpu::Texture {
    gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("intro film target"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: levels,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | extra,
        view_formats: &[],
    })
}

fn buf(gpu: &Gpu, data: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    // a buffer's size is a multiple of four
    let mut d = data.to_vec();
    d.resize(data.len().div_ceil(4) * 4, 0);
    gpu.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("intro film"), contents: &d, usage })
}
fn f32s(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}
fn vbuf(gpu: &Gpu, v: &[f32]) -> wgpu::Buffer {
    buf(gpu, &f32s(v), wgpu::BufferUsages::VERTEX)
}

struct Mesh {
    vertices: Vec<wgpu::Buffer>,
    index: wgpu::Buffer,
    format: wgpu::IndexFormat,
    count: u32,
}

/// What one pipeline is: its entry points, vertex layouts, blend, depth, and whether it draws colour.
struct PassKind<'a> {
    vs: &'a str,
    fs: Option<&'a str>,
    buffers: Vec<wgpu::VertexBufferLayout<'a>>,
    blend: bool,
    depth_test: bool,
    depth_write: bool,
    shadow: bool,
}

/// The film, uploaded once, drawn a frame at a time.
pub struct IntroFilm {
    layout: wgpu::BindGroupLayout,
    post_layout: wgpu::BindGroupLayout,
    group_tex: [wgpu::TextureView; 6],
    lin: wgpu::Sampler,
    nearest: wgpu::Sampler,
    cmp: wgpu::Sampler,
    sky: wgpu::RenderPipeline,
    ocean: wgpu::RenderPipeline,
    continent: wgpu::RenderPipeline,
    ground_pipe: wgpu::RenderPipeline,
    landmark: wgpu::RenderPipeline,
    house: wgpu::RenderPipeline,
    tree_pipe: wgpu::RenderPipeline,
    bird: wgpu::RenderPipeline,
    deck: wgpu::RenderPipeline,
    landmark_depth: wgpu::RenderPipeline,
    house_depth: wgpu::RenderPipeline,
    post: wgpu::RenderPipeline,
    down: wgpu::RenderPipeline,
    scale: wgpu::RenderPipeline,
    continent_grid: Mesh,
    ground_grid: Mesh,
    landmarks: Mesh,
    body: Mesh,
    roof: Mesh,
    houses: wgpu::Buffer,
    house_count: u32,
    tree: Mesh,
    trees: wgpu::Buffer,
    tree_count: u32,
    shadow: wgpu::TextureView,
    base: Vec<f32>,
    land: Land,
}

const FIELD: usize = 0;
const BORDER: usize = 1;
const GROUND: usize = 2;
const PLAN: usize = 3;
const SHADOW: usize = 4;
const NO_SHADOW: usize = 5;

impl IntroFilm {
    /// Uploads the film's data and builds its pipelines; `out_format` is the format `draw` writes.
    pub fn new(gpu: &Gpu, data: &FilmData, out_format: wgpu::TextureFormat) -> IntroFilm {
        let device = &gpu.device;
        let both = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
        let tex_entry = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: both,
            ty: wgpu::BindingType::Texture {
                sample_type,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let float = wgpu::TextureSampleType::Float { filterable: true };
        let sampler_entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: both,
            ty: wgpu::BindingType::Sampler(ty),
            count: None,
        };
        let uniform_entry = wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: both,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("intro film"),
            entries: &[
                uniform_entry,
                tex_entry(1, float),
                tex_entry(2, float),
                tex_entry(3, float),
                tex_entry(4, float),
                tex_entry(5, wgpu::TextureSampleType::Depth),
                sampler_entry(6, wgpu::SamplerBindingType::Filtering),
                sampler_entry(7, wgpu::SamplerBindingType::Filtering),
                sampler_entry(8, wgpu::SamplerBindingType::Comparison),
            ],
        });
        let post_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("intro film post"),
            entries: &[uniform_entry, tex_entry(1, float), sampler_entry(2, wgpu::SamplerBindingType::Filtering)],
        });
        let clamp = wgpu::AddressMode::ClampToEdge;
        let lin = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("intro film linear"),
            address_mode_u: clamp,
            address_mode_v: clamp,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        let nearest = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("intro film nearest"),
            address_mode_u: clamp,
            address_mode_v: clamp,
            ..Default::default()
        });
        let cmp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("intro film shadow"),
            address_mode_u: clamp,
            address_mode_v: clamp,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        // the textures
        let rgba = wgpu::TextureFormat::Rgba8Unorm;
        let r8 = wgpu::TextureFormat::R8Unorm;
        let field = texture(gpu, &mips(data.field_w, data.field_h, &data.field_rgba, 4), rgba, 4);
        let border = texture(gpu, &mips(data.field_w, data.field_h, &data.field_border, 1), r8, 1);
        let n = (data.ground.len() as f64).sqrt().round() as u32;
        let mut hot = vec![0u8; (n * n * 4) as usize];
        for (i, &t) in data.ground.iter().enumerate() {
            if t < 4 {
                hot[i * 4 + t as usize] = 255;
            }
        }
        let ground = texture(gpu, &[(n, n, hot)], rgba, 4);
        let plan = texture(gpu, &[(data.cells, data.cells, data.plan.clone())], r8, 1);
        let shadow_tex = target(gpu, SHADOW_SIZE, SHADOW_SIZE, DEPTH, 1, 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let shadow = shadow_tex.create_view(&Default::default());
        let none_tex = target(gpu, 1, 1, DEPTH, 1, 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let no_shadow = none_tex.create_view(&Default::default());

        // the meshes
        let mesh = |gpu: &Gpu, vertices: Vec<wgpu::Buffer>, index: Vec<u8>, format, count| Mesh {
            vertices,
            index: buf(gpu, &index, wgpu::BufferUsages::INDEX),
            format,
            count,
        };
        let u32s = |v: &[u32]| v.iter().flat_map(|i| i.to_le_bytes()).collect::<Vec<u8>>();
        let u16s = |v: &[u16]| v.iter().flat_map(|i| i.to_le_bytes()).collect::<Vec<u8>>();
        let cg = intro_terrain_grid(640, 400);
        let continent_grid = mesh(
            gpu,
            vec![vbuf(gpu, &cg.vertices)],
            u32s(&cg.indices),
            wgpu::IndexFormat::Uint32,
            cg.indices.len() as u32,
        );
        let gg = intro_ground_grid(256, GROUND_REACH, 2.3);
        let ground_grid = mesh(
            gpu,
            vec![vbuf(gpu, &gg.vertices)],
            u32s(&gg.indices),
            wgpu::IndexFormat::Uint32,
            gg.indices.len() as u32,
        );
        let material: Vec<f32> = data.landmark_material.iter().map(|&m| m as f32).collect();
        let landmarks = mesh(
            gpu,
            vec![
                vbuf(gpu, &data.landmark_positions),
                vbuf(gpu, &data.landmark_normals),
                vbuf(gpu, &data.landmark_uvs),
                vbuf(gpu, &material),
            ],
            u32s(&data.landmark_indices),
            wgpu::IndexFormat::Uint32,
            data.landmark_indices.len() as u32,
        );
        let bi = box_index();
        let body = mesh(gpu, vec![vbuf(gpu, &BOX)], u16s(&bi), wgpu::IndexFormat::Uint16, bi.len() as u32);
        let roof =
            mesh(gpu, vec![vbuf(gpu, &ROOF)], u16s(&ROOF_INDEX), wgpu::IndexFormat::Uint16, ROOF_INDEX.len() as u32);
        let (tv, ti) = tree_mesh();
        let tree = mesh(gpu, vec![vbuf(gpu, &tv)], u16s(&ti), wgpu::IndexFormat::Uint16, ti.len() as u32);
        let houses = vbuf(gpu, &data.buildings);
        let trees = vbuf(gpu, &data.trees);

        // the pipelines
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("intro film"),
            source: wgpu::ShaderSource::Wgsl(FILM_WGSL.into()),
        });
        let post_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("intro film post"),
            source: wgpu::ShaderSource::Wgsl(FILM_POST_WGSL.into()),
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("intro film"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let post_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("intro film post"),
            bind_group_layouts: &[Some(&post_layout)],
            immediate_size: 0,
        });
        let premult = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let make = |k: PassKind| {
            let targets = [Some(wgpu::ColorTargetState {
                format: SCENE_FORMAT,
                blend: k.blend.then_some(premult),
                write_mask: wgpu::ColorWrites::ALL,
            })];
            let buffers: Vec<Option<wgpu::VertexBufferLayout>> = k.buffers.into_iter().map(Some).collect();
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(k.vs),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(k.vs),
                    compilation_options: Default::default(),
                    buffers: &buffers,
                },
                primitive: Default::default(),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(k.depth_write),
                    depth_compare: Some(if k.depth_test {
                        wgpu::CompareFunction::Less
                    } else {
                        wgpu::CompareFunction::Always
                    }),
                    stencil: Default::default(),
                    // polygonOffset(2, 4)
                    bias: if k.shadow {
                        wgpu::DepthBiasState { constant: 4, slope_scale: 2.0, clamp: 0.0 }
                    } else {
                        Default::default()
                    },
                }),
                multisample: wgpu::MultisampleState {
                    count: if k.shadow { 1 } else { SAMPLES },
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                fragment: k.fs.map(|fs| wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let vl = |stride: u64, step, attrs: &'static [wgpu::VertexAttribute]| wgpu::VertexBufferLayout {
            array_stride: stride,
            step_mode: step,
            attributes: attrs,
        };
        use wgpu::VertexStepMode::{Instance, Vertex};
        const XY: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x2];
        const P0: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
        const N1: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
        const UV2: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![2 => Float32x2];
        const M3: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![3 => Float32];
        const INST: [wgpu::VertexAttribute; 4] =
            wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x2];
        const T1: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x4];
        let house_bufs = || vec![vl(12, Vertex, &P0), vl(14 * 4, Instance, &INST)];
        let pass = |vs, fs, buffers, blend, depth_test, depth_write| PassKind {
            vs,
            fs: Some(fs),
            buffers,
            blend,
            depth_test,
            depth_write,
            shadow: false,
        };
        let sky = make(pass("vs_full", "fs_sky", vec![], false, false, false));
        let ocean = make(pass("vs_plane", "fs_ocean", vec![], false, true, true));
        let continent = make(pass("vs_continent", "fs_continent", vec![vl(8, Vertex, &XY)], false, true, true));
        let ground_pipe = make(pass("vs_ground", "fs_ground", vec![vl(8, Vertex, &XY)], true, true, true));
        let landmark = make(pass(
            "vs_landmark",
            "fs_landmark",
            vec![vl(12, Vertex, &P0), vl(12, Vertex, &N1), vl(8, Vertex, &UV2), vl(4, Vertex, &M3)],
            false,
            true,
            true,
        ));
        let house = make(pass("vs_house", "fs_house", house_bufs(), false, true, true));
        let tree_p =
            make(pass("vs_tree", "fs_tree", vec![vl(12, Vertex, &P0), vl(16, Instance, &T1)], false, true, true));
        let bird = make(pass("vs_bird", "fs_bird", vec![], false, true, true));
        let deck = make(pass("vs_plane", "fs_deck", vec![], true, true, false));
        let landmark_depth = make(PassKind {
            vs: "vs_landmark_depth",
            fs: None,
            buffers: vec![vl(12, Vertex, &P0)],
            blend: false,
            depth_test: true,
            depth_write: true,
            shadow: true,
        });
        let house_depth = make(PassKind {
            vs: "vs_house_depth",
            fs: None,
            buffers: house_bufs(),
            blend: false,
            depth_test: true,
            depth_write: true,
            shadow: true,
        });
        let full = |fs: &str, format| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(fs),
                layout: Some(&post_pl),
                vertex: wgpu::VertexState {
                    module: &post_module,
                    entry_point: Some("vs_full"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &post_module,
                    entry_point: Some(fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let post = full("fs_post", SCENE_FORMAT);
        let down = full("fs_down", SCENE_FORMAT);
        let scale = full("fs_down", out_format);

        // the uniforms every draw starts from
        let mut base = vec![0f32; U_FLOATS];
        let set = |b: &mut Vec<f32>, at: usize, v: &[f64]| {
            for (k, x) in v.iter().enumerate() {
                b[at + k] = *x as f32;
            }
        };
        set(&mut base, 32 + 6 * 4, &[data.picture[0], data.picture[1], data.ic[0], data.ic[1]]);
        set(&mut base, 32 + 7 * 4, &[data.unit_m, data.byte_m, 1.0, data.shore]);
        let nr = data.rivers.len().min(32);
        let nc = data.cities.len().min(80);
        set(&mut base, 32 + 8 * 4, &[0.0, 0.0, nr as f64, nc as f64]);
        set(&mut base, 32 + 9 * 4, &[data.ground_span, data.cell_m, data.cells as f64, GROUND_REACH]);
        let far = data.far_ground.map(|v| v / 255.0);
        set(&mut base, 32 + 10 * 4, &[far[0], far[1], far[2], 1.0]);
        for (k, r) in data.roofs.iter().enumerate() {
            set(&mut base, 96 + k * 4, &[r[0] / 255.0, r[1] / 255.0, r[2] / 255.0, 0.0]);
        }
        for (k, r) in data.rivers.iter().take(32).enumerate() {
            set(&mut base, 120 + k * 4, r);
        }
        for (k, c) in data.cities.iter().take(80).enumerate() {
            set(&mut base, 248 + k * 2, c);
        }

        IntroFilm {
            layout,
            post_layout,
            group_tex: [field, border, ground, plan, shadow.clone(), no_shadow],
            lin,
            nearest,
            cmp,
            sky,
            ocean,
            continent,
            ground_pipe,
            landmark,
            house,
            tree_pipe: tree_p,
            bird,
            deck,
            landmark_depth,
            house_depth,
            post,
            down,
            scale,
            continent_grid,
            ground_grid,
            landmarks,
            body,
            roof,
            houses,
            house_count: data.building_count,
            tree,
            trees,
            tree_count: (data.trees.len() / 4) as u32,
            shadow,
            base,
            land: data.land,
        }
    }

    fn group(&self, gpu: &Gpu, u: &[f32], shadow: usize) -> wgpu::BindGroup {
        let b = buf(gpu, &f32s(u), wgpu::BufferUsages::UNIFORM);
        let t = &self.group_tex;
        let view = |i: usize| wgpu::BindingResource::TextureView(&t[i]);
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("intro film"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: view(FIELD) },
                wgpu::BindGroupEntry { binding: 2, resource: view(BORDER) },
                wgpu::BindGroupEntry { binding: 3, resource: view(GROUND) },
                wgpu::BindGroupEntry { binding: 4, resource: view(PLAN) },
                wgpu::BindGroupEntry { binding: 5, resource: view(shadow) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::Sampler(&self.lin) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::Sampler(&self.nearest) },
                wgpu::BindGroupEntry { binding: 8, resource: wgpu::BindingResource::Sampler(&self.cmp) },
            ],
        })
    }

    fn post_group(&self, gpu: &Gpu, u: &[f32; 12], scene: &wgpu::TextureView) -> wgpu::BindGroup {
        let b = buf(gpu, &f32s(u), wgpu::BufferUsages::UNIFORM);
        gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("intro film post"),
            layout: &self.post_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(scene) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.lin) },
            ],
        })
    }

    fn draw_mesh<'p>(pass: &mut wgpu::RenderPass<'p>, m: &Mesh, instances: Option<(&wgpu::Buffer, u32)>) {
        for (k, v) in m.vertices.iter().enumerate() {
            pass.set_vertex_buffer(k as u32, v.slice(..));
        }
        let n = match instances {
            Some((b, n)) => {
                pass.set_vertex_buffer(m.vertices.len() as u32, b.slice(..));
                n
            }
            None => 1,
        };
        pass.set_index_buffer(m.index.slice(..), m.format);
        pass.draw_indexed(0..m.count, 0, 0..n);
    }

    /// One frame of the film at score time `time` into `out` (`out_format`, `width` x `height` CSS pixels): rendered at
    /// the film's own canvas size (`render_size`), then scaled to `out` as the page scales the canvas.
    pub fn draw(&self, gpu: &Gpu, out: &wgpu::TextureView, time: f64, width: f64, height: f64, reduced: bool) {
        let (w, h) = render_size(width, height);
        let cam = intro_camera_at(self.land, time, width / height, reduced);
        let a = intro_atmosphere_at(time);
        let clock = if reduced { 0.0 } else { time };
        let eye = cam.eye;
        let alt = eye[1].max(1.0);
        let view = look_at([0.0; 3], [cam.aim[0] - eye[0], cam.aim[1] - eye[1], cam.aim[2] - eye[2]], [0.0, 1.0, 0.0]);
        let aspect = width / height;
        let dist_city = (eye[0] * eye[0] + eye[1] * eye[1] + eye[2] * eye[2]).sqrt();
        let passes = passes_at(alt, true, true, a.sun[1]);
        let l = a.sun.map(|v| v * 30000.0);
        let up = if a.sun[1].abs() > 0.98 { [0.0, 0.0, -1.0] } else { [0.0, 1.0, 0.0] };
        let shadow_vp = multiply(&ortho(SHADOW_HALF, SHADOW_HALF, 1000.0, 62000.0), &look_at(l, [0.0; 3], up));

        let mut base = self.base.clone();
        let set = |b: &mut Vec<f32>, at: usize, v: &[f64]| {
            for (k, x) in v.iter().enumerate() {
                b[at + k] = *x as f32;
            }
        };
        set(&mut base, 16, &shadow_vp);
        set(&mut base, 32, &[eye[0], eye[1], eye[2], a.night]);
        set(&mut base, 36, &[a.sun[0], a.sun[1], a.sun[2], a.mist]);
        set(&mut base, 40, &[a.sun_col[0], a.sun_col[1], a.sun_col[2], clock]);
        set(&mut base, 44, &[a.sky_amb[0], a.sky_amb[1], a.sky_amb[2], a.fog_a]);
        set(&mut base, 48, &[a.ground_amb[0], a.ground_amb[1], a.ground_amb[2], a.fog_h]);
        set(&mut base, 52, &[if passes.shadow { 1.0 } else { 0.0 }, a.clouds, 0.0, 0.0]);
        let half = (cam.fov / 2.0).tan();
        set(&mut base, 32 + 11 * 4, &[0.0, 0.0, a.cirrus, 0.0]);
        set(&mut base, 32 + 12 * 4, &[w as f64, h as f64, half * aspect, half]);
        set(&mut base, 32 + 13 * 4, &[view[0], view[4], view[8], 0.0]);
        set(&mut base, 32 + 14 * 4, &[view[1], view[5], view[9], 0.0]);
        set(&mut base, 32 + 15 * 4, &[-view[2], -view[6], -view[10], 0.0]);

        let exag = 1.0 + 7.0 * sstep(80000.0, 2500000.0, alt);
        let vp_far = multiply(&perspective(cam.fov, aspect, (alt * 0.25).max(3000.0), 4e7), &view);
        let vp_city = multiply(
            &perspective(cam.fov, aspect, (alt * 0.004).clamp(0.25, 50000.0), (dist_city * 3.0).max(120000.0)),
            &view,
        );
        let with = |vp: &M4, f: &dyn Fn(&mut Vec<f32>)| {
            let mut u = base.clone();
            set(&mut u, 0, &to_wgpu(vp));
            f(&mut u);
            u
        };

        let device = &gpu.device;
        let mut enc = device.create_command_encoder(&Default::default());

        // the sun's shadow over the city
        if passes.shadow {
            let g = self.group(gpu, &with(&shadow_vp, &|_| {}), NO_SHADOW);
            let mut roof_u = with(&shadow_vp, &|_| {});
            roof_u[32 + 11 * 4] = 1.0;
            let g_roof = self.group(gpu, &roof_u, NO_SHADOW);
            // the depth pass's matrix is the shadow's own (`to_wgpu` of it), not the eye's
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("intro film shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.landmark_depth);
            pass.set_bind_group(0, &g, &[]);
            pass.set_vertex_buffer(0, self.landmarks.vertices[0].slice(..));
            pass.set_index_buffer(self.landmarks.index.slice(..), self.landmarks.format);
            pass.draw_indexed(0..self.landmarks.count, 0, 0..1);
            pass.set_pipeline(&self.house_depth);
            Self::draw_mesh(&mut pass, &self.body, Some((&self.houses, self.house_count)));
            pass.set_bind_group(0, &g_roof, &[]);
            Self::draw_mesh(&mut pass, &self.roof, Some((&self.houses, self.house_count)));
        }

        let levels = 32 - w.max(h).leading_zeros();
        let ms =
            target(gpu, w, h, SCENE_FORMAT, SAMPLES, 1, wgpu::TextureUsages::empty()).create_view(&Default::default());
        let depth = target(gpu, w, h, DEPTH, SAMPLES, 1, wgpu::TextureUsages::empty()).create_view(&Default::default());
        let scene = target(gpu, w, h, SCENE_FORMAT, 1, levels, wgpu::TextureUsages::TEXTURE_BINDING);
        let level = |i: u32| {
            scene.create_view(&wgpu::TextureViewDescriptor {
                base_mip_level: i,
                mip_level_count: Some(1),
                ..Default::default()
            })
        };
        let scene0 = level(0);
        let colour = |load, resolve: bool| wgpu::RenderPassColorAttachment {
            view: &ms,
            depth_slice: None,
            resolve_target: resolve.then_some(&scene0),
            ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
        };
        let depth_clear = || {
            Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                stencil_ops: None,
            })
        };
        let sh = if passes.shadow { SHADOW } else { NO_SHADOW };

        // the sky, then the continent at its own scale
        {
            let g_sky = self.group(gpu, &base, sh);
            let g_ocean = self.group(
                gpu,
                &with(&vp_far, &|u| {
                    u[32 + 7 * 4 + 2] = exag as f32;
                    u[54] = (-25.0 * exag) as f32;
                    u[55] = (alt * 12.0).max(4e5) as f32;
                }),
                sh,
            );
            let g_cont = self.group(
                gpu,
                &with(&vp_far, &|u| {
                    u[32 + 7 * 4 + 2] = exag as f32;
                    u[32 + 8 * 4] = a.borders as f32;
                    u[32 + 8 * 4 + 1] = (a.marker * sstep(300000.0, 1500000.0, alt)) as f32;
                }),
                sh,
            );
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("intro film far"),
                color_attachments: &[Some(colour(wgpu::LoadOp::Clear(wgpu::Color::BLACK), false))],
                depth_stencil_attachment: depth_clear(),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.sky);
            pass.set_bind_group(0, &g_sky, &[]);
            pass.draw(0..3, 0..1);
            if passes.sea {
                pass.set_pipeline(&self.ocean);
                pass.set_bind_group(0, &g_ocean, &[]);
                pass.draw(0..6, 0..1);
            }
            pass.set_pipeline(&self.continent);
            pass.set_bind_group(0, &g_cont, &[]);
            Self::draw_mesh(&mut pass, &self.continent_grid, None);
        }

        // the city over it, depth cleared; resolved at the end
        {
            let g = self.group(gpu, &with(&vp_city, &|_| {}), sh);
            let g_roof = self.group(gpu, &with(&vp_city, &|u| u[32 + 11 * 4] = 1.0), sh);
            let cover = deck_cover(a.deck, alt);
            let decks: Vec<wgpu::BindGroup> = deck_order(eye[1])
                .iter()
                .map(|&y| {
                    self.group(
                        gpu,
                        &with(&vp_city, &|u| {
                            u[54] = y as f32;
                            u[55] = 34000.0;
                            u[32 + 11 * 4 + 1] = cover as f32;
                        }),
                        sh,
                    )
                })
                .collect();
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("intro film city"),
                color_attachments: &[Some(colour(wgpu::LoadOp::Load, true))],
                depth_stencil_attachment: depth_clear(),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &g, &[]);
            if passes.ground {
                pass.set_pipeline(&self.ground_pipe);
                Self::draw_mesh(&mut pass, &self.ground_grid, None);
                if passes.landmarks {
                    pass.set_pipeline(&self.landmark);
                    Self::draw_mesh(&mut pass, &self.landmarks, None);
                }
                if passes.houses {
                    pass.set_pipeline(&self.house);
                    Self::draw_mesh(&mut pass, &self.body, Some((&self.houses, self.house_count)));
                    pass.set_bind_group(0, &g_roof, &[]);
                    Self::draw_mesh(&mut pass, &self.roof, Some((&self.houses, self.house_count)));
                    pass.set_bind_group(0, &g, &[]);
                    pass.set_pipeline(&self.tree_pipe);
                    Self::draw_mesh(&mut pass, &self.tree, Some((&self.trees, self.tree_count)));
                    pass.set_pipeline(&self.bird);
                    pass.draw(0..(BIRDS as u32 * 6), 0..1);
                }
            }
            if passes.deck && alt > DECK_BAND[0] {
                pass.set_pipeline(&self.deck);
                for g in &decks {
                    pass.set_bind_group(0, g, &[]);
                    pass.draw(0..6, 0..1);
                }
            }
        }

        // the bloom's mips
        for i in 1..levels {
            let dst = level(i);
            let (dw, dh) = ((w >> i).max(1), (h >> i).max(1));
            // fs_down reads frag / res: the destination's size
            let g = self.post_group(
                gpu,
                &[dw as f32, dh as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                &level(i - 1),
            );
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("intro film mip"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &dst,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.down);
            pass.set_bind_group(0, &g, &[]);
            pass.draw(0..3, 0..1);
        }

        // the last pass at the canvas's size, then the page's scale to `out`
        let m = vp_city;
        let s = a.sun;
        let sx = m[0] * s[0] + m[4] * s[1] + m[8] * s[2];
        let sy = m[1] * s[0] + m[5] * s[1] + m[9] * s[2];
        let sw = m[3] * s[0] + m[7] * s[1] + m[11] * s[2];
        let front = sw > 0.0;
        let sun_uv = if front { [(sx / sw) * 0.5 + 0.5, (sy / sw) * 0.5 + 0.5] } else { [0.5, 0.5] };
        let vis = if front { sstep(-0.03, 0.04, s[1]) * (1.0 - sstep(80000.0, 400000.0, alt)) } else { 0.0 };
        let pu = [
            w as f64,
            h as f64,
            sun_uv[0],
            sun_uv[1],
            vis,
            if front { a.flare } else { 0.0 },
            clock,
            a.warm,
            a.sun_col[0] * 0.33,
            a.sun_col[1] * 0.33,
            a.sun_col[2] * 0.33,
            0.0,
        ]
        .map(|v| v as f32);
        let all_levels = scene.create_view(&Default::default());
        let g_post = self.post_group(gpu, &pu, &all_levels);
        let canvas = target(gpu, w, h, SCENE_FORMAT, 1, 1, wgpu::TextureUsages::TEXTURE_BINDING);
        let canvas_view = canvas.create_view(&Default::default());
        let full_pass = |enc: &mut wgpu::CommandEncoder,
                         view: &wgpu::TextureView,
                         pipe: &wgpu::RenderPipeline,
                         g: &wgpu::BindGroup| {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("intro film full"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, g, &[]);
            pass.draw(0..3, 0..1);
        };
        full_pass(&mut enc, &canvas_view, &self.post, &g_post);
        let g_scale = self.post_group(
            gpu,
            &[width as f32, height as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            &canvas_view,
        );
        full_pass(&mut enc, out, &self.scale, &g_scale);
        gpu.queue.submit([enc.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrices_are_mat4_js() {
        let p = perspective(std::f64::consts::FRAC_PI_2, 2.0, 1.0, 3.0);
        assert_eq!((p[0], p[5], p[10], p[11], p[14]), (0.5000000000000001, 1.0000000000000002, -2.0, -1.0, -3.0));
        let v = look_at([0.0, 0.0, 5.0], [0.0; 3], [0.0, 1.0, 0.0]);
        assert_eq!(v[14], -5.0);
        let o = ortho(2.0, 4.0, 1.0, 3.0);
        assert_eq!((o[0], o[5], o[10], o[14]), (0.5, 0.25, -1.0, -2.0));
        // GL's near plane (z = -w) lands on WebGPU's 0
        let pv =
            multiply(&to_wgpu(&p), &[1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        let z = -pv[10] + pv[14];
        let w = -pv[11] + pv[15];
        assert!((z / w).abs() < 1e-12);
    }

    #[test]
    fn mips_box_down_to_one() {
        let m = mips(4, 2, &[0, 4, 8, 12, 4, 8, 12, 16], 1);
        assert_eq!(m.len(), 3);
        assert_eq!(m[1], (2, 1, vec![4, 12]));
        assert_eq!(m[2], (1, 1, vec![8]));
    }
}
