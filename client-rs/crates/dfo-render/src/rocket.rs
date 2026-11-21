//! The Rocket, drawn (src/render/rocketPass.js): the mounds rising out of the earth, the poop they shoot into the
//! sky, the horses farting across it and their clouds, and the frenzy's brown sky, its falling poop and its wash over
//! the picture. One pass after the world's, as the Starfall's:
//!
//! - the frenzy's sky: one triangle at the far plane (LESS_EQUAL passes only the cleared depth, so the land stands
//!   over it), blended over whatever sky was drawn by the frenzy's weight;
//! - the mounds: instanced half-ellipsoids on the ground, lit by the frame's light, fogged, depth written;
//! - the poop: instanced billboards cut out of a drawn swirl, depth written (a mound's fountain and the frenzy's fall);
//! - the horses: instanced billboards cut out of a drawn galloping horse, facing the way they go on the screen;
//! - the farts' clouds: instanced soft billboards, blended, no depth written;
//! - the frenzy's wash: a breath of its brown over the whole picture.
//!
//! The shaders carry no colour of their own: [`RocketLook`] writes the event's tables in (dfo-hosts fills it from
//! dfo-scene `events::rocket`), so the tables and the shaders cannot drift. The pass decides nothing.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// The event's colours and the horses' build (src/world/rocketEvent.js), written into the shaders.
#[derive(Clone, Debug, PartialEq)]
pub struct RocketLook {
    pub poop: [f64; 3],
    pub poop_dark: [f64; 3],
    pub poop_shine: [f64; 3],
    pub mound: [f64; 3],
    pub mound_top: [f64; 3],
    pub gas: [f64; 3],
    pub gas_edge: [f64; 3],
    pub frenzy_zenith: [f64; 3],
    pub frenzy_horizon: [f64; 3],
    pub frenzy_swirl: [f64; 3],
    pub wash: f64,
    pub coats: Vec<[f64; 3]>,
    pub manes: Vec<[f64; 3]>,
    pub rain_span_m: f64,
    pub rain_top_m: f64,
    pub horse_girth: f64,
    pub horse_legs: f64,
}

/// A mound as the host places it: scene x, ground y, z, its radius and height, its jet's height, a chunk's flight
/// (seconds), its surges' rate and its seed.
#[derive(Clone, Debug, PartialEq)]
pub struct RocketMound {
    pub at: [f32; 3],
    pub r: f32,
    pub h: f32,
    pub jet_h: f32,
    pub flight: f32,
    pub pulse: f32,
    pub seed: u32,
}

/// A horse in flight: its place, the way it goes, its length, its coat and its gallop's phase.
#[derive(Clone, Debug, PartialEq)]
pub struct RocketHorse {
    pub at: [f32; 3],
    pub forward: [f32; 3],
    pub len: f32,
    pub coat: u32,
    pub gallop: f32,
}

/// A fart's cloud: its place, size and fade.
#[derive(Clone, Debug, PartialEq)]
pub struct RocketPuff {
    pub at: [f32; 3],
    pub size: f32,
    pub fade: f32,
}

/// The frame's show (src/scenes/rocketHost.js `shown` plus src/world/rocketEvent.js rocketSky): the rise, the jets' strength (already
/// rocketJetScale's), the frenzy, the horses and the clouds, `seconds` on its own clock, `light` the flats' level
/// ([`rocket_light`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RocketShow {
    pub rise: f32,
    pub jet: f32,
    pub frenzy: f32,
    pub horses: Vec<RocketHorse>,
    pub puffs: Vec<RocketPuff>,
    pub seconds: f64,
    pub light: f32,
}

/// The sprites' and horses' light from the frame's ambient and sun scale: the ambient's mean plus 0.6 of the sun,
/// never under 0.35 (src/render/rocketPass.js `lum`).
pub fn rocket_light(ambient: [f32; 3], sun: f32) -> f32 {
    ((ambient[0] + ambient[1] + ambient[2]) / 3.0 + 0.6 * sun).max(0.35)
}

