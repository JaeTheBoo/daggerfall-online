//! THE MOTES (`src/render/eliteGates/egMotes.js` EgMotesPass and its law): a band's kinds of mote - the Galleries'
//! embers and ash, the Cairn's soul-motes, the Shade's moon-dust, the Wellhead's sparks and cinders - in one draw about
//! the hall the eye stands in, faded off every floor's top. The band's counts and colours are its air's
//! (`src/world/eliteGates/egAtmos.js` `motes`), handed in; the hall's floors come from dfo-hosts' `eg_look_draw`
//! (egMoteFloors), eight floats a floor.

use super::{eg_shader, wf, ADD};
use crate::renderer::{buffer, pipeline, uniform_group, uniform_layout, PipeDesc};
use crate::Gpu;

/// EG_MOTE_CELL: the field's cell (m).
pub const EG_MOTE_CELL: f64 = 48.0;
/// EG_MOTE_FLOOR: clear, ease, under, margin (m) and the most floors a hall.
pub const EG_MOTE_FLOOR_CLEAR: f64 = 3.0;
pub const EG_MOTE_FLOOR_EASE: f64 = 1.5;
pub const EG_MOTE_FLOOR_UNDER: f64 = 1.0;
pub const EG_MOTE_FLOOR_MARGIN: f64 = 1.0;
pub const EG_MOTE_FLOOR_MAX: usize = 40;
/// EG_MOTE_PX: the least a mote is drawn across, the most, and the most drawn as one solid dot (px).
pub const EG_MOTE_PX: [f64; 3] = [2.0, 24.0, 3.0];
/// EG_MOTE_LITE: the phones' share of each kind.
pub const EG_MOTE_LITE: f64 = 0.5;
/// The air's clock period (EG_SKY_PERIOD).
const PERIOD: f64 = 720.0;

/// A kind of mote and how it moves (EG_MOTE_KINDS): up (+1) or down, the heights it lives between (m), its lives a
/// period, its size (m), its sway (m) and sways a life, its wind (whole cells a period), hot, glow, breathe, glint.
#[derive(Clone, Copy, Debug)]
pub struct MoteKind {
    pub name: &'static str,
    pub rise: f64,
    pub y: [f64; 2],
    pub turns: [f64; 2],
    pub size: [f64; 2],
    pub sway: f64,
    pub flutter: f64,
    pub wind: f64,
    pub hot: f64,
    pub glow: f64,
    pub breathe: f64,
    pub glint: f64,
}

/// EG_MOTE_KINDS, by id.
#[rustfmt::skip]
pub const EG_MOTE_KINDS: [MoteKind; 6] = [
    MoteKind { name: "ember", rise: 1.0, y: [-20.0, 20.0], turns: [36.0, 60.0], size: [0.1, 0.16], sway: 0.9, flutter: 2.0, wind: 1.0, hot: 1.0, glow: 1.0, breathe: 0.0, glint: 0.0 },
    MoteKind { name: "ash", rise: -1.0, y: [-18.0, 22.0], turns: [16.0, 28.0], size: [0.14, 0.24], sway: 1.6, flutter: 5.0, wind: 1.0, hot: 0.0, glow: 0.0, breathe: 0.0, glint: 0.0 },
    MoteKind { name: "soul", rise: 1.0, y: [-16.0, 20.0], turns: [10.0, 18.0], size: [0.14, 0.24], sway: 1.4, flutter: 1.5, wind: 0.0, hot: 0.0, glow: 1.0, breathe: 1.0, glint: 0.0 },
    MoteKind { name: "dust", rise: -1.0, y: [-16.0, 22.0], turns: [12.0, 20.0], size: [0.08, 0.14], sway: 0.7, flutter: 2.0, wind: 1.0, hot: 0.0, glow: 1.0, breathe: 0.0, glint: 1.0 },
    MoteKind { name: "spark", rise: 1.0, y: [-20.0, 20.0], turns: [70.0, 120.0], size: [0.08, 0.13], sway: 1.2, flutter: 4.0, wind: 2.0, hot: 1.0, glow: 1.0, breathe: 0.0, glint: 0.0 },
    MoteKind { name: "cinder", rise: -1.0, y: [-18.0, 22.0], turns: [28.0, 46.0], size: [0.18, 0.3], sway: 1.1, flutter: 4.0, wind: 2.0, hot: 0.0, glow: 0.0, breathe: 0.0, glint: 0.0 },
];

/// A kind's id by its name (the air's `kind`).
pub fn mote_kind_id(name: &str) -> Option<usize> {
    EG_MOTE_KINDS.iter().position(|k| k.name == name)
}

