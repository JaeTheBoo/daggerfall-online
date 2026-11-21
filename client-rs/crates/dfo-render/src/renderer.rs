//! The frame: the JS Renderer's world passes in its order (src/render/renderer.js), on wgpu. Opaque world meshes
//! (VS + FS), then the cut-out flats (BB_VS + BB_FS), then the sky behind them (src/render/skyRenderer.js), then the optional
//! passes: the water sheets (src/render/waterSurface.js) and the blended flats (BB_FS's spectral and concealed phase, farthest
//! first), then the frame's effects (`fx.rs`: the spell flats with the cut-out flats, the fall, the kill effects, the
//! first-person sprites and the screen's tints), into one colour target and one depth buffer.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

use std::collections::HashSet;

use crate::banner::{Banner, BannerPass};
use crate::camera::Camera;
use crate::fx::{FxFrame, FxPass};
use crate::gpu::Gpu;
use crate::movers::interleave;
use crate::scene::{
    BillboardBatch, BlendedBatch, FlatBlend, FlatFx, MeshData, SceneData, ScenePasses, WaterFrame, WaterSheet,
};
use crate::sky::SkyPanorama;
use crate::textures::{upload_rgba, TexKey, TextureStore};
use crate::water::WaterPass;

pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The lights and fog a frame draws with: the uniforms src/render/renderer.js uploads to its world programs.
#[derive(Clone, Debug, PartialEq)]
pub struct Lighting {
    pub light_dir: [f32; 3],
    pub sun_scale: f32,
    pub sun_color: [f32; 3],
    pub moon_dir: [f32; 3],
    pub moon_scale: f32,
    pub moon_color: [f32; 3],
    pub ambient: [f32; 3],
    /// Unity's Trilight: sky above, ground below, `ambient` sideways. False is the flat ambient.
    pub trilight: bool,
    pub ambient_sky: [f32; 3],
    pub ambient_ground: [f32; 3],
    pub fog: Fog,
    pub fog_color: [f32; 3],
    /// Up to 16 point lights: position, range, colour x intensity.
    pub points: Vec<PointLight>,
    pub indirect_pos: [f32; 3],
    /// 0 is off.
    pub indirect_range: f32,
    pub indirect_color: [f32; 3],
    /// The flats' light (BB_FS uTint, uBBSun): they have no normal, so the hosts hand them a colour.
    pub flat_tint: [f32; 3],
    pub flat_sun: [f32; 3],
    /// How far the sky is fogged, 0..1 (SKY_FS uFogMix).
    pub sky_fog_mix: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fog {
    Off,
    Linear { start: f32, end: f32 },
    Exp { density: f32 },
    Exp2 { density: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointLight {
    pub pos: [f32; 3],
    pub range: f32,
    pub color: [f32; 3],
}

pub const MAX_POINT_LIGHTS: usize = 16;

impl Default for Lighting {
    /// Unlit: every texel at its own colour, no fog.
    fn default() -> Self {
        Lighting {
            light_dir: [0.0, 1.0, 0.0],
            sun_scale: 0.0,
            sun_color: [1.0; 3],
            moon_dir: [0.0, 1.0, 0.0],
            moon_scale: 0.0,
            moon_color: [0.0; 3],
            ambient: [1.0; 3],
            trilight: false,
            ambient_sky: [1.0; 3],
            ambient_ground: [1.0; 3],
            fog: Fog::Off,
            fog_color: [0.0; 3],
            points: Vec::new(),
            indirect_pos: [0.0; 3],
            indirect_range: 0.0,
            indirect_color: [0.0; 3],
            flat_tint: [1.0; 3],
            flat_sun: [0.0; 3],
            sky_fog_mix: 0.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct FrameUniform {
    proj: [f32; 16],
    view: [f32; 16],
    v: [[f32; 4]; 17],
    points: [[f32; 4]; 16],
    point_colors: [[f32; 4]; 16],
    // pkg-worldhosts-passes: the jungle's haze law (hazeGlsl.js uJungleHaze), last so nothing before it moves
    haze: [[f32; 4]; 2],
}

// frame.wgsl's Frame: two mat4s, 17 vec4s, the two 16-light arrays, then the haze. A count off here shifts the lights.
const _: () = assert!(std::mem::size_of::<FrameUniform>() == 2 * 64 + 17 * 16 + 2 * 16 * 16 + 2 * 16);

fn v4(a: [f32; 3], w: f32) -> [f32; 4] {
    [a[0], a[1], a[2], w]
}

impl FrameUniform {
    /// `glass` is the window style's emission (counts.yzw), worn by the window textures' emission maps.
    fn new(cam: &Camera, l: &Lighting, glass: [f32; 3]) -> Self {
        let (mode, density, start, end) = match l.fog {
            Fog::Off => (0.0, 0.0, 0.0, 0.0),
            Fog::Linear { start, end } => (1.0, 0.0, start, end),
            Fog::Exp { density } => (2.0, density, 0.0, 0.0),
            Fog::Exp2 { density } => (3.0, density, 0.0, 0.0),
        };
        let n = l.points.len().min(MAX_POINT_LIGHTS);
        let mut u = FrameUniform {
            proj: cam.proj(),
            view: cam.view(),
            // In frame.wgsl's order.
            v: [
                v4(cam.eye, 1.0),
                v4(l.light_dir, l.sun_scale),
                v4(l.sun_color, 0.0),
                v4(l.moon_dir, l.moon_scale),
                v4(l.moon_color, 0.0),
                v4(l.ambient, if l.trilight { 1.0 } else { 0.0 }),
                v4(l.ambient_sky, 0.0),
                v4(l.ambient_ground, 0.0),
                v4(l.fog_color, density),
                [mode, start, end, 0.0],
                v4(l.indirect_pos, l.indirect_range),
                v4(l.indirect_color, 0.0),
                v4(l.flat_tint, 0.0),
                v4(l.flat_sun, 0.0),
                v4(cam.billboard_right(), 0.0),
                [0.0, 1.0, 0.0, 0.0],
                [n as f32, glass[0], glass[1], glass[2]],
            ],
            points: [[0.0; 4]; 16],
            point_colors: [[0.0; 4]; 16],
            haze: [[0.0; 4]; 2],
        };
        for (i, p) in l.points.iter().take(n).enumerate() {
            u.points[i] = v4(p.pos, p.range);
            u.point_colors[i] = v4(p.color, 0.0);
        }
        u
    }
}

pub(crate) struct GpuMesh {
    pub(crate) vbuf: wgpu::Buffer,
    pub(crate) ibuf: wgpu::Buffer,
    pub(crate) model: wgpu::BindGroup,
    /// Its placement, for a view of it drawn at its own matrix.
    pub(crate) matrix: crate::camera::Mat4,
    pub(crate) draws: Vec<(std::ops::Range<u32>, TexKey)>,
}

struct GpuBatch {
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    index_count: u32,
    size: wgpu::BindGroup,
    /// billboard.wgsl's Batch block, rewritten in place by [`Renderer::set_batch_fx`].
    block: wgpu::Buffer,
    texture: TexKey,
    /// The mean of the bases: the blended phase sorts by it, as the JS by a batch's origin.
    centre: [f32; 3],
    /// Its flats' height: a flat under SHADOW_FLAT_MIN_HEIGHT casts no card.
    height: f32,
}

/// Where in the frame a host's own pass draws, in the JS world frame's order: after the opaque world (terrain, town,
/// cloth), after the sky, after the water, after the flats (cut-out and blended), and last (after the effects, before
/// the screen layer). The frame's group 0 is bound when a stage is called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Opaque,
    Sky,
    Water,
    Flats,
    Last,
}

/// The passes a scene host owns beside the renderer's own (the Starfall, the Spire's, the rockets ...).
pub trait WorldPasses {
    fn draw(&self, stage: Stage, pass: &mut wgpu::RenderPass<'_>);
}

/// No passes of a host's own.
pub struct NoPasses;

impl WorldPasses for NoPasses {
    fn draw(&self, _stage: Stage, _pass: &mut wgpu::RenderPass<'_>) {}
}

pub struct Renderer {
    frame_buf: wgpu::Buffer,
    frame_layout: wgpu::BindGroupLayout,
    frame_bg: wgpu::BindGroup,
    draw_layout: wgpu::BindGroupLayout,
    textures: TextureStore,
    world: wgpu::RenderPipeline,
    flats: wgpu::RenderPipeline,
    sky: wgpu::RenderPipeline,
    flats_blended: wgpu::RenderPipeline,
    blended: Vec<GpuBatch>,
    water: WaterPass,
    sky_layout: wgpu::BindGroupLayout,
    sky_buf: wgpu::Buffer,
    sky_bg: wgpu::BindGroup,
    sky_clear: [f32; 3],
    sky_fill: [f32; 3],
    sky_span: f32,
    /// Inside (a dungeon, a building): no sky, the frame clears to this (src/render/renderer.js setClearColor(INTERIOR_CLEAR)).
    inside_clear: Option<[f32; 3]>,
    meshes: Vec<GpuMesh>,
    batches: Vec<GpuBatch>,
    depth: Option<(wgpu::TextureView, u32, u32)>,
    /// The frame's effects (`fx.rs`), and its spell flats, drawn with the cut-out flats.
    fx: FxPass,
    fx_flats: Vec<GpuBatch>,
    /// The world program again, its emission maps wearing the window style (src/render/renderer.js uEmissionColor), for the
    /// textures in `window_textures`. The JS marks the white ones instead; here white stays what `add_texture`'s
    /// emission map has always meant, so a window must be marked.
    world_glass: wgpu::RenderPipeline,
    window_textures: HashSet<TexKey>,
    window_emission: [f32; 3],
    /// pkg-worldhosts-passes: the jungle's haze law for the frames that follow ([`Renderer::set_haze`]).
    haze: Option<[f32; 8]>,
    /// One bit a point light, in `Lighting::points` order: set for a light in the player's hand (withPlayerLights'
    /// carried mask). The shadow pick and the glare skip those; neither is ported yet, so it is only kept.
    carried: u16,
    banners: BannerPass,
    /// The hosts' moving meshes and views (`movers.rs`), drawn with the world's meshes; their flats with the cut-outs.
    movers: crate::movers::Movers,
    mover_flats: Vec<GpuBatch>,
    /// The sun map (`sun_shadow.rs`), drawn while `sun_on` and the sun has height.
    sun: crate::sun_shadow::SunShadowPass,
    sun_on: bool,
    /// Each scene mesh drawn (in `meshes`' order): its world sphere and its index in the scene handed to `load_scene`.
    mesh_cast: Vec<([f32; 4], usize)>,
    scene_count: usize,
    /// The scene's meshes that cast no sun shadow, by their index in the scene ([`Renderer::set_no_cast`]).
    no_cast: HashSet<usize>,
    /// The scene's meshes only the sun's maps draw ([`Renderer::set_cast_only`]).
    cast_only: HashSet<usize>,
}

pub(crate) fn shader(device: &wgpu::Device, label: &str, body: &str) -> wgpu::ShaderModule {
    let src = [include_str!("shaders/frame.wgsl"), include_str!("shaders/fog.wgsl"), body].join("\n");
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some(label),
        source: wgpu::ShaderSource::Wgsl(src.into()),
    })
}

pub(crate) fn uniform_layout(device: &wgpu::Device, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    })
}

pub(crate) fn uniform_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    data: &[u8],
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: data,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
    });
    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
    });
    (buf, bg)
}

