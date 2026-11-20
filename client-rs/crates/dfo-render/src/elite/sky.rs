//! THE SKY (`src/render/eliteGates/egSkyPass.js` EgSkyPass and `src/render/eliteGates/egSkyMap.js` EgSkyMap): each band's realm painted
//! into a 512 x 512 octahedral map a quadrant a call by the band's own painter (the Deadlands, the Soul Cairn, the
//! Evergloam, the Havoc Wellhead), and fetched by one triangle at the far plane, only where nothing nearer has drawn.
//! Nothing is fetched until the map holds its band whole.
//!
//! The painters' colours are the band's air (`src/world/eliteGates/egAtmos.js`, dfo-scene `elite::atmos`), handed in as
//! [`SkyAir`]: dfo-render reads no game tables of its own.

use super::{eg_shader, v3};
use crate::renderer::{buffer, pipeline, uniform_group, uniform_layout, PipeDesc};
use crate::Gpu;

/// EG_SKY_MAP: the map's side (texels).
pub const EG_SKY_MAP: u32 = 512;
/// EG_SKY_PERIOD: every live drift is whole cycles over this many seconds (the Hour's sky period).
pub const EG_SKY_PERIOD: f64 = 720.0;
/// EG_SKY_STEPS (SD_SKY_STEPS): the pixel law's steps on the lane and on the classic set.
pub const EG_SKY_STEPS_LANE: f32 = 10.0;
pub const EG_SKY_STEPS_CLASSIC: f32 = 8.0;
/// EG_SKY_LIGHT.pow: the realm's light behind the haze is the host's gain taken to this.
pub const EG_SKY_LIGHT_POW: f64 = 0.5;
/// EG_SKY_HAZE: a band a row - how fast the fog gives way above the line and below it (1/rad), and the far
/// landmarks' share of their elevation.
pub const EG_SKY_HAZE: [[f64; 3]; 4] = [[16.0, 7.0, 0.6], [11.0, 4.5, 0.5], [14.0, 6.0, 0.5], [10.0, 6.0, 0.5]];
/// EG_SKY_MOON's elevation and angular radius.
pub const EG_SKY_MOON_ELEV: f64 = 0.3;
pub const EG_SKY_MOON_R: f64 = 0.21;

/// egSkyClock: the sky's clock wrapped to the period (in double, before it reaches a float).
pub fn eg_sky_clock(seconds: f64) -> f64 {
    ((seconds % EG_SKY_PERIOD) + EG_SKY_PERIOD) % EG_SKY_PERIOD
}

/// egSkyLift: the realm's light at the host's `gain`.
pub fn eg_sky_lift(gain: f64) -> f64 {
    gain.max(0.0).powf(EG_SKY_LIGHT_POW)
}

/// egSkyHaze: the share of the fog a ray at elevation `e` (rad) keeps in `band`.
pub fn eg_sky_haze(band: usize, e: f64) -> f64 {
    let h = EG_SKY_HAZE[band];
    if e >= 0.0 {
        (-e * h[0]).exp()
    } else {
        (e * h[1]).exp()
    }
}

/// src/render/deadlands.js skyGain: the frame's fog colour over the band's own, by its red, at most 1.5 (1 without both).
pub fn sky_gain(fog: Option<[f32; 3]>, band_fog: [f64; 3]) -> f64 {
    let (want, have) = (band_fog[0], fog.map_or(0.0, |f| f64::from(f[0])));
    if want > 0.0 && have > 0.0 {
        (have / want).min(1.5)
    } else {
        1.0
    }
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    v.map(|x| x / l)
}

/// EG_SKY_MOON: its centre's direction on the Evergloam's key light's own bearing, its face's right and up, its
/// azimuth.
pub fn eg_sky_moon(key_dir: [f64; 3]) -> ([f64; 3], [f64; 3], [f64; 3], f64) {
    let az = key_dir[0].atan2(key_dir[2]);
    let e = EG_SKY_MOON_ELEV;
    let m = [e.cos() * az.sin(), e.sin(), e.cos() * az.cos()];
    let r1 = unit([m[2], 0.0, -m[0]]);
    let u1 = cross(m, r1);
    let (up, right) = if u1[1] < 0.0 { (u1.map(|v| -v), r1.map(|v| -v)) } else { (u1, r1) };
    (m, right, up, m[0].atan2(m[2]))
}

