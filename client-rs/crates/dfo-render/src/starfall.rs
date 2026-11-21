//! The Starfall in the sky (src/render/starfall/starfallPass.js): the omen's new star, the fall's streak, the landing's
//! flash and its ring of shock over the ground, and the star's beacon while it stands. One pass after the world's,
//! added onto the frame (ONE, ONE), depth tested, no depth written. The beacon's column is the gate's own
//! (src/render/gate/gatePass.js BEACON_DRAW_VS/FS, `beacon_vertices`, `gate_clock`), in the star's violet, gold once held.
//!
//! The sky is far, the frame is not: a star burns kilometres over its site, past the far plane, so every sky thing is
//! drawn scaled about the eye to [`STAR_SKY_R`] ([`sky_clamp`]): the same direction and the same size on the screen.
//! The host (dfo-hosts `events::starfall::sky_of`) builds the lists; this pass draws what it is handed.

use crate::renderer::{buffer, pipeline, shader, uniform_group, uniform_layout, PipeDesc};

/// The beacon's light, display-encoded as the gate's: the star's pale violet, and gold once it is held.
pub const STAR_BEACON_COLOR: [f32; 3] = [0.62, 0.48, 1.0];
pub const STAR_HELD_COLOR: [f32; 3] = [1.0, 0.78, 0.32];
/// The beacon: how far under the ground its column's foot is, how high it rises, and where along it the light starts.
pub const STAR_BEACON_BELOW_M: f64 = 300.0;
pub const STAR_BEACON_HEIGHT_M: f64 = 1000.0;
pub const STAR_BEACON_START_M: f64 = 3.0;
/// Sky things farther than this are drawn scaled about the eye to it (inside the far plane, 6000 m).
pub const STAR_SKY_R: f64 = 4200.0;
/// The omen's star: how high over its site it burns, and its glow's size at the omen's first moment and its last.
pub const STAR_OMEN_ALT_M: f64 = 9000.0;
pub const STAR_OMEN_W: [f64; 2] = [18.0, 70.0];
/// The fall: where it starts (this far out along its bearing and this high), the trail's length, the head's glow.
pub const STAR_FALL_FROM_M: f64 = 8000.0;
pub const STAR_FALL_ALT_M: f64 = 6000.0;
pub const STAR_TRAIL_M: f64 = 2400.0;
pub const STAR_HEAD_W: f64 = 60.0;
/// The landing: the flash's glow and how long it burns, the ring's reach and how long it runs, its width.
pub const STAR_FLASH_W: f64 = 140.0;
pub const STAR_FLASH_MS: f64 = 1600.0;
pub const STAR_RING_M: f64 = 90.0;
pub const STAR_RING_MS: f64 = 1800.0;
pub const STAR_RING_WIDTH_M: f64 = 6.0;
/// The ring's bearings (its ground read at each, inner and outer edge) and how far over that ground it runs.
pub const STAR_RING_SEGS: usize = 32;
pub const STAR_RING_LIFT_M: f64 = 0.6;
/// The fall's colour, white at its heart.
pub const STAR_FALL_COLOR: [f32; 3] = [0.66, 0.5, 1.0];

/// src/render/gate/gatePass.js: every rate is whole cycles over this many seconds; the clock is handed wrapped to it.
pub const GATE_CLOCK_PERIOD: f64 = 120.0;
/// src/render/gate/gatePass.js BEACON_RADIUS_M, BEACON_CLIMB_HZ, BEACON_FOG_FLOOR, BEACON_SEGMENTS, BEACON_WIDEN.
pub const BEACON_RADIUS_M: f64 = 1.6;
pub const BEACON_CLIMB_HZ: f64 = 0.25;
pub const BEACON_FOG_FLOOR: f64 = 0.3;
pub const BEACON_SEGMENTS: usize = 24;
pub const BEACON_WIDEN: f64 = 0.006;

/// src/render/gate/gatePass.js gateClock: `seconds` wrapped to the period, both ways.
pub fn gate_clock(seconds: f64) -> f64 {
    seconds.rem_euclid(GATE_CLOCK_PERIOD)
}

