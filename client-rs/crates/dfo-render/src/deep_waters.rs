//! Deep Waters' own pass (`src/render/deepWatersRender.js`, Iliac Puddle No More's programs): the seafloor, the
//! surface from above (and its far-plane arm) and from below, the decorations and the fish, the distance fog over the
//! sky's pixels and the look under the sea. WGSL in `shaders/deep_waters.wgsl`.
//!
//! The pass is self-contained, as the JS's is: its own frame uniform (`DeepFrame`), its own textures, its own
//! buffers; the host hands it the camera's matrices and the fog it draws with. It is not wired into
//! [`crate::Renderer`] yet: the world host records it into the frame's pass (see the report's dfo-app wiring).
//!
//! **Departures:** a draw's uniforms ride in a small buffer a draw (the JS sets uniforms between draws); the moving
//! billboards' buffers are made anew each call where the JS keeps one streamed set.

use wgpu::util::DeviceExt;

use crate::camera::Mat4;
use crate::renderer::DEPTH_FORMAT;
use crate::textures::{mip_chain, upload_mipped, upload_rgba};

/// src/world/deepWater/deepWaterLook.js SURFACE_TEXTURE_TILING: the surface texture's repeats over a pixel.
pub const SURFACE_TEXTURE_TILING: f32 = 128.0;
/// src/world/deepWater/deepWaterLook.js SURFACE_SCROLL: _ScrollX, _ScrollY, repeats a second.
pub const SURFACE_SCROLL: [f64; 2] = [0.0225, 0.0375];
/// src/world/deepWater/deepWaterLook.js FLOOR_TEXTURE_WORLD_SCALE.
pub const FLOOR_TEXTURE_WORLD_SCALE: f32 = 5.0 / 32.0;
/// src/world/deepWater/deepWaterLook.js FLOOR_SHADER_DEFAULTS shelfMix and depthGamma.
pub const FLOOR_SHELF_MIX: f32 = 0.55;
pub const FLOOR_DEPTH_GAMMA: f32 = 1.4;
/// UnderwaterDecorationColor: the shader multiplies by its 1.12 (it is a constant in the WGSL).
pub const DECORATION_COLOR: [f32; 4] = [1.12, 1.12, 1.12, 1.0];
/// The cut-out's default (a fish's is 0.1).
pub const DECORATION_CUTOFF: f32 = 0.5;

/// surfaceScrollAt: the surface texture's offset at `seconds`, in repeats.
pub fn surface_scroll_at(seconds: f64) -> [f32; 2] {
    [(SURFACE_SCROLL[0] * seconds) as f32, (SURFACE_SCROLL[1] * seconds) as f32]
}

/// A climate's seafloor colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub sand: [f32; 3],
    pub mid: [f32; 3],
    pub deep: [f32; 3],
    pub swamp: [f32; 3],
}

/// The underside's look (surfaceLook's values while the eye is under).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Underside {
    pub color: [f32; 4],
    pub fog_color: [f32; 3],
    pub alpha: f32,
    pub horizon: [f32; 3],
    pub fade_start: f32,
    pub fade_end: f32,
    pub column_fog_strength: f32,
}

/// UNDER-LOOK's uniforms (src/world/underwater/underwaterLook.js underwaterLookUniforms, dfo-terrain `underwater::look`),
/// the sea's height, the shafts' march and the clock.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UnderLook {
    pub keep: [f32; 3],
    pub body: [f32; 3],
    pub sun_w: [f32; 3],
    pub shaft: [f32; 3],
    pub sea_y: f32,
    pub reach: f32,
    pub seconds: f32,
}

/// One frame of the pass: the camera, the world's fog, the Deep Waters fog (renderer.setWaterFog's five vec4s), the
/// column's and the surfaces' look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeepFrame {
    pub view: Mat4,
    pub proj: Mat4,
    pub cam_pos: [f32; 3],
    pub fog_color: [f32; 3],
    /// 0 off, 1 linear, 2 exp, 3 exp2.
    pub fog_mode: u32,
    pub fog_density: f32,
    pub fog_range: [f32; 2],
    pub dw_fog: [[f32; 4]; 5],
    /// While the camera is over the sea and the surfaces are drawn.
    pub column_on: bool,
    pub sea_y: f32,
    pub top_color: [f32; 4],
    pub top_vision: f32,
    pub top_depth_write: bool,
    pub surface_scroll: [f32; 2],
    pub scene_tint: [f32; 4],
    pub underwater: bool,
    pub lift_y: f32,
    pub under: Underside,
    /// The look under the sea, while the eye is under it.
    pub look: Option<UnderLook>,
}