/// EG_SKY_STREAM and its frame: the soul-stream's pole and two directions across it.
pub fn eg_sky_stream() -> [[f64; 3]; 3] {
    let p = unit([0.35, 0.25, -0.9]);
    let a = if p[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let s1 = unit(cross(p, a));
    [p, s1, cross(p, s1)]
}

/// A band's air as its painter reads it: the sky's named colours (`zenith`, `horizon`, `deep`, `glow` and the band's
/// own) and its key light's direction (the Evergloam's moon hangs on it).
#[derive(Clone, Debug)]
pub struct SkyAir {
    pub sky: Vec<(&'static str, [f64; 3])>,
    pub key_dir: [f64; 3],
}

/// The band's painter's WGSL (EG_SKY_PAINT_FS[band]): the head and its body, the band's air written in.
pub fn eg_sky_paint_source(band: usize, air: &SkyAir) -> String {
    let body = [
        include_str!("../shaders/eg_sky_paint_0.wgsl"),
        include_str!("../shaders/eg_sky_paint_1.wgsl"),
        include_str!("../shaders/eg_sky_paint_2.wgsl"),
        include_str!("../shaders/eg_sky_paint_3.wgsl"),
    ][band];
    let h = EG_SKY_HAZE[band];
    let mut s = [include_str!("../shaders/eg_sky_paint_head.wgsl"), body]
        .join("\n")
        .replace("HAZE_UP_V", &format!("{:.4}", h[0]))
        .replace("HAZE_DOWN_V", &format!("{:.4}", h[1]))
        .replace("HAZE_FAR_V", &format!("{:.4}", h[2]));
    let mut names: Vec<_> = air.sky.iter().collect();
    names.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    for (name, c) in names {
        s = s.replace(&format!("SKY_{}", name.to_uppercase()), &v3(*c));
    }
    let [p, a, b] = eg_sky_stream();
    let (m, r, u, az) = eg_sky_moon(air.key_dir);
    s.replace("STREAM_A_V", &v3(a))
        .replace("STREAM_B_V", &v3(b))
        .replace("STREAM_V", &v3(p))
        .replace("MOON_R_V", &v3(r))
        .replace("MOON_U_V", &v3(u))
        .replace("MOON_AZ_V", &format!("{az:.4}"))
        .replace("MOON_V", &v3(m))
}

/// THE MAP: its target and its painters (a band's built the first time it paints), painted a quadrant a call - all
/// four when it held another band. `lite` (the phones' tier): a quadrant every fourth call.
pub struct EgSkyMap {
    target: wgpu::Texture,
    view: wgpu::TextureView,
    air: [SkyAir; 4],
    painters: [Option<wgpu::RenderPipeline>; 4],
    layout: wgpu::BindGroupLayout,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    quad: wgpu::Buffer,
    lite: bool,
    /// The band the map holds (-1: none yet), the next quadrant, the calls made, the quadrants painted.
    pub band: i32,
    pub next: u32,
    pub calls: u32,
    pub painted: u32,
}

impl EgSkyMap {
    pub fn new(device: &wgpu::Device, air: [SkyAir; 4], lite: bool) -> Self {
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("eg sky map"),
            size: wgpu::Extent3d { width: EG_SKY_MAP, height: EG_SKY_MAP, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&Default::default());
        let layout = uniform_layout(device, wgpu::ShaderStages::FRAGMENT);
        let (ubuf, group) = uniform_group(device, &layout, &[0u8; 16]);
        let strip: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
        EgSkyMap {
            target,
            view,
            air,
            painters: [None, None, None, None],
            layout,
            ubuf,
            group,
            quad: buffer(device, bytemuck::cast_slice(&strip), wgpu::BufferUsages::VERTEX),
            lite,
            band: -1,
            next: 0,
            calls: 0,
            painted: 0,
        }
    }

    fn painter(&mut self, device: &wgpu::Device, b: usize) -> &wgpu::RenderPipeline {
        let (air, layout) = (&self.air[b], &self.layout);
        self.painters[b].get_or_insert_with(|| {
            let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("eg sky paint"),
                source: wgpu::ShaderSource::Wgsl(eg_sky_paint_source(b, air).into()),
            });
            let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("eg sky paint"),
                bind_group_layouts: &[Some(layout)],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("eg sky paint"),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: None,
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba8Unorm,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        })
    }

    /// Whether the map holds band `band` whole (the fetch draws only then).
    pub fn holds(&self, band: i32) -> bool {
        self.band == band && self.painted >= 4
    }

    /// Paint band `band`'s next quadrant at `seconds` on the sky's clock - the whole map when it held another band.
    /// Answers whether it painted.
    pub fn paint(&mut self, gpu: &Gpu, band: i32, seconds: f64) -> bool {
        let b = band.clamp(0, 3);
        let all = self.band != b || self.painted < 4;
        self.calls = self.calls.wrapping_add(1);
        if !all && self.lite && (self.calls & 3) != 0 {
            return false;
        }
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&[eg_sky_clock(seconds) as f32, 0.0, 0.0, 0.0]));
        let next = self.next;
        self.painter(&gpu.device, b as usize);
        let pipe = self.painters[b as usize].as_ref().expect("built above");
        let mut enc = gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("eg sky paint"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.quad.slice(..));
            let h = (EG_SKY_MAP / 2) as f32;
            for k in 0..4u32 {
                if !all && k != next {
                    continue;
                }
                pass.set_viewport((k & 1) as f32 * h, (k >> 1) as f32 * h, h, h, 0.0, 1.0);
                pass.draw(0..4, 0..1);
            }
        }
        gpu.queue.submit([enc.finish()]);
        if all {
            self.band = b;
            self.painted = 4;
            self.next = 0;
        } else {
            self.next = (self.next + 1) & 3;
            self.painted += 1;
        }
        true
    }

    /// The map's texture (tests read it back; the fetch samples it).
    pub fn texture(&self) -> &wgpu::Texture {
        &self.target
    }
}