/// The mound's half-ellipsoid: `rings` rings from the skirt (y -0.6, a touch wider) up over the crown, `segs` round;
/// triangles, xyz a vertex.
pub fn mound_mesh(rings: usize, segs: usize) -> Vec<f32> {
    use std::f64::consts::PI;
    let ring = |i: usize| {
        if i == 0 {
            (1.04, -0.6)
        } else {
            let a = (i - 1) as f64 / (rings - 1) as f64 * PI / 2.0;
            (a.cos(), a.sin())
        }
    };
    let mut out = Vec::with_capacity(rings * segs * 18);
    for i in 0..rings {
        let (a, b) = (ring(i), ring(i + 1));
        for s in 0..segs {
            let t0 = s as f64 / segs as f64 * 2.0 * PI;
            let t1 = (s + 1) as f64 / segs as f64 * 2.0 * PI;
            let p = |q: (f64, f64), t: f64| [(q.0 * t.cos()) as f32, q.1 as f32, (q.0 * t.sin()) as f32];
            for v in [p(a, t0), p(b, t0), p(b, t1), p(a, t0), p(b, t1), p(a, t1)] {
                out.extend_from_slice(&v);
            }
        }
    }
    out
}

/// The mounds' instances (x, ground, z, r | h, seed, pulse, 0) and their jets' chunks (x, ground, z, jet height |
/// chunk + seed, flight, pulse, height), `chunks` a mound (src/render/rocketPass.js setMounds).
pub fn mound_instances(mounds: &[RocketMound], chunks: u32) -> (Vec<f32>, Vec<f32>) {
    let mut m = Vec::with_capacity(mounds.len() * 8);
    let mut j = Vec::with_capacity(mounds.len() * chunks as usize * 8);
    for d in mounds {
        let s0 = (d.seed % 9973) as f32 / 9973.0;
        m.extend_from_slice(&[d.at[0], d.at[1], d.at[2], d.r, d.h, s0, d.pulse, 0.0]);
        for c in 0..chunks {
            j.extend_from_slice(&[d.at[0], d.at[1], d.at[2], d.jet_h, c as f32 + s0, d.flight, d.pulse, d.h]);
        }
    }
    (m, j)
}

const QUAD: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
const FULL: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];

fn v3(c: [f64; 3]) -> String {
    format!("vec3<f32>({:.4}, {:.4}, {:.4})", c[0], c[1], c[2])
}

/// The shaders with the look written in, as src/render/rocketPass.js writes src/world/rocketEvent.js's tables into its GLSL.
fn written(src: &str, look: &RocketLook) -> String {
    let mut s = src.to_string();
    // Longest names first: ROCKET_POOP is a prefix of ROCKET_POOP_DARK.
    for (name, val) in [
        ("ROCKET_FRENZY_HORIZON", v3(look.frenzy_horizon)),
        ("ROCKET_FRENZY_ZENITH", v3(look.frenzy_zenith)),
        ("ROCKET_FRENZY_SWIRL", v3(look.frenzy_swirl)),
        ("ROCKET_POOP_SHINE", v3(look.poop_shine)),
        ("ROCKET_POOP_DARK", v3(look.poop_dark)),
        ("ROCKET_MOUND_TOP", v3(look.mound_top)),
        ("ROCKET_GAS_EDGE", v3(look.gas_edge)),
        ("ROCKET_RAIN_SPAN_M", format!("{:.4}", look.rain_span_m)),
        ("ROCKET_RAIN_TOP_M", format!("{:.4}", look.rain_top_m)),
        ("ROCKET_HORSE_GIRTH", format!("{:.4}", look.horse_girth)),
        ("ROCKET_HORSE_LEGS", format!("{:.4}", look.horse_legs)),
        ("ROCKET_COAT_N", format!("{}", look.coats.len().max(1))),
        ("ROCKET_WASH", format!("{:.4}", look.wash)),
        ("ROCKET_POOP", v3(look.poop)),
        ("ROCKET_MOUND", v3(look.mound)),
        ("ROCKET_GAS", v3(look.gas)),
    ] {
        s = s.replace(name, &val);
    }
    s
}