/// One of a band's kinds as its air holds it: the kind, how many, its colours (cold and hot).
#[derive(Clone, Copy, Debug)]
pub struct BandMotes {
    pub kind: &'static str,
    pub n: u32,
    pub lo: [f64; 3],
    pub hi: [f64; 3],
}

fn lite_n(n: u32, lite: bool) -> u32 {
    if lite {
        (f64::from(n) * EG_MOTE_LITE).round() as u32
    } else {
        n
    }
}

/// egMoteCount: a band's motes in all (the lite tier's share with `lite`).
pub fn eg_mote_count(motes: &[BandMotes], lite: bool) -> usize {
    motes.iter().map(|m| lite_n(m.n, lite) as usize).sum()
}

/// egMoteLayout: one vertex a mote - its kind's id and three draws in [0, 1) - band `band`'s kinds in its counts.
/// Seeded and pure: the same band, the same air on every screen.
pub fn eg_mote_layout(band: u32, motes: &[BandMotes], lite: bool, seed: u32) -> Vec<f32> {
    // `band * 0x9e3779b1` is a JS double before the xor's ToInt32 wraps it
    let mut x = seed ^ ((f64::from(band) * 2_654_435_761.0) as u64 as u32);
    let mut r = || {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from(x) / 4_294_967_296.0) as f32
    };
    let mut out = Vec::with_capacity(eg_mote_count(motes, lite) * 4);
    for m in motes {
        let id = mote_kind_id(m.kind).map_or(0.0, |i| i as f32);
        for _ in 0..lite_n(m.n, lite) {
            out.push(id);
            out.push(r());
            out.push(r());
            out.push(r());
        }
    }
    out
}

/// The default seed of egMoteLayout.
pub const EG_MOTE_SEED: u32 = 0xe61007;

/// egMoteFloorKeep: the share of a mote's light left at `p` by the floors (eight floats each - egMoteFloors' shape).
pub fn eg_mote_floor_keep(floors: &[[f32; 8]], p: [f64; 3]) -> f64 {
    let mut k: f64 = 1.0;
    let sm = |a: f64, b: f64, x: f64| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    for f in floors {
        let f = f.map(f64::from);
        let (kind, top, clear) = (f[0], f[6], f[7]);
        let low = if kind < 0.5 {
            f[4]
        } else if kind < 1.5 {
            f[5]
        } else {
            top
        };
        let dy = p[1] - top;
        if p[1] < low - EG_MOTE_FLOOR_UNDER || dy > clear + EG_MOTE_FLOOR_EASE {
            continue;
        }
        let d = if kind < 0.5 {
            (p[0] - f[1]).hypot(p[2] - f[2]) - f[3]
        } else if kind < 1.5 {
            (f[1] - p[0]).max(p[0] - f[3]).max(f[2] - p[2]).max(p[2] - f[4])
        } else {
            let (ax, az, dx, dz) = (f[1], f[2], f[3] - f[1], f[4] - f[2]);
            let l2 = dx * dx + dz * dz;
            let t = (((p[0] - ax) * dx + (p[2] - az) * dz) / if l2 == 0.0 { 1.0 } else { l2 }).clamp(0.0, 1.0);
            (p[0] - ax - dx * t).hypot(p[2] - az - dz * t) - f[5]
        };
        if d > EG_MOTE_FLOOR_MARGIN {
            continue;
        }
        k = k.min(sm(clear, clear + EG_MOTE_FLOOR_EASE, dy));
    }
    k
}