pub struct SkyPass {
    pipeline: wgpu::RenderPipeline,
    tri: wgpu::Buffer,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    /// The painted map it owns.
    pub map: EgSkyMap,
    /// Whether the last `set` will draw.
    pub drawn: bool,
}

impl SkyPass {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        air: [SkyAir; 4],
        lite: bool,
    ) -> Self {
        let f = wgpu::ShaderStages::FRAGMENT;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("eg sky"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: f,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: f,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let module = eg_shader(device, "eg sky", include_str!("../shaders/eg_sky.wgsl"));
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "eg sky",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                })],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::LessEqual, // only where nothing nearer has drawn
                blend: None,
            },
        );
        let map = EgSkyMap::new(device, air, lite);
        let ubuf = buffer(device, &[0u8; 32], wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST);
        let tex_view = map.texture().create_view(&Default::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("eg sky"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&tex_view) },
                wgpu::BindGroupEntry { binding: 1, resource: ubuf.as_entire_binding() },
            ],
        });
        let tri: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
        SkyPass {
            pipeline,
            tri: buffer(device, bytemuck::cast_slice(&tri), wgpu::BufferUsages::VERTEX),
            ubuf,
            group,
            map,
            drawn: false,
        }
    }

    /// Band `band`'s map's next quadrant at `seconds` (EgSkyPass.paint).
    pub fn paint(&mut self, gpu: &Gpu, band: i32, seconds: f64) -> bool {
        self.map.paint(gpu, band, seconds)
    }

    /// Fetch band `band`'s sky this frame: `gain` the band's fog against the frame's, `fog` the frame's fog colour (the
    /// haze), `steps` the pixel law's. Nothing (false) until the map holds the band whole.
    pub fn set(&mut self, gpu: &Gpu, band: i32, gain: f64, fog: [f32; 3], steps: f32) -> bool {
        self.drawn = self.map.holds(band);
        if self.drawn {
            let u: [f32; 8] = [eg_sky_lift(gain) as f32, steps, 0.0, 0.0, fog[0], fog[1], fog[2], 0.0];
            gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&u));
        }
        self.drawn
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if !self.drawn {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, &self.group, &[]);
        pass.set_vertex_buffer(0, self.tri.slice(..));
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::*;
    use super::*;

    /// The four bands' air as src/world/eliteGates/egAtmos.js EG_ATMOS holds it (dfo-scene `elite::atmos` is its Rust home;
    /// dfo-render does not depend on it, so the test copies its numbers).
    pub(crate) fn air() -> [SkyAir; 4] {
        [
            SkyAir {
                sky: vec![
                    ("zenith", [0.1, 0.014, 0.011]),
                    ("horizon", [0.34, 0.05, 0.03]),
                    ("deep", [0.2, 0.045, 0.02]),
                    ("glow", [0.9, 0.38, 0.07]),
                    ("lid", [0.07, 0.02, 0.016]),
                    ("lit", [0.6, 0.19, 0.06]),
                    ("rock", [0.012, 0.004, 0.004]),
                    ("up", [0.85, 0.28, 0.05]),
                ],
                key_dir: unit([0.2, 0.75, 0.6]),
            },
            SkyAir {
                sky: vec![
                    ("zenith", [0.024, 0.014, 0.05]),
                    ("horizon", [0.14, 0.1, 0.22]),
                    ("deep", [0.08, 0.07, 0.13]),
                    ("glow", [0.3, 0.28, 0.42]),
                    ("star", [0.78, 0.84, 1.0]),
                    ("soul", [0.42, 0.9, 1.0]),
                    ("aurora", [0.5, 0.46, 0.72]),
                    ("hem", [0.5, 0.88, 0.92]),
                    ("rock", [0.02, 0.016, 0.03]),
                    ("up", [0.42, 0.44, 0.5]),
                ],
                key_dir: unit([-0.3, 0.8, 0.4]),
            },
            SkyAir {
                sky: vec![
                    ("zenith", [0.003, 0.0035, 0.008]),
                    ("horizon", [0.022, 0.026, 0.046]),
                    ("deep", [0.004, 0.005, 0.009]),
                    ("glow", [0.5, 0.55, 0.66]),
                    ("moon", [0.42, 0.45, 0.52]),
                    ("mare", [0.22, 0.24, 0.29]),
                    ("high", [0.56, 0.6, 0.68]),
                    ("halo", [0.09, 0.11, 0.17]),
                    ("star", [0.62, 0.66, 0.76]),
                    ("aurora", [0.5, 0.55, 0.62]),
                    ("rock", [0.004, 0.004, 0.007]),
                    ("up", [0.01, 0.01, 0.015]),
                ],
                key_dir: unit([-0.55, 0.45, 0.7]),
            },
            SkyAir {
                sky: vec![
                    ("zenith", [0.1, 0.022, 0.011]),
                    ("horizon", [0.42, 0.12, 0.03]),
                    ("deep", [0.06, 0.022, 0.015]),
                    ("glow", [0.92, 0.38, 0.07]),
                    ("lid", [0.085, 0.032, 0.02]),
                    ("lit", [0.68, 0.26, 0.06]),
                    ("rock", [0.032, 0.024, 0.022]),
                    ("fire", [1.0, 0.62, 0.22]),
                    ("up", [1.0, 0.36, 0.06]),
                ],
                key_dir: unit([0.4, 0.7, -0.5]),
            },
        ]
    }

    /// The map's texels, row 0 first (the texel row the fetch's textureLoad reads as 0).
    fn read_map(g: &Gpu, map: &EgSkyMap) -> Vec<u8> {
        let n = EG_SKY_MAP;
        let buf = g.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(n * n * 4),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = g.device.create_command_encoder(&Default::default());
        enc.copy_texture_to_buffer(
            map.texture().as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(n * 4), rows_per_image: Some(n) },
            },
            wgpu::Extent3d { width: n, height: n, depth_or_array_layers: 1 },
        );
        g.queue.submit([enc.finish()]);
        let slice = buf.slice(..);
        slice.map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        g.device.poll(wgpu::PollType::Wait { submission_index: None, timeout: None }).expect("poll");
        slice.get_mapped_range().expect("range").to_vec()
    }

    /// With DFO_EG_SKY_SHOT=<dir>: each band's map painted at 10 s, written raw (512 x 512 RGBA, row 0 first) as
    /// rs_band<b>.rgba, for the side-by-side against EgSkyMap's own paint in a browser (the report's diff).
    #[test]
    fn shot_the_maps_when_asked() {
        let Some(dir) = std::env::var_os("DFO_EG_SKY_SHOT") else { return };
        let Some(g) = gpu() else { return };
        for band in 0..4 {
            let mut m = EgSkyMap::new(&g.device, air(), false);
            assert!(m.paint(&g, band, 10.0));
            std::fs::write(std::path::Path::new(&dir).join(format!("rs_band{band}.rgba")), read_map(&g, &m)).unwrap();
        }
    }

    #[test]
    fn the_clock_wraps_and_the_haze_is_all_fog_on_the_line() {
        assert_eq!(eg_sky_clock(-1.0), 719.0);
        assert_eq!(eg_sky_clock(1441.5), 1.5);
        for b in 0..4 {
            assert_eq!(eg_sky_haze(b, 0.0), 1.0);
            assert!(eg_sky_haze(b, 0.5) < eg_sky_haze(b, 0.1));
        }
        assert!((eg_sky_lift(0.25) - 0.5).abs() < 1e-12);
        assert_eq!(eg_sky_lift(-1.0), 0.0);
        assert_eq!(sky_gain(None, [0.16, 0.05, 0.03]), 1.0);
        assert!((sky_gain(Some([0.08, 0.0, 0.0]), [0.16, 0.05, 0.03]) - 0.5).abs() < 1e-6);
        assert_eq!(sky_gain(Some([1.0, 0.0, 0.0]), [0.16, 0.05, 0.03]), 1.5);
    }

    #[test]
    fn the_moon_hangs_on_the_key_lights_bearing_and_its_face_stands_upright() {
        let (m, r, u, az) = eg_sky_moon(unit([-0.55, 0.45, 0.7]));
        assert!((az - (-0.55f64).atan2(0.7)).abs() < 1e-12);
        assert!((m[1] - EG_SKY_MOON_ELEV.sin()).abs() < 1e-12);
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        assert!(dot(m, r).abs() < 1e-12 && dot(m, u).abs() < 1e-12 && u[1] > 0.0);
        let [p, a, b] = eg_sky_stream();
        assert!(dot(p, a).abs() < 1e-12 && dot(p, b).abs() < 1e-12 && dot(a, b).abs() < 1e-12);
    }

    #[test]
    fn every_painter_writes_all_its_colours_in() {
        for (b, a) in air().iter().enumerate() {
            let s = eg_sky_paint_source(b, a);
            for tok in ["= SKY_", "_V;", "HAZE_UP_V"] {
                assert!(!s.contains(tok), "band {b} keeps {tok}");
            }
        }
    }

    #[test]
    fn the_map_is_painted_whole_for_a_new_band_then_a_quadrant_a_call_and_the_fetch_waits_for_it() {
        let Some(g) = gpu() else { return };
        let c = cam();
        let f = frame(&g, &c, None);
        for band in 0..4 {
            let mut p = SkyPass::new(&g.device, crate::OFFSCREEN_FORMAT, &f.layout, air(), false);
            assert!(!p.set(&g, band, 1.0, [0.0; 3], EG_SKY_STEPS_LANE), "nothing before the paint");
            assert!(p.paint(&g, band, 10.0));
            assert_eq!((p.map.band, p.map.painted, p.map.next), (band, 4, 0));
            assert!(p.paint(&g, band, 11.0));
            assert_eq!((p.map.painted, p.map.next), (5, 1));
            assert!(p.set(&g, band, 1.0, [0.0; 3], EG_SKY_STEPS_LANE));
            let img = shot(&g, 32, 32, [0.0, 1.0, 0.0], &f, |pass| p.draw(pass));
            assert!(img.chunks(4).all(|q| q[1] < 250), "band {band}: the sky covers the clear");
            assert!(lit(&img) > 0, "band {band}: the sky is not black");
        }
        let mut lite = EgSkyMap::new(&g.device, air(), true);
        assert!(lite.paint(&g, 2, 0.0));
        let painted: Vec<bool> = (0..8).map(|_| lite.paint(&g, 2, 0.0)).collect();
        assert_eq!(painted.iter().filter(|&&b| b).count(), 2, "the lite tier paints every fourth call");
    }
}