impl Default for DeepFrame {
    fn default() -> Self {
        DeepFrame {
            view: crate::IDENTITY,
            proj: crate::IDENTITY,
            cam_pos: [0.0; 3],
            fog_color: [0.0; 3],
            fog_mode: 0,
            fog_density: 0.0,
            fog_range: [0.0; 2],
            dw_fog: [[0.0; 4]; 5],
            column_on: false,
            sea_y: 0.0,
            top_color: [1.0; 4],
            top_vision: 1.0,
            top_depth_write: false,
            surface_scroll: [0.0; 2],
            scene_tint: [1.0, 1.0, 1.0, 0.0],
            underwater: false,
            lift_y: 0.0,
            under: Underside::default(),
            look: None,
        }
    }
}

/// drawSkyFog's rays: per unit of eye depth, the view ray at the viewport's centre and its change per NDC unit
/// across and up (the projection's mirror and any off-centre shift included).
pub fn view_rays(v: &Mat4, p: &Mat4) -> [[f32; 3]; 3] {
    let right = [v[0], v[4], v[8]];
    let up = [v[1], v[5], v[9]];
    let fwd = [-v[2], -v[6], -v[10]];
    let (cx, cy) = (p[8] / p[0], p[9] / p[5]);
    [
        [0, 1, 2].map(|k| fwd[k] + right[k] * cx + up[k] * cy),
        [0, 1, 2].map(|k| right[k] / p[0]),
        [0, 1, 2].map(|k| up[k] / p[5]),
    ]
}

/// The decorations' tick: `floor((seconds - born) * fps)`, 0 for a still group.
pub fn decoration_tick(seconds: f64, born: f64, fps: f64) -> f32 {
    if fps > 0.0 {
        ((seconds - born) * fps).floor() as f32
    } else {
        0.0
    }
}

/// One billboard of a decoration group, pixel-local (or world, streamed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Billboard {
    pub centre: [f32; 3],
    pub width: f32,
    pub height: f32,
    pub start: f32,
}

/// BuildMaterialBillboardBatchMesh's corners, in its vertex order.
const CORNERS: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];

/// A batch's buffers as createDecorations lays them: four vertices a billboard at its centre (position, tangent
/// `(width, height, corner u, corner v)`, start frame) and six indices.
pub fn billboard_vertices(list: &[Billboard]) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<u32>) {
    let n = list.len();
    let (mut pos, mut tan, mut start, mut idx) =
        (Vec::with_capacity(n * 12), Vec::with_capacity(n * 16), Vec::with_capacity(n * 4), Vec::with_capacity(n * 6));
    for (i, b) in list.iter().enumerate() {
        for c in CORNERS {
            pos.extend_from_slice(&b.centre);
            tan.extend_from_slice(&[b.width, b.height, c[0], c[1]]);
            start.push(b.start);
        }
        let v0 = i as u32 * 4;
        idx.extend_from_slice(&[v0, v0 + 1, v0 + 2, v0 + 3, v0 + 2, v0 + 1]);
    }
    (pos, tan, start, idx)
}

/// A two-dimensional texture of the pass (a floor's climate texture, the surface's TEXTURE.302).
#[derive(Clone, Debug)]
pub struct DeepTexture(wgpu::TextureView);

/// A decoration's frames as one array texture, and how many it holds.
#[derive(Clone, Debug)]
pub struct DecorTexture {
    view: wgpu::TextureView,
    pub frames: u32,
}

/// A frame of a decoration's picture: RGBA rows, as the JS's are.
pub struct DecorFrame<'a> {
    pub width: u32,
    pub height: u32,
    pub data: &'a [u8],
}

/// A mesh the pass draws (a floor carries `colors`, a surface none).
pub struct DeepMesh<'a> {
    pub positions: &'a [f32],
    pub colors: Option<&'a [f32]>,
    pub uvs: &'a [f32],
    pub indices: &'a [u32],
}