fn clamp01(k: f64) -> f64 {
    k.clamp(0.0, 1.0)
}

fn hypot3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

/// Where the star is on its fall, `k` 0..1 through it: from STAR_FALL_FROM_M out along its bearing (radians from
/// north toward east, the way it comes from) and STAR_FALL_ALT_M up, down to `site`, gathering speed as it falls.
/// Answers the head and `dir`, the unit way back up its path (the trail's).
pub fn streak_at(site: [f64; 3], bearing: f64, k: f64) -> ([f64; 3], [f64; 3]) {
    let out = [bearing.sin() * STAR_FALL_FROM_M, STAR_FALL_ALT_M, bearing.cos() * STAR_FALL_FROM_M];
    let len = hypot3(out[0], out[1], out[2]);
    let d = 1.0 - clamp01(k).powi(2);
    ([0, 1, 2].map(|i| site[i] + out[i] * d), out.map(|v| v / len))
}

/// The omen's star over `site`: straight up its altitude, and its glow's size `k` 0..1 through the omen.
pub fn omen_at(site: [f64; 3], k: f64) -> ([f64; 3], f64) {
    let w = STAR_OMEN_W[0] + (STAR_OMEN_W[1] - STAR_OMEN_W[0]) * clamp01(k).powi(2);
    ([site[0], site[1] + STAR_OMEN_ALT_M, site[2]], w)
}

/// A sky thing at `p` as the frame can hold it: scaled about `eye` to STAR_SKY_R when it is farther. Answers the
/// place and the scale every length of it takes.
pub fn sky_clamp(eye: [f64; 3], p: [f64; 3]) -> ([f64; 3], f64) {
    let d = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
    let len = hypot3(d[0], d[1], d[2]);
    let s = if len > STAR_SKY_R { STAR_SKY_R / len } else { 1.0 };
    ([0, 1, 2].map(|i| eye[i] + d[i] * s), s)
}

/// The ring of shock `ms` after the landing: its radius and its strength (0 once it has run, or before it starts).
pub fn shock_ring_at(ms: f64) -> (f64, f64) {
    if !(0.0..STAR_RING_MS).contains(&ms) {
        return (0.0, 0.0);
    }
    let k = ms / STAR_RING_MS;
    (STAR_RING_M * (1.0 - (1.0 - k).powi(2)), (1.0 - k).powf(1.5))
}

/// The ring's strip: each bearing's quad, inner edge to outer, to the next bearing; (bearing, edge) pairs.
pub fn ring_strip(segs: usize) -> Vec<f32> {
    (0..segs)
        .flat_map(|i| {
            let (a, b) = (i as f32, (i + 1) as f32);
            [a, 0.0, b, 0.0, b, 1.0, a, 0.0, b, 1.0, a, 1.0]
        })
        .collect()
}

/// src/render/gate/gatePass.js beaconVertices: the column, (around, up) pairs, two triangles a segment.
pub fn beacon_vertices(segments: usize) -> Vec<f32> {
    (0..segments)
        .flat_map(|i| {
            let (a, b) = (i as f32 / segments as f32, (i + 1) as f32 / segments as f32);
            [a, 0.0, b, 0.0, b, 1.0, a, 0.0, b, 1.0, a, 1.0]
        })
        .collect()
}

/// A star's beacon: its origin (already clamped), the clamp's scale, its fade, and whether it is held.
#[derive(Clone, Debug, PartialEq)]
pub struct StarBeacon {
    pub origin: [f32; 3],
    pub scale: f32,
    pub fade: f32,
    pub held: bool,
}

/// A glow: its place (clamped), its size, colour and light.
#[derive(Clone, Debug, PartialEq)]
pub struct StarGlow {
    pub at: [f32; 3],
    pub w: f32,
    pub color: [f32; 3],
    pub light: f32,
}