/// The pass's WGSL: its law's tables and the kinds' colours (`colours` by kind id, cold and hot) written in.
pub fn eg_motes_source(colours: &[([f64; 3], [f64; 3]); 6]) -> String {
    let v4 = |a: [f64; 4]| format!("vec4<f32>({}, {}, {}, {})", wf(a[0]), wf(a[1]), wf(a[2]), wf(a[3]));
    let v3 = |a: [f64; 3]| format!("vec3<f32>({}, {}, {})", wf(a[0]), wf(a[1]), wf(a[2]));
    let rows = |f: &dyn Fn(&MoteKind) -> String| EG_MOTE_KINDS.iter().map(f).collect::<Vec<_>>().join(", ");
    include_str!("../shaders/eg_motes.wgsl")
        .replace("FLOORS_X2", &(EG_MOTE_FLOOR_MAX * 2).to_string())
        .replace("FLOORS_N", &EG_MOTE_FLOOR_MAX.to_string())
        .replace("MOTE_CELL", &wf(EG_MOTE_CELL))
        .replace("F_UNDER_V", &wf(EG_MOTE_FLOOR_UNDER))
        .replace("F_EASE_V", &wf(EG_MOTE_FLOOR_EASE))
        .replace("F_MARGIN_V", &wf(EG_MOTE_FLOOR_MARGIN))
        .replace("PX_MIN_V", &wf(EG_MOTE_PX[0]))
        .replace("PX_MAX_V", &wf(EG_MOTE_PX[1]))
        .replace("PX_SOLID_V", &wf(EG_MOTE_PX[2]))
        .replace("KA_ROWS", &rows(&|k| v4([k.rise, k.y[0], k.y[1], k.sway])))
        .replace("KB_ROWS", &rows(&|k| v4([k.turns[0], k.turns[1], k.size[0], k.size[1]])))
        .replace("KC_ROWS", &rows(&|k| v4([k.flutter, k.wind, k.hot, k.breathe])))
        .replace("KD_ROWS", &rows(&|k| wf(k.glint)))
        .replace("GLOW_ROWS", &rows(&|k| wf(k.glow)))
        .replace("LO_ROWS", &colours.iter().map(|c| v3(c.0)).collect::<Vec<_>>().join(", "))
        .replace("HI_ROWS", &colours.iter().map(|c| v3(c.1)).collect::<Vec<_>>().join(", "))
}

/// The uniform block: eye, anchor, (time, px a metre, gain, floors), viewport, then two vec4s a floor.
const UNIFORM_FLOATS: usize = 16 + EG_MOTE_FLOOR_MAX * 8;

pub struct MotesPass {
    pipeline: wgpu::RenderPipeline,
    corners: wgpu::Buffer,
    seeds: Option<wgpu::Buffer>,
    ubuf: wgpu::Buffer,
    group: wgpu::BindGroup,
    lite: bool,
    floors: Vec<[f32; 8]>,
    anchor: [f32; 3],
    /// The band laid in the buffer (-1: none), how many motes, what the last frame drew.
    pub band: i32,
    pub count: usize,
    pub drawn: usize,
}