struct MeshBuf {
    vbufs: Vec<wgpu::Buffer>,
    ibuf: wgpu::Buffer,
    count: u32,
}

/// One pixel's GPU half: its floor's and its surface's buffers.
pub struct DeepPixelGpu {
    floor: Option<MeshBuf>,
    surface: Option<MeshBuf>,
}

impl DeepPixelGpu {
    pub fn has_floor(&self) -> bool {
        self.floor.is_some()
    }
    pub fn has_surface(&self) -> bool {
        self.surface.is_some()
    }
}

/// A group of billboards the pass stands: its picture, its clock, its facing (0 the batch's, 1 a
/// DaggerfallBillboard's, 2 FaceY's) and its cut-out.
pub struct DecorGroup<'a> {
    pub texture: &'a DecorTexture,
    pub fps: f64,
    pub born: f64,
    pub facing: u32,
    pub cutoff: f32,
    pub billboards: &'a [Billboard],
}

struct DecorGpu {
    mesh: MeshBuf,
    texture: DecorTexture,
    fps: f64,
    born: f64,
    facing: u32,
    cutoff: f32,
}

/// One pixel's decorations on the GPU (or a frame's streamed fish).
pub struct DecorHandle {
    groups: Vec<DecorGpu>,
}

impl DecorHandle {
    pub fn group_count(&self) -> usize {
        self.groups.len()
    }
}

/// A floor to draw: the pixel, its model matrix, its world origin and its climate's look.
pub struct FloorDraw<'a> {
    pub pixel: &'a DeepPixelGpu,
    pub model: Mat4,
    pub origin: [f32; 3],
    pub texture: Option<&'a DeepTexture>,
    pub strength: f32,
    pub palette: Palette,
    pub ambient_boost: f32,
}

/// Decorations to draw: the handle, its model matrix and its pixel's world origin.
pub struct DecorDraw<'a> {
    pub handle: &'a DecorHandle,
    pub model: Mat4,
    pub origin: [f32; 3],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct FrameUniform {
    proj: [f32; 16],
    view: [f32; 16],
    v: [[f32; 4]; 30],
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct ItemUniform {
    model: [f32; 16],
    v: [[f32; 4]; 7],
}

fn v3(a: [f32; 3], w: f32) -> [f32; 4] {
    [a[0], a[1], a[2], w]
}

fn frame_uniform(f: &DeepFrame) -> FrameUniform {
    let v = &f.view;
    let [ray_c, ray_x, ray_y] = view_rays(&f.view, &f.proj);
    let look = f.look.unwrap_or_default();
    let u = &f.under;
    let rows: [[f32; 4]; 30] = [
        v3(f.cam_pos, 0.0),
        v3(f.fog_color, f.fog_density),
        [f.fog_mode as f32, f.fog_range[0], f.fog_range[1], 0.0],
        f.dw_fog[0],
        f.dw_fog[1],
        f.dw_fog[2],
        f.dw_fog[3],
        f.dw_fog[4],
        // the camera's forward in world space: minus the view matrix's third row
        [-v[2], -v[6], -v[10], if f.column_on { 1.0 } else { 0.0 }],
        [f.sea_y, f.top_vision, f.surface_scroll[0], f.surface_scroll[1]],
        f.top_color,
        f.scene_tint,
        // the lookAt's first row is minus the camera's right
        [-v[0], -v[4], -v[8], f.lift_y],
        [v[1], v[5], v[9], if f.underwater { 1.0 } else { 0.0 }],
        // Unity's view matrix is (right, up, back) by rows; the port's lookAt is (-right, up, back): its third column
        [-v[8], v[9], v[10], 0.0],
        v3(ray_c, 0.0),
        v3(ray_x, 0.0),
        v3(ray_y, 0.0),
        v3(look.keep, look.reach),
        v3(look.body, look.seconds),
        v3(look.sun_w, look.sea_y),
        v3(look.shaft, 0.0),
        u.color,
        v3(u.fog_color, u.alpha),
        v3(u.horizon, u.column_fog_strength),
        [u.fade_start, u.fade_end, FLOOR_SHELF_MIX, FLOOR_DEPTH_GAMMA],
        [FLOOR_TEXTURE_WORLD_SCALE, 0.0, 0.0, 0.0],
        [0.0; 4],
        [0.0; 4],
        [0.0; 4],
    ];
    FrameUniform { proj: f.proj, view: f.view, v: rows }
}

/// One attribute a buffer, tightly packed.
fn vb(attributes: &[wgpu::VertexAttribute]) -> Option<wgpu::VertexBufferLayout<'_>> {
    Some(wgpu::VertexBufferLayout {
        array_stride: attributes[0].format.size(),
        step_mode: wgpu::VertexStepMode::Vertex,
        attributes,
    })
}