/// A fall's trail: its head (clamped), the way back up its path, its length and width, colour and light.
#[derive(Clone, Debug, PartialEq)]
pub struct StarTrail {
    pub head: [f32; 3],
    pub dir: [f32; 3],
    pub len: f32,
    pub w: f32,
    pub color: [f32; 3],
    pub light: f32,
}

/// The ring of shock: its heart, radius, fade, colour, and its edges' ground over the heart's
/// (`[bearing * 2 + edge]`; flat where none is given).
#[derive(Clone, Debug, PartialEq)]
pub struct StarRing {
    pub at: [f32; 3],
    pub r: f32,
    pub fade: f32,
    pub color: [f32; 3],
    pub ground: Option<[f32; STAR_RING_SEGS * 2]>,
}

/// What the pass is handed for a frame (src/scenes/starfall/starfallHost.js skyLists).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StarSky {
    pub beacons: Vec<StarBeacon>,
    pub glows: Vec<StarGlow>,
    pub trails: Vec<StarTrail>,
    pub rings: Vec<StarRing>,
}

impl StarSky {
    pub fn clear(&mut self) {
        self.beacons.clear();
        self.glows.clear();
        self.trails.clear();
        self.rings.clear();
    }
}

fn finite(v: &[f32]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// One draw: its pipeline (0 beacon, 1 sky, 2 ring) and its uniforms.
struct Draw {
    kind: usize,
    group: wgpu::BindGroup,
}

/// The Starfall's pass: build with the renderer's frame layout (group 0), hand it each frame's lists with [`set`],
/// and [`draw`] it inside the world's render pass after the world, the frame's group 0 already bound.
///
/// [`set`]: StarfallPass::set
/// [`draw`]: StarfallPass::draw
pub struct StarfallPass {
    pipelines: [wgpu::RenderPipeline; 3],
    layout: wgpu::BindGroupLayout,
    column: (wgpu::Buffer, u32),
    quad: wgpu::Buffer,
    strip: (wgpu::Buffer, u32),
    draws: Vec<Draw>,
}

const QUAD: [f32; 12] = [-1.0, 0.0, 1.0, 0.0, 1.0, 1.0, -1.0, 0.0, 1.0, 1.0, -1.0, 1.0];

impl StarfallPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let added = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let make = |label: &str, body: String| {
            let module = shader(device, label, &body);
            pipeline(
                device,
                format,
                PipeDesc {
                    label,
                    module: &module,
                    layouts: &[frame_layout, &layout],
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2],
                    })],
                    cull: None,
                    depth_write: false,
                    depth_compare: wgpu::CompareFunction::Less,
                    blend: Some(added),
                },
            )
        };
        let beacon = include_str!("shaders/starfall_beacon.wgsl")
            .replace("BEACON_WIDEN", &format!("{BEACON_WIDEN:.4}"))
            .replace("BEACON_CLIMB_HZ", &format!("{BEACON_CLIMB_HZ:.2}"))
            .replace("BEACON_FOG_FLOOR", &format!("{BEACON_FOG_FLOOR:.2}"));
        let ring = include_str!("shaders/starfall_ring.wgsl")
            .replace("STAR_RING_SEGS", &format!("{STAR_RING_SEGS}"))
            .replace("STAR_RING_LIFT_M", &format!("{STAR_RING_LIFT_M:.2}"));
        let pipelines = [
            make("star beacon", beacon),
            make("star sky", include_str!("shaders/starfall_sky.wgsl").to_string()),
            make("star ring", ring),
        ];
        let col = beacon_vertices(BEACON_SEGMENTS);
        let strip = ring_strip(STAR_RING_SEGS);
        let vb = |v: &[f32]| buffer(device, bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX);
        StarfallPass {
            pipelines,
            column: (vb(&col), col.len() as u32 / 2),
            quad: vb(&QUAD),
            strip: (vb(&strip), strip.len() as u32 / 2),
            layout,
            draws: Vec::new(),
        }
    }

    /// The frame's lists, every place the scene's and every sky thing already clamped. `seconds` is any clock (the
    /// beacon's bands wrap it to the gate's period, the trail's flicker to 120 s). Answers how many things it will draw.
    pub fn set(&mut self, device: &wgpu::Device, sky: &StarSky, seconds: f64) -> usize {
        let mut draws = Vec::new();
        let mut push = |kind: usize, block: &[f32]| {
            draws.push(Draw { kind, group: uniform_group(device, &self.layout, bytemuck::cast_slice(block)).1 });
        };
        let foot = ((STAR_BEACON_BELOW_M + STAR_BEACON_START_M) / STAR_BEACON_HEIGHT_M) as f32;
        let gate_t = gate_clock(seconds) as f32;
        for b in sky.beacons.iter().filter(|b| finite(&b.origin) && b.fade > 0.001) {
            // A column clamped about the eye is the same column on the screen: its width, foot and height scaled.
            let s = if b.scale > 0.0 && b.scale <= 1.0 { b.scale } else { 1.0 };
            let c = if b.held { STAR_HELD_COLOR } else { STAR_BEACON_COLOR };
            #[rustfmt::skip]
            push(0, &[
                b.origin[0], b.origin[1], b.origin[2], BEACON_RADIUS_M as f32 * s,
                gate_t, b.fade.min(1.0), STAR_BEACON_BELOW_M as f32 * s, STAR_BEACON_HEIGHT_M as f32 * s,
                c[0], c[1], c[2], foot,
            ]);
        }
        let sky_t = seconds.rem_euclid(120.0) as f32;
        for t in sky.trails.iter().filter(|t| finite(&t.head) && t.len > 0.0 && t.light > 0.0) {
            #[rustfmt::skip]
            push(1, &[
                t.head[0], t.head[1], t.head[2], 0.0,
                t.dir[0], t.dir[1], t.dir[2], t.len,
                t.color[0], t.color[1], t.color[2], t.light,
                t.w, sky_t, 0.0, 0.0,
            ]);
        }
        for g in sky.glows.iter().filter(|g| finite(&g.at) && g.w > 0.0 && g.light > 0.0) {
            #[rustfmt::skip]
            push(1, &[
                g.at[0], g.at[1], g.at[2], 1.0,
                0.0, 0.0, 0.0, 0.0,
                g.color[0], g.color[1], g.color[2], g.light,
                g.w, sky_t, 0.0, 0.0,
            ]);
        }
        for r in sky.rings.iter().filter(|r| finite(&r.at) && r.r > 0.0 && r.fade > 0.001) {
            let mut block = vec![
                r.at[0],
                r.at[1],
                r.at[2],
                r.r,
                r.color[0],
                r.color[1],
                r.color[2],
                r.fade.min(1.0),
                STAR_RING_WIDTH_M as f32,
                0.0,
                0.0,
                0.0,
            ];
            block.extend_from_slice(&r.ground.unwrap_or([0.0; STAR_RING_SEGS * 2]));
            push(2, &block);
        }
        self.draws = draws;
        self.draws.len()
    }

    /// Draw what [`StarfallPass::set`] was last handed. The frame's bind group 0 must be bound.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        let mut bound = usize::MAX;
        for d in &self.draws {
            if d.kind != bound {
                bound = d.kind;
                pass.set_pipeline(&self.pipelines[d.kind]);
                let (buf, _) = match d.kind {
                    0 => (&self.column.0, 0),
                    1 => (&self.quad, 0),
                    _ => (&self.strip.0, 0),
                };
                pass.set_vertex_buffer(0, buf.slice(..));
            }
            pass.set_bind_group(1, &d.group, &[]);
            let n = match d.kind {
                0 => self.column.1,
                1 => 6,
                _ => self.strip.1,
            };
            pass.draw(0..n, 0..1);
        }
    }

    pub fn clear(&mut self) {
        self.draws.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sky_pass_test::{gpu, lit, offscreen, px};

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(1.0)
    }

    // Pins from a Node run of src/render/starfall/starfallPass.js (scratchpad starfall_pins.mjs).
    #[test]
    fn the_paths_match_the_js() {
        let (h, d) = streak_at([10.0, 5.0, -20.0], 1.1, 0.3);
        for (a, b) in h.iter().zip([6497.9895812472505, 5465.0, 3282.179763978203]) {
            assert!(near(*a, b), "{a} {b}");
        }
        for (a, b) in d.iter().zip([0.7129658880491484, 0.6, 0.3628768971404619]) {
            assert!(near(*a, b), "{a} {b}");
        }
        assert_eq!(omen_at([1.0, 2.0, 3.0], 0.5), ([1.0, 9002.0, 3.0], 31.0));
        assert_eq!(omen_at([1.0, 2.0, 3.0], 7.0).1, 70.0);
        let (at, s) = sky_clamp([0.0, 0.0, 0.0], [0.0, 8400.0, 0.0]);
        assert_eq!((at, s), ([0.0, 4200.0, 0.0], 0.5));
        assert_eq!(sky_clamp([1.0, 1.0, 1.0], [2.0, 2.0, 2.0]), ([2.0, 2.0, 2.0], 1.0));
        let (r, f) = shock_ring_at(450.0);
        assert!(near(r, 39.375) && near(f, 0.649519052838329), "{r} {f}");
        assert_eq!(shock_ring_at(1800.0), (0.0, 0.0));
        assert_eq!(shock_ring_at(-1.0), (0.0, 0.0));
        assert_eq!(shock_ring_at(f64::NAN), (0.0, 0.0));
        assert_eq!(gate_clock(-1.0), 119.0);
        let strip = ring_strip(STAR_RING_SEGS);
        assert_eq!(strip.len(), STAR_RING_SEGS * 12);
        assert_eq!(&strip[372..], &[31.0, 0.0, 32.0, 0.0, 32.0, 1.0, 31.0, 0.0, 32.0, 1.0, 31.0, 1.0]);
        assert_eq!(&beacon_vertices(4)[..6], &[0.0, 0.0, 0.25, 0.0, 0.25, 1.0]);
    }

    #[test]
    fn a_glow_a_trail_a_ring_and_a_beacon_add_light_and_nothing_else_does() {
        let Some(g) = gpu() else { return };
        let shot = |sky: &StarSky, n: usize| {
            offscreen(
                &g,
                |dev, fmt, frame| {
                    let mut p = StarfallPass::new(dev, fmt, frame);
                    assert_eq!(p.set(dev, sky, 0.0), n);
                    p
                },
                |p, pass| p.draw(pass),
            )
        };
        assert_eq!(lit(&shot(&StarSky::default(), 0)), 0, "nothing handed, nothing drawn");
        // The camera stands at the origin looking down +z.
        let mut sky = StarSky::default();
        sky.glows.push(StarGlow { at: [0.0, 0.0, 20.0], w: 4.0, color: STAR_FALL_COLOR, light: 1.0 });
        sky.trails.push(StarTrail {
            head: [-6.0, -3.0, 20.0],
            dir: [0.0, 1.0, 0.0],
            len: 6.0,
            w: 1.0,
            color: STAR_FALL_COLOR,
            light: 1.0,
        });
        sky.rings.push(StarRing { at: [0.0, -6.0, 20.0], r: 6.0, fade: 1.0, color: STAR_FALL_COLOR, ground: None });
        sky.beacons.push(StarBeacon { origin: [8.0, -2.0, 20.0], scale: 0.01, fade: 1.0, held: true });
        // Faded, lightless or broken things are dropped.
        sky.glows.push(StarGlow { at: [f32::NAN, 0.0, 20.0], w: 4.0, color: STAR_FALL_COLOR, light: 1.0 });
        sky.beacons.push(StarBeacon { origin: [0.0, 0.0, 20.0], scale: 1.0, fade: 0.0, held: false });
        let img = shot(&sky, 4);
        let n = lit(&img);
        assert!(n > 200, "the four things light the frame ({n} pixels)");
        let c = px(&img, 32, 32);
        assert!(c[0] > 200 && c[1] > 200 && c[2] > 200, "the glow's heart is white: {c:?}");
    }
}