impl MotesPass {
    /// `colours` each kind's cold and hot colour by its id (EG_MOTE_COLOURS: the band whose air holds the kind).
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        colours: &[([f64; 3], [f64; 3]); 6],
        lite: bool,
    ) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = eg_shader(device, "eg motes", &eg_motes_source(colours));
        let pipeline = pipeline(
            device,
            format,
            PipeDesc {
                label: "eg motes",
                module: &module,
                layouts: &[frame_layout, &layout],
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 16,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &wgpu::vertex_attr_array![1 => Float32x4],
                    }),
                ],
                cull: None,
                depth_write: false,
                depth_compare: wgpu::CompareFunction::Less,
                blend: Some(ADD),
            },
        );
        let q: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
        let (ubuf, group) = uniform_group(device, &layout, &vec![0u8; UNIFORM_FLOATS * 4]);
        MotesPass {
            pipeline,
            corners: buffer(device, bytemuck::cast_slice(&q), wgpu::BufferUsages::VERTEX),
            seeds: None,
            ubuf,
            group,
            lite,
            floors: Vec::new(),
            anchor: [0.0; 3],
            band: -1,
            count: 0,
            drawn: 0,
        }
    }

    /// Band `band`'s layout (its air's `motes`) into the buffer - once a band. Answers whether it changed.
    pub fn set_band(&mut self, device: &wgpu::Device, band: i32, motes: &[BandMotes]) -> bool {
        let b = band.clamp(0, 3);
        if b == self.band {
            return false;
        }
        let data = eg_mote_layout(b as u32, motes, self.lite, EG_MOTE_SEED);
        self.count = data.len() / 4;
        self.seeds =
            (!data.is_empty()).then(|| buffer(device, bytemuck::cast_slice(&data), wgpu::BufferUsages::VERTEX));
        self.band = b;
        true
    }

    /// The hall the eye stands in: its floors (egMoteFloors, at most [`EG_MOTE_FLOOR_MAX`]) and its origin (the field's
    /// anchor, the scene's frame).
    pub fn set_hall(&mut self, floors: &[[f32; 8]], anchor: [f32; 3]) {
        self.floors = floors.iter().take(EG_MOTE_FLOOR_MAX).copied().collect();
        self.anchor = anchor;
    }

    /// This frame: `eye` the camera, `t` the air's clock (wrapped here), `gain` the band's light against its fog,
    /// `proj5` the projection's [5], the world image `vw` x `vh` px. Answers whether it will draw.
    #[allow(clippy::too_many_arguments)]
    pub fn set(&mut self, gpu: &Gpu, eye: [f32; 3], t: f64, gain: f64, proj5: f32, vw: f32, vh: f32) -> bool {
        self.drawn = 0;
        if self.band < 0 || self.count == 0 || !t.is_finite() {
            return false;
        }
        let mut u = vec![0f32; UNIFORM_FLOATS];
        u[..3].copy_from_slice(&eye);
        u[4..7].copy_from_slice(&self.anchor);
        u[8] = (((t % PERIOD) + PERIOD) % PERIOD) as f32;
        u[9] = vh.max(1.0) * proj5 / 2.0;
        u[10] = gain as f32;
        u[11] = self.floors.len() as f32;
        u[12] = vw.max(1.0);
        u[13] = vh.max(1.0);
        for (i, f) in self.floors.iter().enumerate() {
            u[16 + i * 8..24 + i * 8].copy_from_slice(f);
        }
        gpu.queue.write_buffer(&self.ubuf, 0, bytemuck::cast_slice(&u));
        self.drawn = self.count;
        true
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let Some(seeds) = &self.seeds else { return };
        if self.drawn == 0 {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(1, &self.group, &[]);
        pass.set_vertex_buffer(0, self.corners.slice(..));
        pass.set_vertex_buffer(1, seeds.slice(..));
        pass.draw(0..6, 0..self.count as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::super::harness::*;
    use super::*;

    const EMBERS: [BandMotes; 2] = [
        BandMotes { kind: "ember", n: 600, lo: [0.42, 0.08, 0.03], hi: [1.0, 0.66, 0.26] },
        BandMotes { kind: "ash", n: 360, lo: [0.12, 0.1, 0.09], hi: [0.3, 0.24, 0.21] },
    ];

    #[test]
    fn the_layout_is_the_jss_bit_for_bit() {
        // node: egMoteLayout(0) and egMoteLayout(3) from src/render/eliteGates/egMotes.js
        let v = eg_mote_layout(0, &EMBERS, false, EG_MOTE_SEED);
        assert_eq!(v.len(), 960 * 4);
        #[rustfmt::skip]
        let js: [f64; 8] = [0.0, 0.5124443769454956, 0.6854745149612427, 0.6848688721656799, 0.0, 0.5939593315124512, 0.40901848673820496, 0.7381316423416138];
        assert_eq!(&v[..8], &js.map(|x| x as f32));
        assert_eq!(v[600 * 4], 1.0, "the ash after the embers");
        let w = eg_mote_layout(3, &EMBERS, false, EG_MOTE_SEED);
        assert_eq!(&w[1..4], &[0.2285045087337494f64, 0.6922289729118347, 0.7067344188690186].map(|x| x as f32));
        assert_eq!(eg_mote_count(&EMBERS, true), 480);
    }

    #[test]
    fn a_mote_over_a_floor_is_gone_and_clear_of_it_whole() {
        let disc = [0.0, 0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 3.0];
        assert_eq!(eg_mote_floor_keep(&[disc], [0.0, 1.0, 0.0]), 0.0);
        assert_eq!(eg_mote_floor_keep(&[disc], [0.0, 10.0, 0.0]), 1.0);
        assert_eq!(eg_mote_floor_keep(&[disc], [20.0, 1.0, 0.0]), 1.0);
        let k = eg_mote_floor_keep(&[disc], [0.0, 3.75, 0.0]);
        assert!(k > 0.4 && k < 0.6, "half eased: {k}");
    }

    #[test]
    fn the_air_draws_about_the_eye() {
        let Some(g) = gpu() else { return };
        let c = cam();
        let f = frame(&g, &c, None);
        let colours = [EMBERS[0], EMBERS[1], EMBERS[0], EMBERS[0], EMBERS[0], EMBERS[1]].map(|m| (m.lo, m.hi));
        let mut p = MotesPass::new(&g.device, crate::OFFSCREEN_FORMAT, &f.layout, &colours, false);
        assert!(p.set_band(&g.device, 0, &EMBERS));
        assert!(!p.set_band(&g.device, 0, &EMBERS), "once a band");
        p.set_hall(&[], [0.0, 0.0, 0.0]);
        assert!(p.set(&g, c.eye, 100.0, 1.0, c.proj()[5], 64.0, 64.0));
        let img = shot(&g, 64, 64, [0.0; 3], &f, |pass| p.draw(pass));
        assert!(lit(&img) > 0, "some motes in view");
    }
}