struct Inst {
    buf: Option<wgpu::Buffer>,
    n: u32,
}

impl Inst {
    fn new() -> Self {
        Inst { buf: None, n: 0 }
    }
    fn set(&mut self, device: &wgpu::Device, data: &[f32], n: u32) {
        self.n = n;
        self.buf = (n > 0).then(|| buffer(device, bytemuck::cast_slice(data), wgpu::BufferUsages::VERTEX));
    }
}

/// The Rocket's pass: build with the renderer's frame layout (group 0) and the event's look; hand it the mounds when
/// they change ([`set_mounds`]), the frenzy's rain once ([`set_rain`]), each frame's show ([`set`]), and [`draw`] it
/// inside the world's render pass after the world, the frame's group 0 bound.
///
/// [`set_mounds`]: RocketPass::set_mounds
/// [`set_rain`]: RocketPass::set_rain
/// [`set`]: RocketPass::set
/// [`draw`]: RocketPass::draw
pub struct RocketPass {
    sky: wgpu::RenderPipeline,
    wash: wgpu::RenderPipeline,
    mound: wgpu::RenderPipeline,
    sprite: wgpu::RenderPipeline,
    puff: wgpu::RenderPipeline,
    horse: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    coats: Vec<f32>,
    full: wgpu::Buffer,
    quad: wgpu::Buffer,
    mesh: (wgpu::Buffer, u32),
    mounds: Inst,
    jets: Inst,
    rain: Inst,
    horses: Inst,
    puffs: Inst,
    /// This frame's uniforms: the sky, the wash, the mounds, the jets, the rain, the clouds, the horses.
    groups: Vec<(Step, wgpu::BindGroup)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Sky,
    Mounds,
    Jets,
    Rain,
    Horses,
    Puffs,
    Wash,
}