struct Pipe<'a> {
    label: &'a str,
    vs: &'a str,
    fs: &'a str,
    layouts: &'a [&'a wgpu::BindGroupLayout],
    buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    depth_write: bool,
    compare: wgpu::CompareFunction,
    bias: i32,
    blend: Option<wgpu::BlendState>,
}

/// GL's blendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA): the alpha takes the same factors.
const GL_ALPHA: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::SrcAlpha,
        dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
        operation: wgpu::BlendOperation::Add,
    },
};
const KEEP_ALPHA: wgpu::BlendComponent = wgpu::BlendComponent {
    src_factor: wgpu::BlendFactor::Zero,
    dst_factor: wgpu::BlendFactor::One,
    operation: wgpu::BlendOperation::Add,
};
/// blendFuncSeparate(ZERO, SRC_COLOR, ZERO, ONE): the fog's multiplier.
const MUL: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::Zero,
        dst_factor: wgpu::BlendFactor::Src,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: KEEP_ALPHA,
};
/// blendFuncSeparate(ONE, ONE, ZERO, ONE): the fog's added colour.
const ADD: wgpu::BlendState = wgpu::BlendState {
    color: wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    },
    alpha: KEEP_ALPHA,
};

/// The pass: one per renderer.
pub struct DeepWatersPass {
    floor: wgpu::RenderPipeline,
    top: wgpu::RenderPipeline,
    top_written: wgpu::RenderPipeline,
    top_far: wgpu::RenderPipeline,
    under: wgpu::RenderPipeline,
    decor: wgpu::RenderPipeline,
    sky_mul: wgpu::RenderPipeline,
    sky_add: wgpu::RenderPipeline,
    look_mul: wgpu::RenderPipeline,
    look_add: wgpu::RenderPipeline,
    frame_layout: wgpu::BindGroupLayout,
    item_layout: wgpu::BindGroupLayout,
    decor_layout: wgpu::BindGroupLayout,
    repeat: wgpu::Sampler,
    clamp: wgpu::Sampler,
    blank: wgpu::TextureView,
    frame_buf: wgpu::Buffer,
    frame_group: wgpu::BindGroup,
    frame: DeepFrame,
    has_surface: bool,
}