pub(crate) struct PipeDesc<'a> {
    pub(crate) label: &'a str,
    pub(crate) module: &'a wgpu::ShaderModule,
    pub(crate) layouts: &'a [&'a wgpu::BindGroupLayout],
    pub(crate) buffers: &'a [Option<wgpu::VertexBufferLayout<'a>>],
    pub(crate) cull: Option<wgpu::Face>,
    pub(crate) depth_write: bool,
    pub(crate) depth_compare: wgpu::CompareFunction,
    pub(crate) blend: Option<wgpu::BlendState>,
}

pub(crate) fn pipeline(device: &wgpu::Device, format: wgpu::TextureFormat, d: PipeDesc) -> wgpu::RenderPipeline {
    let layouts: Vec<Option<&wgpu::BindGroupLayout>> = d.layouts.iter().map(|l| Some(*l)).collect();
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(d.label),
        bind_group_layouts: &layouts,
        immediate_size: 0,
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(d.label),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: d.module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: d.buffers,
        },
        primitive: wgpu::PrimitiveState {
            // HANDEDNESS: the mirrored projection turns the world's front faces clockwise (src/render/renderer.js frontFace(CW)).
            front_face: wgpu::FrontFace::Cw,
            cull_mode: d.cull,
            ..Default::default()
        },
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(d.depth_write),
            depth_compare: Some(d.depth_compare),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: d.module,
            entry_point: Some("fs_main"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState { format, blend: d.blend, write_mask: wgpu::ColorWrites::ALL })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Renderer {
    /// Pipelines for colour targets of `format` (`gpu::OFFSCREEN_FORMAT`, or the window surface's).
    pub fn new(gpu: &Gpu, format: wgpu::TextureFormat) -> Renderer {
        let device = &gpu.device;
        let frame_layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        // The flats' batch block is read by the fragment stage too (the spectral and conceal looks).
        let draw_layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let sky_layout = sky_layout(device);
        let textures = TextureStore::new(device, &gpu.queue);
        let blank = FrameUniform::new(&Camera::new(1.0), &Lighting::default(), [0.0; 3]);
        let (frame_buf, frame_bg) = uniform_group(device, &frame_layout, bytemuck::bytes_of(&blank));
        let sun = crate::sun_shadow::SunShadowPass::new(device, &frame_layout, &textures.layout, &draw_layout);
        let receiver = crate::sun_shadow::receiver_wgsl();

        // Two builds of the world program: an emission map wears the window style (a window mask's glass), or white
        // (an auto-emissive record's own glow), as src/render/renderer.js picks uEmissionColor a sub-mesh.
        let world_pipe = |label: &str, emission_color: &str| {
            let body = [receiver.as_str(), include_str!("shaders/world.wgsl")].join("\n");
            let body = body.replace("EMISSION_COLOR", emission_color);
            let module = shader(device, label, &body);
            pipeline(
                device,
                format,
                PipeDesc {
                    label,
                    module: &module,
                    layouts: &[&frame_layout, &textures.layout, &draw_layout, &sun.receiver_layout],
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 32,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 2 => Float32x2],
                    })],
                    cull: Some(wgpu::Face::Back),
                    depth_write: true,
                    depth_compare: wgpu::CompareFunction::Less,
                    blend: None,
                },
            )
        };
        let world = world_pipe("world", "vec3<f32>(1.0)");
        let world_glass = world_pipe("world glass", "frame.counts.yzw");
        let bb_mod =
            shader(device, "billboard", &[receiver.as_str(), include_str!("shaders/billboard.wgsl")].join("\n"));
        let lit_layouts = [&frame_layout, &textures.layout, &draw_layout, &sun.receiver_layout];
        let flats = pipeline(
            device,
            format,
            PipeDesc {
                label: "billboard",
                module: &bb_mod,
                layouts: &lit_layouts,
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 20,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2],
                })],
                cull: None, // the flats' pass draws both faces
                depth_write: true,
                depth_compare: wgpu::CompareFunction::Less,
                blend: None,
            },
        );
        // The blended phase: the same program, alpha blended, no depth writes (src/render/renderer.js drawBillboards).
        let flats_blended = pipeline(
            device,
            format,
            PipeDesc {
                label: "billboard blended",
                module: &bb_mod,
                layouts: &lit_layouts,
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 20,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x2],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
            },
        );
        let water_mod = shader(device, "water", &crate::water::source());
        let water = WaterPass::new(device, format, &frame_layout, &water_mod);
        let sky_mod = shader(device, "sky", include_str!("shaders/sky.wgsl"));
        let sky = pipeline(
            device,
            format,
            PipeDesc {
                label: "sky",
                module: &sky_mod,
                layouts: &[&frame_layout, &sky_layout],
                buffers: &[],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::LessEqual,
                blend: None,
            },
        );
        let sky_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("sky"),
            size: 48,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let fx = FxPass::new(device, format, &frame_layout, &textures.layout);
        let banners = BannerPass::new(device, format, &frame_layout, &textures);
        let pano = SkyPanorama::fallback();
        let sky_bg = sky_bind_group(gpu, &sky_layout, &sky_buf, &pano);
        Renderer {
            frame_buf,
            frame_layout,
            frame_bg,
            draw_layout,
            textures,
            world,
            flats,
            sky,
            flats_blended,
            blended: Vec::new(),
            water,
            sky_layout,
            sky_buf,
            sky_bg,
            sky_clear: pano.clear_color,
            sky_fill: pano.fill_color,
            sky_span: pano.v_span(),
            inside_clear: None,
            meshes: Vec::new(),
            movers: Default::default(),
            mover_flats: Vec::new(),
            batches: Vec::new(),
            depth: None,
            fx,
            fx_flats: Vec::new(),
            world_glass,
            window_textures: HashSet::new(),
            window_emission: [0.0; 3],
            haze: None,
            carried: 0,
            banners,
            sun,
            sun_on: false,
            mesh_cast: Vec::new(),
            scene_count: 0,
            no_cast: HashSet::new(),
            cast_only: HashSet::new(),
        }
    }

    /// Mark (or unmark) a texture as a window: its emission map (a window mask, dfo-assets `get_window_colors32`)
    /// then wears the window style ([`Renderer::set_window_emission`]) instead of white. Every texture uploaded
    /// with a window mask must be marked, or its glass glows white.
    pub fn set_window_texture(&mut self, key: TexKey, window: bool) {
        if window {
            self.window_textures.insert(key);
        } else {
            self.window_textures.remove(&key);
        }
    }

    /// The window style's emission for the frames that follow (dfo-hosts' street `window_emission`); black at
    /// first, as src/render/renderer.js starts.
    /// pkg-worldhosts-passes: the jungle's haze (hazeGlsl.js uJungleHaze, dfo-hosts `land::jungle::HazeOut::haze`) every
    /// world program's fog takes from here on (fogGlsl.js fogFactorAt: the weather's fog times hazeAt); None is none.
    pub fn set_haze(&mut self, law: Option<[f32; 8]>) {
        self.haze = law;
    }

    /// The sun's shadow map (shadowPass.js, the Enhanced Lighting lane's) on or off for the frames that follow; off
    /// at first. While on, a sun with height casts (shadowKind 'sun'); the map is made the first frame it is drawn.
    pub fn set_sun_shadows(&mut self, on: bool) {
        self.sun_on = on;
    }

    /// The scene's meshes that cast no sun shadow (a POI part with `shadow` false; renderer.js drawMesh's
    /// `noShadow`), by their index in the [`SceneData`] handed to `load_scene`. Held until set again.
    pub fn set_no_cast(&mut self, scene_meshes: impl IntoIterator<Item = usize>) {
        self.no_cast = scene_meshes.into_iter().collect();
    }

    /// The scene's meshes that only cast (a host's shadow caster, grahtHost.js `castM`): the sun's maps draw them,
    /// the view does not. By their index in the [`SceneData`]; held until set again.
    pub fn set_cast_only(&mut self, scene_meshes: impl IntoIterator<Item = usize>) {
        self.cast_only = scene_meshes.into_iter().collect();
    }

    pub fn set_window_emission(&mut self, rgb: [f32; 3]) {
        self.window_emission = rgb;
    }

    /// Which of the frame's point lights the player carries (bit i is `Lighting::points[i]`; dfo-hosts' street
    /// `carried`).
    pub fn set_carried(&mut self, mask: u16) {
        self.carried = mask;
    }

    pub fn carried(&self) -> u16 {
        self.carried
    }

    /// The banners, swung by `seconds` (any clock) and `wind` (0..1). Hand them every frame: the sway's clock is
    /// the one handed. At most `banner::BANNERS_MAX` are drawn; an empty slice draws none. `load_scene` clears them.
    pub fn set_banners(&mut self, gpu: &Gpu, banners: &[Banner], seconds: f64, wind: f32) {
        self.banners.set(&gpu.device, banners, seconds, wind);
    }

    /// Upload a texture (RGBA8, rows bottom-up as the JS has them) and its emission map, if it has one.
    pub fn add_texture(
        &mut self,
        gpu: &Gpu,
        key: TexKey,
        width: u32,
        height: u32,
        rgba: &[u8],
        emission: Option<&[u8]>,
    ) {
        self.textures.insert(gpu, key, width, height, rgba, emission);
    }

    /// A texture let go: a later draw of its key shows plain white until it is added again.
    pub fn drop_texture(&mut self, key: TexKey) {
        self.textures.remove(key);
    }

    pub fn has_texture(&self, key: TexKey) -> bool {
        self.textures.contains(key)
    }

    /// The sky's picture: SKY??.DAT's panorama, or `SkyPanorama::fallback()`.
    pub fn set_sky(&mut self, gpu: &Gpu, pano: &SkyPanorama) {
        self.sky_bg = sky_bind_group(gpu, &self.sky_layout, &self.sky_buf, pano);
        self.sky_clear = pano.clear_color;
        self.sky_fill = pano.fill_color;
        self.sky_span = pano.v_span();
    }

    /// Inside a dungeon or a building: `Some(colour)` draws no sky and clears to the colour (black, as DFU's
    /// CameraClearManager does inside); `None` is outside again.
    pub fn set_inside(&mut self, clear: Option<[f32; 3]>) {
        self.inside_clear = clear;
    }

    /// The seam: replace everything drawn with `scene`, and drop the blended flats and the banners with it (hand
    /// this turn's to `set_blended` and `set_banners` after). The water sheets stay: a scene reloaded for its moving
    /// flats keeps them; a new area hands its own to `set_water`. Textures stay; upload them with `add_texture`.
    /// A bad mesh refuses the whole scene and keeps the last one on screen.
    pub fn load_scene(&mut self, gpu: &Gpu, scene: &SceneData) -> Result<(), String> {
        for m in &scene.meshes {
            m.check()?;
        }
        self.meshes.clear();
        self.mesh_cast.clear();
        self.scene_count = 0;
        // a view names a scene mesh by its index: the new scene's meshes are others
        self.movers.clear_views();
        self.batches.clear();
        self.blended.clear();
        self.banners.clear();
        for m in &scene.meshes {
            self.add_mesh(gpu, m)?;
        }
        for b in &scene.billboards {
            self.add_billboards(gpu, b);
        }
        Ok(())
    }

    /// Add a mesh to the scene; it is the scene's next index for [`Renderer::set_no_cast`], drawn or empty.
    pub fn add_mesh(&mut self, gpu: &Gpu, mesh: &MeshData) -> Result<(), String> {
        let index = self.scene_count;
        self.scene_count += 1;
        let Some(verts) = interleave(mesh)? else { return Ok(()) };
        self.mesh_cast.push((crate::sun_shadow::world_sphere(&mesh.positions, &mesh.model), index));
        self.meshes.push(GpuMesh::new(gpu, &self.draw_layout, mesh, &verts, wgpu::BufferUsages::empty()));
        Ok(())
    }

    /// Put a mesh the hosts move by `key` (src/render/renderer.js createMesh), replacing any under it; its own `model` is where a
    /// view without a matrix stands it. An empty mesh drops the key.
    pub fn put_mesh(&mut self, gpu: &Gpu, key: u64, mesh: &MeshData) -> Result<(), String> {
        self.movers.put(gpu, &self.draw_layout, key, mesh)
    }

    /// New positions and normals over a put mesh (src/render/renderer.js updateMeshVertices: a bake never changes the count).
    pub fn move_vertices(&mut self, gpu: &Gpu, key: u64, positions: &[f32], normals: &[f32]) -> Result<(), String> {
        self.movers.move_vertices(gpu, key, positions, normals)
    }

    pub fn drop_mesh(&mut self, key: u64) {
        self.movers.drop_mesh(key);
    }

    pub fn has_mesh(&self, key: u64) -> bool {
        self.movers.has(key)
    }

    /// This frame's views of meshes (`movers::MeshView`): a put mesh at a matrix, or a scene mesh's own ranges at a
    /// share of their fragments. A scene mesh with a view is not drawn whole this frame. Held until set again.
    pub fn set_views(&mut self, gpu: &Gpu, views: &[crate::movers::MeshView]) {
        self.movers.set_views(gpu, &self.draw_layout, &self.meshes, views);
    }

    /// The hosts' moving flats this frame (a boat's lanterns and crew), drawn with the cut-out flats. Held until set
    /// again; `load_scene` keeps them.
    pub fn set_mover_flats(&mut self, gpu: &Gpu, batches: &[BillboardBatch]) {
        self.mover_flats = batches.iter().filter_map(|b| self.upload_batch(gpu, b, None)).collect();
    }

    pub fn add_billboards(&mut self, gpu: &Gpu, batch: &BillboardBatch) {
        if let Some(b) = self.upload_batch(gpu, batch, None) {
            self.batches.push(b);
        }
    }

    /// Add a flat batch to the blended phase (a ghost, a concealed foe).
    pub fn add_blended_billboards(&mut self, gpu: &Gpu, batch: &BillboardBatch, blend: FlatBlend) {
        if let Some(b) = self.upload_batch(gpu, batch, Some(blend)) {
            self.blended.push(b);
        }
    }

    /// The optional passes: replace the blended flats and the water sheets with `passes`. A bad water sheet refuses
    /// them all and keeps the last ones.
    pub fn load_passes(&mut self, gpu: &Gpu, passes: &ScenePasses) -> Result<(), String> {
        self.set_water(gpu, &passes.water)?;
        self.set_blended(gpu, &passes.blended);
        Ok(())
    }

    /// Replace the blended flats alone (a ghost, a concealed foe); the water sheets stay as they are.
    pub fn set_blended(&mut self, gpu: &Gpu, batches: &[BlendedBatch]) {
        self.blended.clear();
        for b in batches {
            self.add_blended_billboards(gpu, &b.batch, b.blend);
        }
    }

    /// Replace the water sheets alone, when the water really changes (a new area). A bad sheet refuses them all and
    /// keeps the last ones.
    pub fn set_water(&mut self, gpu: &Gpu, sheets: &[WaterSheet]) -> Result<(), String> {
        for w in sheets {
            w.check()?;
        }
        self.water.clear();
        for w in sheets {
            self.water.add(&gpu.device, &gpu.queue, w);
        }
        Ok(())
    }

    /// The effects for the frames that follow: the spell flats, the fall, the kill effects, the first-person
    /// sprites and the screen's tints (see `fx.rs`). Hand a new one each frame; `FxFrame::default()` shows none.
    pub fn set_fx(&mut self, gpu: &Gpu, frame: &FxFrame) {
        // shortcut: new buffers for each flat each frame; fine for a few missiles, pool them if a profile says so.
        self.fx_flats = frame.flats.iter().filter_map(|b| self.upload_batch(gpu, b, None)).collect();
        self.fx.set(gpu, frame);
    }

    /// The water's clock, wind, rain and sky for the frames that follow.
    pub fn set_water_frame(&mut self, gpu: &Gpu, frame: &WaterFrame) {
        self.water.set_frame(&gpu.queue, frame);
    }

    fn upload_batch(&self, gpu: &Gpu, batch: &BillboardBatch, blend: Option<FlatBlend>) -> Option<GpuBatch> {
        if batch.bases.is_empty() {
            return None;
        }
        const CORNERS: [[f32; 2]; 4] = [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]];
        let mut verts = Vec::with_capacity(batch.bases.len() * 20);
        let mut idx = Vec::with_capacity(batch.bases.len() * 6);
        let mut centre = [0.0f32; 3];
        for (q, base) in batch.bases.iter().enumerate() {
            for c in CORNERS {
                verts.extend_from_slice(base);
                verts.extend_from_slice(&c);
            }
            let o = q as u32 * 4;
            idx.extend_from_slice(&[o, o + 1, o + 2, o, o + 2, o + 3]);
            for (k, v) in centre.iter_mut().enumerate() {
                *v += base[k] / batch.bases.len() as f32;
            }
        }
        let device = &gpu.device;
        // billboard.wgsl's Batch: the size, uSpectral, uConceal, then the tells (none until set_batch_fx).
        let (spectral, conceal) = match blend {
            Some(FlatBlend::Spectral) => (1.0, [0.0; 4]),
            Some(FlatBlend::Conceal { mode, opacity, seconds, phase }) => {
                (0.0, [mode as i32 as f32, opacity, seconds, phase])
            }
            None => (0.0, [0.0; 4]),
        };
        #[rustfmt::skip]
        let block: [f32; 20] = [
            batch.size[0], batch.size[1], 0.0, 0.0,
            spectral, 0.0, 0.0, 0.0,
            conceal[0], conceal[1], conceal[2], conceal[3],
            0.0, 0.0, 0.0, 0.0,
            0.0, 0.0, 0.0, 0.0,
        ];
        let (block, size) = uniform_group(device, &self.draw_layout, bytemuck::cast_slice(&block));
        Some(GpuBatch {
            block,
            vbuf: buffer(device, bytemuck::cast_slice(&verts), wgpu::BufferUsages::VERTEX),
            ibuf: buffer(device, bytemuck::cast_slice(&idx), wgpu::BufferUsages::INDEX),
            index_count: idx.len() as u32,
            size,
            texture: batch.texture,
            centre,
            height: batch.size[1],
        })
    }

    /// A foe's tells on the opaque flat batch at `index` (the scene's billboards in order, empty ones skipped), for the
    /// frames that follow until the next scene. An index past the batches is ignored.
    pub fn set_batch_fx(&self, gpu: &Gpu, index: usize, fx: FlatFx) {
        let Some(b) = self.batches.get(index) else { return };
        let g = fx.glint;
        let tells = [fx.hit_flash, fx.elite_glow, fx.elite_time, 0.0, g[0], g[1], g[2], g[3]];
        gpu.queue.write_buffer(&b.block, 48, bytemuck::cast_slice(&tells));
    }

    /// The frame's group 0 layout, for a host's own pass ([`WorldPasses`]) to build its pipelines on.
    pub fn frame_layout(&self) -> &wgpu::BindGroupLayout {
        &self.frame_layout
    }

    /// Draw one frame into `target` (`width` x `height`, the format given to `new`).
    pub fn render(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        width: u32,
        height: u32,
        cam: &Camera,
        light: &Lighting,
    ) {
        self.render_with(gpu, target, width, height, cam, light, &NoPasses);
    }

    /// [`Renderer::render`], with a host's own passes drawn at their [`Stage`]s.
    #[allow(clippy::too_many_arguments)]
    pub fn render_with(
        &mut self,
        gpu: &Gpu,
        target: &wgpu::TextureView,
        width: u32,
        height: u32,
        cam: &Camera,
        light: &Lighting,
        extra: &dyn WorldPasses,
    ) {
        let device = &gpu.device;
        if !matches!(self.depth, Some((_, w, h)) if w == width && h == height) {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("depth"),
                size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            self.depth = Some((tex.create_view(&Default::default()), width, height));
        }
        gpu.queue.write_buffer(
            &self.frame_buf,
            0,
            bytemuck::bytes_of(&{
                let mut u = FrameUniform::new(cam, light, self.window_emission);
                // pkg-worldhosts-passes
                if let Some(h) = self.haze {
                    u.haze = [[h[0], h[1], h[2], h[3]], [h[4], h[5], h[6], h[7]]];
                }
                u
            }),
        );
        #[rustfmt::skip]
        let sky: [f32; 12] = [
            self.sky_fill[0], self.sky_fill[1], self.sky_fill[2], light.sky_fog_mix,
            cam.yaw, cam.pitch, (cam.fov_y_rad / 2.0).tan(), cam.aspect,
            self.sky_span, 0.0, 0.0, 0.0,
        ];
        gpu.queue.write_buffer(&self.sky_buf, 0, bytemuck::cast_slice(&sky));
        self.fx.prepare(gpu, &self.textures, width, height);

        let mut enc = device.create_command_encoder(&Default::default());
        let sun =
            (self.sun_on && crate::sun_shadow::sun_casts(light.sun_scale, light.light_dir)).then_some(light.light_dir);
        if let Some(vps) = self.sun.prepare(gpu, cam.eye, sun) {
            self.draw_sun_map(&mut enc, &vps);
        }
        {
            let c = self.inside_clear.unwrap_or(self.sky_clear);
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("world"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: c[0] as f64,
                            g: c[1] as f64,
                            b: c[2] as f64,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth.as_ref().expect("made above").0,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.frame_bg, &[]);
            let mut glass = false;
            pass.set_pipeline(&self.world);
            pass.set_bind_group(3, &self.sun.receiver, &[]);
            let whole = (self.meshes.iter().zip(&self.mesh_cast).enumerate())
                .filter(|(i, (_, (_, s)))| !self.movers.hidden.contains(i) && !self.cast_only.contains(s))
                .map(|(_, (m, _))| (m, &m.model, std::borrow::Cow::Borrowed(&m.draws[..])));
            for (m, model, draws) in whole.chain(self.movers.draws(&self.meshes)) {
                pass.set_vertex_buffer(0, m.vbuf.slice(..));
                pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_bind_group(2, model, &[]);
                for (range, key) in draws.iter() {
                    let window = self.window_textures.contains(key);
                    if window != glass {
                        pass.set_pipeline(if window { &self.world_glass } else { &self.world });
                        glass = window;
                    }
                    pass.set_bind_group(1, self.textures.get(*key), &[]);
                    pass.draw_indexed(range.clone(), 0, 0..1);
                }
            }
            // Opaque cloth, depth written, after the town it hangs on.
            self.banners.draw(&mut pass, &self.textures);
            let frame_bg = &self.frame_bg;
            let stage = |pass: &mut wgpu::RenderPass<'_>, s: Stage| {
                extra.draw(s, pass);
                pass.set_bind_group(0, frame_bg, &[]);
            };
            stage(&mut pass, Stage::Opaque);
            if self.inside_clear.is_none() {
                pass.set_pipeline(&self.sky);
                pass.set_bind_group(1, &self.sky_bg, &[]);
                pass.draw(0..3, 0..1);
            }
            stage(&mut pass, Stage::Sky);
            // The water before every flat, as the JS hosts draw it: a flat standing in it is not tinted by it.
            self.water.draw(&mut pass);
            stage(&mut pass, Stage::Water);
            pass.set_pipeline(&self.flats);
            pass.set_bind_group(3, &self.sun.receiver, &[]);
            for b in self.batches.iter().chain(&self.fx_flats).chain(&self.mover_flats) {
                pass.set_vertex_buffer(0, b.vbuf.slice(..));
                pass.set_index_buffer(b.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_bind_group(1, self.textures.get(b.texture), &[]);
                pass.set_bind_group(2, &b.size, &[]);
                pass.draw_indexed(0..b.index_count, 0, 0..1);
            }
            if !self.blended.is_empty() {
                // Back to front, so a translucent foe behind another shows through it.
                let d2 = |b: &GpuBatch| (0..3).map(|k| (b.centre[k] - cam.eye[k]).powi(2)).sum::<f32>();
                let mut order: Vec<&GpuBatch> = self.blended.iter().collect();
                order.sort_by(|a, b| d2(b).total_cmp(&d2(a)));
                pass.set_pipeline(&self.flats_blended);
                pass.set_bind_group(3, &self.sun.receiver, &[]);
                for b in order {
                    pass.set_vertex_buffer(0, b.vbuf.slice(..));
                    pass.set_index_buffer(b.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                    pass.set_bind_group(1, self.textures.get(b.texture), &[]);
                    pass.set_bind_group(2, &b.size, &[]);
                    pass.draw_indexed(0..b.index_count, 0, 0..1);
                }
            }
            stage(&mut pass, Stage::Flats);
            // After every world pass, as the JS hosts draw the fall and the kill effects; the screen last.
            self.fx.draw_world(&mut pass);
            stage(&mut pass, Stage::Last);
            self.fx.draw_screen(&mut pass, &self.textures);
        }
        gpu.queue.submit([enc.finish()]);
    }

    /// The sun's cascades (shadowPass.js's sun replay): every casting mesh and standing flat drawn again from the sun
    /// into its layer. A scene mesh is culled per cascade by its sphere; the moving meshes and the flats are not.
    fn draw_sun_map(&self, enc: &mut wgpu::CommandEncoder, vps: &[crate::camera::Mat4; 3]) {
        use crate::sun_shadow::{sphere_in_cascade, SHADOW_FLAT_MIN_HEIGHT, SHADOW_NO_CAST_ARCHIVES};
        let Some(layers) = self.sun.layers.as_ref() else { return };
        let casts =
            |b: &&GpuBatch| b.height >= SHADOW_FLAT_MIN_HEIGHT && !SHADOW_NO_CAST_ARCHIVES.contains(&b.texture.archive);
        for (c, view) in layers.iter().enumerate() {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("sun map"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.frame_bg, &[]);
            pass.set_bind_group(1, &self.sun.cascade_bg[c], &[]);
            pass.set_pipeline(&self.sun.mesh);
            let whole = (self.meshes.iter().zip(&self.mesh_cast).enumerate())
                .filter(|(i, (_, (sphere, s)))| {
                    !self.movers.hidden.contains(i) && !self.no_cast.contains(s) && sphere_in_cascade(&vps[c], *sphere)
                })
                .map(|(_, (m, _))| (m, &m.model, std::borrow::Cow::Borrowed(&m.draws[..])));
            for (m, model, draws) in whole.chain(self.movers.draws(&self.meshes)) {
                pass.set_vertex_buffer(0, m.vbuf.slice(..));
                pass.set_index_buffer(m.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_bind_group(3, model, &[]);
                for (range, key) in draws.iter() {
                    pass.set_bind_group(2, self.textures.get(*key), &[]);
                    pass.draw_indexed(range.clone(), 0, 0..1);
                }
            }
            pass.set_pipeline(&self.sun.flat);
            for b in self.batches.iter().chain(&self.mover_flats).filter(casts) {
                pass.set_vertex_buffer(0, b.vbuf.slice(..));
                pass.set_index_buffer(b.ibuf.slice(..), wgpu::IndexFormat::Uint32);
                pass.set_bind_group(2, self.textures.get(b.texture), &[]);
                pass.set_bind_group(3, &b.size, &[]);
                pass.draw_indexed(0..b.index_count, 0, 0..1);
            }
        }
    }

    /// Draw one frame offscreen and read it back: RGBA8, rows top-down (PNG order; GL's readPixels is bottom-up).
    pub fn render_to_rgba(&mut self, gpu: &Gpu, width: u32, height: u32, cam: &Camera, light: &Lighting) -> Vec<u8> {
        let device = &gpu.device;
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("offscreen"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: crate::gpu::OFFSCREEN_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        self.render(gpu, &tex.create_view(&Default::default()), width, height, cam, light);
        let row = width * 4;
        let padded = row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: (padded * height) as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(height),
                },
            },
            size,
        );
        gpu.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("readback map"));
        device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).expect("device poll");
        let data = slice.get_mapped_range().expect("readback range");
        let mut out = Vec::with_capacity((row * height) as usize);
        for r in 0..height {
            let at = (r * padded) as usize;
            out.extend_from_slice(&data[at..at + row as usize]);
        }
        out
    }
}

pub(crate) fn buffer(device: &wgpu::Device, contents: &[u8], usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents, usage })
}

fn sky_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    let f = wgpu::ShaderStages::FRAGMENT;
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("sky"),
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
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: f,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    })
}

fn sky_bind_group(
    gpu: &Gpu,
    layout: &wgpu::BindGroupLayout,
    buf: &wgpu::Buffer,
    pano: &SkyPanorama,
) -> wgpu::BindGroup {
    let view = upload_rgba(&gpu.device, &gpu.queue, pano.width, pano.height, &pano.rgba);
    // src/render/skyRenderer.js: REPEAT round the horizon, CLAMP_TO_EDGE up and down, NEAREST both ways.
    let sampler = gpu.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("sky"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        ..Default::default()
    });
    gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("sky"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&sampler) },
            wgpu::BindGroupEntry { binding: 2, resource: buf.as_entire_binding() },
        ],
    })
}