impl RocketPass {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        frame_layout: &wgpu::BindGroupLayout,
        look: &RocketLook,
    ) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        // The colour blended over by its alpha; the frame's own alpha kept (blendFuncSeparate(..., ZERO, ONE)).
        let over = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let attrs2 = wgpu::vertex_attr_array![0 => Float32x2];
        let attrs3 = wgpu::vertex_attr_array![0 => Float32x3];
        let inst8 = wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4];
        let inst9 = wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32];
        let vert = |stride, attributes| wgpu::VertexBufferLayout {
            array_stride: stride,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes,
        };
        let inst = |stride, attributes| wgpu::VertexBufferLayout {
            array_stride: stride,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes,
        };
        let module = |label: &str, src: &str| shader(device, label, &written(src, look));
        let sky_mod = module("rocket sky", include_str!("shaders/rocket_sky.wgsl"));
        let mound_mod = module("rocket mounds", include_str!("shaders/rocket_mound.wgsl"));
        let sprite_mod = module("rocket poop", include_str!("shaders/rocket_sprite.wgsl"));
        let horse_mod = module("rocket horses", include_str!("shaders/rocket_horse.wgsl"));
        let layouts = [frame_layout, &layout];
        let make = |label, module, buffers: &[Option<wgpu::VertexBufferLayout>], depth_write, depth_compare, blend| {
            pipeline(
                device,
                format,
                PipeDesc { label, module, layouts: &layouts, buffers, cull: None, depth_write, depth_compare, blend },
            )
        };
        use wgpu::CompareFunction::{Always, Less, LessEqual};
        let quad_inst = [Some(vert(8, &attrs2)), Some(inst(32, &inst8))];
        let mesh = mound_mesh(7, 16);
        let coats: Vec<f32> =
            look.coats.iter().chain(&look.manes).flat_map(|c| [c[0] as f32, c[1] as f32, c[2] as f32, 0.0]).collect();
        RocketPass {
            sky: make("rocket sky", &sky_mod, &[Some(vert(8, &attrs2))], false, LessEqual, Some(over)),
            wash: make("rocket wash", &sky_mod, &[Some(vert(8, &attrs2))], false, Always, Some(over)),
            mound: make(
                "rocket mounds",
                &mound_mod,
                &[Some(vert(12, &attrs3)), Some(inst(32, &inst8))],
                true,
                Less,
                None,
            ),
            sprite: make("rocket poop", &sprite_mod, &quad_inst, true, Less, None),
            puff: make("rocket clouds", &sprite_mod, &quad_inst, false, Less, Some(over)),
            horse: make(
                "rocket horses",
                &horse_mod,
                &[Some(vert(8, &attrs2)), Some(inst(36, &inst9))],
                true,
                Less,
                None,
            ),
            layout,
            coats,
            full: buffer(device, bytemuck::cast_slice(&FULL), wgpu::BufferUsages::VERTEX),
            quad: buffer(device, bytemuck::cast_slice(&QUAD), wgpu::BufferUsages::VERTEX),
            mesh: (buffer(device, bytemuck::cast_slice(&mesh), wgpu::BufferUsages::VERTEX), mesh.len() as u32 / 3),
            mounds: Inst::new(),
            jets: Inst::new(),
            rain: Inst::new(),
            horses: Inst::new(),
            puffs: Inst::new(),
            groups: Vec::new(),
        }
    }

    /// The mounds and their jets' chunks, `chunks` a mound: asked again only when the host's list changes.
    pub fn set_mounds(&mut self, device: &wgpu::Device, mounds: &[RocketMound], chunks: u32) {
        let (m, j) = mound_instances(mounds, chunks);
        self.mounds.set(device, &m, mounds.len() as u32);
        self.jets.set(device, &j, mounds.len() as u32 * chunks);
    }

    /// The frenzy's falling chunks: `n` of them, each its place in the square, its seed and its speed (built once;
    /// `rng` the JS's Math.random).
    pub fn set_rain(&mut self, device: &wgpu::Device, n: u32, speed: [f64; 2], rng: &mut dyn FnMut() -> f64) {
        let mut a = Vec::with_capacity(n as usize * 8);
        for i in 0..n {
            let (x, z) = (rng(), rng());
            let s = speed[0] + (speed[1] - speed[0]) * rng();
            a.extend_from_slice(&[x as f32, z as f32, (i as f32 + 0.5) / n as f32, s as f32, 0.0, 0.0, 0.0, 0.0]);
        }
        self.rain.set(device, &a, n);
    }

    /// The frame's show. Answers how many draws it will make; nothing to draw, none.
    pub fn set(&mut self, device: &wgpu::Device, s: &RocketShow) -> usize {
        self.groups.clear();
        let rise = if s.rise.is_finite() { s.rise.clamp(0.0, 1.0) } else { 0.0 };
        let jet = if s.jet.is_finite() { s.jet.max(0.0) } else { 0.0 };
        let frenzy = if s.frenzy.is_finite() { s.frenzy.clamp(0.0, 1.0) } else { 0.0 };
        let fin = |v: &[f32; 3]| v.iter().all(|x| x.is_finite());
        let horses: Vec<&RocketHorse> = s.horses.iter().filter(|h| fin(&h.at) && h.len > 0.0).collect();
        let puffs: Vec<&RocketPuff> = s.puffs.iter().filter(|p| fin(&p.at) && p.size > 0.0 && p.fade > 0.001).collect();
        let mounds = rise > 0.001 && self.mounds.n > 0;
        let jets = mounds && jet > 0.001 && self.jets.n > 0;
        let rain = frenzy > 0.001 && self.rain.n > 0;
        let sky = frenzy > 0.001;
        if !mounds && !sky && horses.is_empty() && puffs.is_empty() {
            return 0;
        }
        let time = s.seconds.rem_euclid(600.0) as f32;
        let light = s.light;
        let mut group = |step: Step, block: &[f32]| {
            self.groups.push((step, uniform_group(device, &self.layout, bytemuck::cast_slice(block)).1));
        };
        if sky {
            group(Step::Sky, &[frenzy, time, 0.0, 0.0]);
        }
        if mounds {
            group(Step::Mounds, &[rise, jet.min(1.0), time, 0.0]);
        }
        let sprite = |mode: f32| [time, jet, rise, frenzy, light, mode, 0.0, 0.0];
        if jets {
            group(Step::Jets, &sprite(0.0));
        }
        if rain {
            group(Step::Rain, &sprite(1.0));
        }
        if !horses.is_empty() {
            let mut block = vec![light, 0.0, 0.0, 0.0];
            block.extend_from_slice(&self.coats);
            group(Step::Horses, &block);
            let a: Vec<f32> = horses
                .iter()
                .flat_map(|h| {
                    [
                        h.at[0],
                        h.at[1],
                        h.at[2],
                        h.len,
                        h.forward[0],
                        h.forward[1],
                        h.forward[2],
                        h.gallop,
                        h.coat as f32,
                    ]
                })
                .collect();
            self.horses.set(device, &a, horses.len() as u32);
        }
        if !puffs.is_empty() {
            group(Step::Puffs, &sprite(2.0));
            let a: Vec<f32> = puffs
                .iter()
                .enumerate()
                .flat_map(|(i, p)| [p.at[0], p.at[1], p.at[2], p.size, p.fade, (i as f32 * 0.618034) % 1.0, 0.0, 0.0])
                .collect();
            self.puffs.set(device, &a, puffs.len() as u32);
        }
        if sky {
            group(Step::Wash, &[frenzy, time, 1.0, 0.0]);
        }
        self.groups.len()
    }

    /// Draw what [`RocketPass::set`] was last handed. The frame's bind group 0 must be bound.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        for (step, group) in &self.groups {
            let (pipe, verts, count, inst) = match step {
                Step::Sky => (&self.sky, &self.full, 3, None),
                Step::Wash => (&self.wash, &self.full, 3, None),
                Step::Mounds => (&self.mound, &self.mesh.0, self.mesh.1, Some(&self.mounds)),
                Step::Jets => (&self.sprite, &self.quad, 6, Some(&self.jets)),
                Step::Rain => (&self.sprite, &self.quad, 6, Some(&self.rain)),
                Step::Horses => (&self.horse, &self.quad, 6, Some(&self.horses)),
                Step::Puffs => (&self.puff, &self.quad, 6, Some(&self.puffs)),
            };
            pass.set_pipeline(pipe);
            pass.set_bind_group(1, group, &[]);
            pass.set_vertex_buffer(0, verts.slice(..));
            match inst {
                None => pass.draw(0..count, 0..1),
                Some(Inst { buf: Some(b), n }) => {
                    pass.set_vertex_buffer(1, b.slice(..));
                    pass.draw(0..count, 0..*n);
                }
                Some(_) => {}
            }
        }
    }

    pub fn clear(&mut self) {
        self.groups.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky_pass_test::{gpu, lit, offscreen, px};

    fn look() -> RocketLook {
        RocketLook {
            poop: [0.36, 0.22, 0.1],
            poop_dark: [0.19, 0.11, 0.05],
            poop_shine: [0.66, 0.48, 0.3],
            mound: [0.4, 0.28, 0.16],
            mound_top: [0.29, 0.17, 0.07],
            gas: [0.66, 0.7, 0.32],
            gas_edge: [0.52, 0.46, 0.24],
            frenzy_zenith: [0.23, 0.13, 0.05],
            frenzy_horizon: [0.56, 0.38, 0.18],
            frenzy_swirl: [0.42, 0.26, 0.1],
            wash: 0.12,
            coats: vec![[0.5, 0.3, 0.2]; 6],
            manes: vec![[0.1, 0.1, 0.1]; 6],
            rain_span_m: 140.0,
            rain_top_m: 60.0,
            horse_girth: 1.7,
            horse_legs: 0.6,
        }
    }

    // Pins from a Node run of src/render/rocketPass.js moundMesh (scratchpad starfall_pins.mjs).
    #[test]
    fn the_mound_and_its_instances_match_the_js() {
        let m = mound_mesh(7, 16);
        assert_eq!(m.len(), 2016);
        let head: [f32; 9] = [1.04, -0.6, 0.0, 1.0, 0.0, 0.0, 0.9238795, 0.0, 0.38268343];
        let tail: [f32; 9] = [
            0.23911762,
            0.9659258,
            -0.09904576,
            6.123234e-17,
            1.0,
            -1.4997598e-32,
            0.25881904,
            0.9659258,
            -6.339238e-17,
        ];
        for (a, b) in m[..9].iter().chain(&m[m.len() - 9..]).zip(head.iter().chain(&tail)) {
            assert!((a - b).abs() <= 1e-6, "{a} {b}");
        }
        let d = RocketMound { at: [1.0, 2.0, 3.0], r: 2.0, h: 1.5, jet_h: 12.0, flight: 3.0, pulse: 0.4, seed: 19946 };
        let (m, j) = mound_instances(&[d], 2);
        assert_eq!(m, vec![1.0, 2.0, 3.0, 2.0, 1.5, 0.0, 0.4, 0.0]);
        assert_eq!(&j[8..], &[1.0, 2.0, 3.0, 12.0, 1.0, 3.0, 0.4, 1.5]);
        assert_eq!(rocket_light([0.0; 3], 0.0), 0.35);
        assert!((rocket_light([0.6; 3], 0.5) - 0.9).abs() < 1e-6);
        assert!(written(include_str!("shaders/rocket_sky.wgsl"), &look()).contains("vec3<f32>(0.5600, 0.3800, 0.1800)"));
    }

    #[test]
    fn mounds_horses_clouds_and_the_frenzy_draw_and_an_empty_show_draws_nothing() {
        let Some(g) = gpu() else { return };
        let shot = |show: &RocketShow, mounds: &[RocketMound], n: usize| {
            offscreen(
                &g,
                |dev, fmt, frame| {
                    let mut p = RocketPass::new(dev, fmt, frame, &look());
                    p.set_mounds(dev, mounds, 4);
                    let mut k = 0.0;
                    p.set_rain(dev, 64, [14.0, 22.0], &mut || {
                        k = (k + 0.37) % 1.0;
                        k
                    });
                    assert_eq!(p.set(dev, show), n);
                    p
                },
                |p, pass| p.draw(pass),
            )
        };
        assert_eq!(lit(&shot(&RocketShow::default(), &[], 0)), 0, "no show, nothing drawn");
        // The camera at the origin looks down +z: a mound under the view's centre, a horse to the left, a cloud right.
        let mound =
            RocketMound { at: [0.0, -3.0, 12.0], r: 3.0, h: 2.4, jet_h: 12.0, flight: 3.0, pulse: 0.5, seed: 7 };
        let show = RocketShow {
            rise: 1.0,
            jet: 1.0,
            horses: vec![RocketHorse {
                at: [4.0, 1.0, 14.0],
                forward: [1.0, 0.0, 0.0],
                len: 4.0,
                coat: 2,
                gallop: 0.3,
            }],
            puffs: vec![RocketPuff { at: [-4.0, 1.0, 14.0], size: 2.0, fade: 1.0 }],
            seconds: 1.5,
            light: 1.0,
            ..Default::default()
        };
        let img = shot(&show, std::slice::from_ref(&mound), 4);
        assert!(lit(&img) > 300, "mounds, poop, a horse and a cloud: {} pixels", lit(&img));
        let c = px(&img, 32, 50);
        assert!(c[0] > c[2] && c[0] > 20, "the mound's brown under the centre: {c:?}");
        // The frenzy browns the whole sky, and its wash lies over everything.
        let frenzy = RocketShow { frenzy: 1.0, seconds: 1.5, light: 1.0, ..Default::default() };
        let img = shot(&frenzy, &[], 3);
        assert_eq!(lit(&img), (64 * 64) as usize, "every pixel browned");
    }
}