impl DeepWatersPass {
    /// The programs for colour targets of `format`, over the renderer's depth format.
    pub fn new(gpu: &crate::Gpu, format: wgpu::TextureFormat) -> Self {
        let device = &gpu.device;
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("deep waters"),
            source: wgpu::ShaderSource::Wgsl(
                include_str!("shaders/deep_waters.wgsl")
                    .replace("SURFACE_TEXTURE_TILING", &format!("{SURFACE_TEXTURE_TILING:.1}"))
                    .into(),
            ),
        });
        let vf = wgpu::ShaderStages::VERTEX_FRAGMENT;
        let f = wgpu::ShaderStages::FRAGMENT;
        let uniform = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: vf,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let tex = |binding, view_dimension| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: f,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension,
                multisampled: false,
            },
            count: None,
        };
        let sampler = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: f,
            ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
            count: None,
        };
        let d2 = wgpu::TextureViewDimension::D2;
        let layout = |label, entries: &[wgpu::BindGroupLayoutEntry]| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries })
        };
        let frame_layout = layout("deep frame", &[uniform(0), tex(1, d2), sampler(2)]);
        let item_layout = layout("deep item", &[uniform(0), tex(1, d2), sampler(2)]);
        let decor_layout = layout("deep decor", &[uniform(0), sampler(2), tex(3, wgpu::TextureViewDimension::D2Array)]);
        let make = |p: Pipe| {
            let layouts: Vec<Option<&wgpu::BindGroupLayout>> = p.layouts.iter().map(|l| Some(*l)).collect();
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(p.label),
                bind_group_layouts: &layouts,
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(p.label),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(p.vs),
                    compilation_options: Default::default(),
                    buffers: p.buffers,
                },
                // Cull Off everywhere: the mod's materials draw both faces.
                primitive: wgpu::PrimitiveState {
                    front_face: wgpu::FrontFace::Cw,
                    cull_mode: None,
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(p.depth_write),
                    depth_compare: Some(p.compare),
                    stencil: Default::default(),
                    bias: wgpu::DepthBiasState { constant: p.bias, slope_scale: 0.0, clamp: 0.0 },
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(p.fs),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: p.blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        use wgpu::CompareFunction::{Always, Less, LessEqual};
        use wgpu::VertexFormat::{Float32, Float32x2, Float32x3, Float32x4};
        let at = |shader_location, format| [wgpu::VertexAttribute { format, offset: 0, shader_location }];
        let (p0, c1, u2, u1, t1, s2) =
            (at(0, Float32x3), at(1, Float32x4), at(2, Float32x2), at(1, Float32x2), at(1, Float32x4), at(2, Float32));
        let floor_buffers = [vb(&p0), vb(&c1), vb(&u2)];
        let surface_buffers = [vb(&p0), vb(&u1)];
        let decor_buffers = [vb(&p0), vb(&t1), vb(&s2)];
        let mesh_layouts = [&frame_layout, &item_layout];
        let decor_layouts = [&frame_layout, &decor_layout];
        let ray_layouts = [&frame_layout];
        let pipe = |label, vs, fs, layouts, buffers, depth_write, compare, bias, blend| {
            make(Pipe { label, vs, fs, layouts, buffers, depth_write, compare, bias, blend })
        };
        let surface_bias = crate::water::SURFACE_BIAS;
        let (sv, ff) = ("vs_surface", &surface_buffers[..]);
        let floor =
            pipe("deep floor", "vs_floor", "fs_floor", &mesh_layouts[..], &floor_buffers[..], true, LessEqual, 0, None);
        let top = pipe("deep top", sv, "fs_top", &mesh_layouts[..], ff, false, LessEqual, surface_bias, Some(GL_ALPHA));
        let top_written = pipe(
            "deep top (written)",
            sv,
            "fs_top",
            &mesh_layouts[..],
            ff,
            true,
            LessEqual,
            surface_bias,
            Some(GL_ALPHA),
        );
        let top_far = pipe("deep top (far)", sv, "fs_top_far", &mesh_layouts[..], ff, false, Less, 0, Some(GL_ALPHA));
        let under = pipe("deep underside", sv, "fs_under", &mesh_layouts[..], ff, false, LessEqual, 0, Some(GL_ALPHA));
        let decor = pipe(
            "deep decor",
            "vs_decor",
            "fs_decor",
            &decor_layouts[..],
            &decor_buffers[..],
            true,
            LessEqual,
            0,
            None,
        );
        let sky_mul =
            pipe("deep sky fog x", "vs_ray", "fs_sky_mul", &ray_layouts[..], &[], false, LessEqual, 0, Some(MUL));
        let sky_add =
            pipe("deep sky fog +", "vs_ray", "fs_sky_add", &ray_layouts[..], &[], false, LessEqual, 0, Some(ADD));
        let look_mul = pipe("deep look x", "vs_ray", "fs_look_mul", &ray_layouts[..], &[], false, Always, 0, Some(MUL));
        let look_add = pipe("deep look +", "vs_ray", "fs_look_add", &ray_layouts[..], &[], false, Always, 0, Some(ADD));
        // Point sampling over the mip chain (src/render/renderer.js NEAREST_MIPMAP_NEAREST): repeat for the floor and the surface,
        // clamped for a decoration's frames.
        let repeat = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("deep repeat"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        let clamp = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("deep clamp"),
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        // GL's unbound unit reads black: the column and a floor with no texture.
        let blank = upload_rgba(device, &gpu.queue, 1, 1, &[0, 0, 0, 255]);
        let frame = DeepFrame::default();
        let frame_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("deep frame"),
            contents: bytemuck::bytes_of(&frame_uniform(&frame)),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let frame_group = Self::group(device, &frame_layout, &frame_buf, &blank, &repeat);
        DeepWatersPass {
            floor,
            top,
            top_written,
            top_far,
            under,
            decor,
            sky_mul,
            sky_add,
            look_mul,
            look_add,
            frame_layout,
            item_layout,
            decor_layout,
            repeat,
            clamp,
            blank,
            frame_buf,
            frame_group,
            frame,
            has_surface: false,
        }
    }

    fn group(
        device: &wgpu::Device,
        layout: &wgpu::BindGroupLayout,
        buf: &wgpu::Buffer,
        tex: &wgpu::TextureView,
        sampler: &wgpu::Sampler,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(tex) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
            ],
        })
    }

    /// A texture of the pass, its mip chain made as GL's generateMipmap makes it.
    pub fn texture(&self, gpu: &crate::Gpu, w: u32, h: u32, rgba: &[u8]) -> DeepTexture {
        DeepTexture(upload_mipped(&gpu.device, &gpu.queue, w, h, rgba))
    }

    /// createDecorationTexture: a record's frames as the layers of one array (a frame of another size ends the array
    /// there), each layer with its mip chain. None for no frame.
    pub fn decoration_texture(&self, gpu: &crate::Gpu, frames: &[DecorFrame]) -> Option<DecorTexture> {
        let first = frames.first()?;
        let (w, h) = (first.width, first.height);
        let n = frames.iter().take_while(|f| f.width == w && f.height == h).count() as u32;
        let chains: Vec<Vec<(u32, u32, Vec<u8>)>> =
            frames[..n as usize].iter().map(|f| mip_chain(w, h, &f.data[..(w * h * 4) as usize])).collect();
        let levels = chains[0].len() as u32;
        let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("deep decoration"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: n },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (layer, chain) in chains.iter().enumerate() {
            for (level, (lw, lh, data)) in chain.iter().enumerate() {
                gpu.queue.write_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &tex,
                        mip_level: level as u32,
                        origin: wgpu::Origin3d { x: 0, y: 0, z: layer as u32 },
                        aspect: wgpu::TextureAspect::All,
                    },
                    data,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(lw * 4), rows_per_image: Some(*lh) },
                    wgpu::Extent3d { width: *lw, height: *lh, depth_or_array_layers: 1 },
                );
            }
        }
        let view = tex.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        Some(DecorTexture { view, frames: n })
    }

    fn mesh(device: &wgpu::Device, attrs: &[&[f32]], indices: &[u32]) -> Option<MeshBuf> {
        if indices.is_empty() {
            return None;
        }
        let vbuf = |data: &[f32]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(data),
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            })
        };
        Some(MeshBuf {
            vbufs: attrs.iter().map(|a| vbuf(a)).collect(),
            ibuf: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(indices),
                usage: wgpu::BufferUsages::INDEX,
            }),
            count: indices.len() as u32,
        })
    }

    /// create: one pixel's floor and surface on the GPU (a part with no indices is none).
    pub fn create(&self, gpu: &crate::Gpu, floor: Option<&DeepMesh>, surface: Option<&DeepMesh>) -> DeepPixelGpu {
        let d = &gpu.device;
        DeepPixelGpu {
            floor: floor.and_then(|f| {
                let colors = f.colors?;
                Self::mesh(d, &[f.positions, colors, f.uvs], f.indices)
            }),
            surface: surface.and_then(|s| Self::mesh(d, &[s.positions, s.uvs], s.indices)),
        }
    }

    /// updateFloor: the floor's vertices uploaded again after an outside edit (a pit cut); the count is the built one.
    pub fn update_floor(&self, gpu: &crate::Gpu, h: &DeepPixelGpu, positions: &[f32]) {
        if let Some(f) = &h.floor {
            gpu.queue.write_buffer(&f.vbufs[0], 0, bytemuck::cast_slice(positions));
        }
    }

    /// createDecorations: a buffer set a group (a group with no billboards is none).
    pub fn create_decorations(&self, gpu: &crate::Gpu, groups: &[DecorGroup]) -> DecorHandle {
        let groups = groups
            .iter()
            .filter_map(|g| {
                let (pos, tan, start, idx) = billboard_vertices(g.billboards);
                Some(DecorGpu {
                    mesh: Self::mesh(&gpu.device, &[&pos, &tan, &start], &idx)?,
                    texture: g.texture.clone(),
                    fps: g.fps,
                    born: g.born,
                    facing: g.facing,
                    cutoff: g.cutoff,
                })
            })
            .collect();
        DecorHandle { groups }
    }

    /// streamDecorations: billboards that move (the fish), in world space; drawn with an identity model.
    // shortcut: fresh buffers each call where the JS streams into one grown set; a few dozen fish a frame is cheap,
    // keep a pool if a profile says otherwise.
    pub fn stream_decorations(&self, gpu: &crate::Gpu, groups: &[DecorGroup]) -> DecorHandle {
        self.create_decorations(gpu, groups)
    }

    /// The frame's uniforms and the surface texture (None: no surface is drawn and the column reads black).
    pub fn set_frame(&mut self, gpu: &crate::Gpu, frame: &DeepFrame, surface: Option<&DeepTexture>) {
        gpu.queue.write_buffer(&self.frame_buf, 0, bytemuck::bytes_of(&frame_uniform(frame)));
        let tex = surface.map_or(&self.blank, |t| &t.0);
        self.frame_group = Self::group(&gpu.device, &self.frame_layout, &self.frame_buf, tex, &self.repeat);
        self.frame = *frame;
        self.has_surface = surface.is_some();
    }

    fn item(&self, device: &wgpu::Device, model: Mat4, rows: [[f32; 4]; 7]) -> wgpu::Buffer {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::bytes_of(&ItemUniform { model, v: rows }),
            usage: wgpu::BufferUsages::UNIFORM,
        })
    }

    fn draw_mesh(pass: &mut wgpu::RenderPass<'_>, m: &MeshBuf) {
        for (slot, b) in m.vbufs.iter().enumerate() {
            pass.set_vertex_buffer(slot as u32, b.slice(..));
        }
        pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..m.count, 0, 0..1);
    }

    /// drawFloors: opaque, after the streamed ground.
    pub fn draw_floors(&self, gpu: &crate::Gpu, pass: &mut wgpu::RenderPass<'_>, list: &[FloorDraw]) {
        pass.set_pipeline(&self.floor);
        pass.set_bind_group(0, &self.frame_group, &[]);
        for it in list {
            let Some(part) = &it.pixel.floor else { continue };
            let strength = if it.texture.is_some() { it.strength } else { 0.0 };
            let p = &it.palette;
            let buf = self.item(
                &gpu.device,
                it.model,
                [
                    v3(it.origin, 0.0),
                    v3(p.sand, 0.0),
                    v3(p.mid, 0.0),
                    v3(p.deep, 0.0),
                    v3(p.swamp, 0.0),
                    [strength, it.ambient_boost, 0.0, 0.0],
                    [0.0; 4],
                ],
            );
            let tex = it.texture.map_or(&self.blank, |t| &t.0);
            pass.set_bind_group(1, &Self::group(&gpu.device, &self.item_layout, &buf, tex, &self.repeat), &[]);
            Self::draw_mesh(pass, part);
        }
    }

    /// drawSurfaces: blended, after every opaque thing and every cut-out flat - the underside while the eye is under,
    /// else the top and its far-plane arm. Nothing without the surface texture.
    pub fn draw_surfaces(&self, gpu: &crate::Gpu, pass: &mut wgpu::RenderPass<'_>, list: &[(&DeepPixelGpu, Mat4)]) {
        if list.is_empty() || !self.has_surface {
            return;
        }
        let groups: Vec<(wgpu::BindGroup, &MeshBuf)> = list
            .iter()
            .filter_map(|(h, model)| {
                let part = h.surface.as_ref()?;
                let buf = self.item(&gpu.device, *model, [[0.0; 4]; 7]);
                Some((Self::group(&gpu.device, &self.item_layout, &buf, &self.blank, &self.repeat), part))
            })
            .collect();
        let pipes: &[&wgpu::RenderPipeline] = if self.frame.underwater {
            &[&self.under]
        } else if self.frame.top_depth_write {
            &[&self.top_written, &self.top_far]
        } else {
            &[&self.top, &self.top_far]
        };
        for p in pipes {
            pass.set_pipeline(p);
            pass.set_bind_group(0, &self.frame_group, &[]);
            for (g, part) in &groups {
                pass.set_bind_group(1, g, &[]);
                Self::draw_mesh(pass, part);
            }
        }
    }

    /// drawDecorations: cut-out and depth-writing, both faces; `seconds` the batches' clock.
    pub fn draw_decorations(
        &self,
        gpu: &crate::Gpu,
        pass: &mut wgpu::RenderPass<'_>,
        list: &[DecorDraw],
        seconds: f64,
    ) {
        pass.set_pipeline(&self.decor);
        pass.set_bind_group(0, &self.frame_group, &[]);
        for it in list {
            for g in &it.handle.groups {
                let tick = decoration_tick(seconds, g.born, g.fps);
                let buf = self.item(
                    &gpu.device,
                    it.model,
                    [
                        v3(it.origin, 0.0),
                        [0.0; 4],
                        [0.0; 4],
                        [0.0; 4],
                        [0.0; 4],
                        [0.0, 0.0, g.cutoff, g.facing as f32],
                        [tick, g.texture.frames as f32, 0.0, 0.0],
                    ],
                );
                let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &self.decor_layout,
                    entries: &[
                        wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() },
                        wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.clamp) },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::TextureView(&g.texture.view),
                        },
                    ],
                });
                pass.set_bind_group(1, &group, &[]);
                Self::draw_mesh(pass, &g.mesh);
            }
        }
    }

    fn rays(&self, pass: &mut wgpu::RenderPass<'_>, mul: &wgpu::RenderPipeline, add: &wgpu::RenderPipeline) {
        for p in [mul, add] {
            pass.set_pipeline(p);
            pass.set_bind_group(0, &self.frame_group, &[]);
            pass.draw(0..3, 0..1);
        }
    }

    /// drawSkyFog: the distance fog over the sky's pixels - after the sky and the far ring, before the first thing
    /// blended over them. Nothing while the fog is off.
    pub fn draw_sky_fog(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.frame.dw_fog[0][0] > 0.5 {
            self.rays(pass, &self.sky_mul, &self.sky_add);
        }
    }

    /// drawUnderwaterLook: the water over every pixel the world drew, while the eye is under the sea - after the last
    /// world pass, before the weapon and the HUD. Nothing without a look this frame.
    pub fn draw_underwater_look(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.frame.look.is_some() {
            self.rays(pass, &self.look_mul, &self.look_add);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_is_four_corners_at_its_centre_and_two_triangles() {
        let b = [
            Billboard { centre: [1.0, 2.0, 3.0], width: 0.5, height: 2.0, start: 1.0 },
            Billboard { centre: [4.0, 5.0, 6.0], width: 1.0, height: 1.0, start: 0.0 },
        ];
        let (pos, tan, start, idx) = billboard_vertices(&b);
        assert_eq!(&pos[..6], &[1.0, 2.0, 3.0, 1.0, 2.0, 3.0]);
        assert_eq!(&tan[..8], &[0.5, 2.0, 0.0, 1.0, 0.5, 2.0, 1.0, 1.0]);
        assert_eq!(&start, &[1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(&idx, &[0, 1, 2, 3, 2, 1, 4, 5, 6, 7, 6, 5]);
    }

    #[test]
    fn the_tick_counts_frames_since_the_batch_stood() {
        assert_eq!(decoration_tick(3.7, 1.0, 5.0), 13.0);
        assert_eq!(decoration_tick(3.7, 1.0, 0.0), 0.0);
        assert_eq!(surface_scroll_at(2.0), [0.045, 0.075]);
    }

    #[test]
    fn the_rays_of_a_centred_view_are_its_forward_and_its_axes() {
        let cam = crate::Camera::new(1.0);
        let [c, x, y] = view_rays(&cam.view(), &cam.proj());
        let fwd = cam.forward();
        for k in 0..3 {
            assert!((c[k] - fwd[k]).abs() < 1e-5);
        }
        // the mirrored projection turns the across ray to the camera's right in the world
        let p = cam.proj();
        assert!((x[0].hypot(x[2]) - 1.0 / p[0].abs()).abs() < 1e-5);
        assert!((y[1] - 1.0 / p[5]).abs() < 1e-5);
    }
}
