//! A dungeon foe's telegraph on the ground (src/render/foeTelegraph.js FoeTelegraphPass): one flat quad at the foe's
//! feet in its blow's frame, the shape read in the fragment as ai/foeBlows.js inBlow reads it: a dim outline at once,
//! the fill reaching outward as the wind-up runs, bright at the landing. The look is render/telegraphStyle.js (the
//! line, its dark keyline and the glow past it; an iron blow's second rim and hatch; the player's contrast), with a cut
//! feint fading dashed and a broken wind-up going out in shards. Premultiplied over the frame (ONE,
//! ONE_MINUS_SRC_ALPHA), depth-tested, never depth-written, pulled toward the eye (polygonOffset(-2, -4)), no culling,
//! fogged as the frame's. Dungeon marks only: the gate's court has its own pass (gate_telegraph).
// The player's own technique marks (combat/techniques.js techniqueMarks) draw here too, each at its own size (`own`).

use crate::renderer::{buffer, shader, uniform_group, uniform_layout, DEPTH_FORMAT};

/// ai/blowShapes.js BLOW, the shapes' numbers.
pub mod blow {
    pub const LUNGE_LEN: f32 = 4.5;
    pub const LUNGE_HALF_W: f32 = 0.6;
    pub const SWEEP_R: f32 = 3.2;
    pub const SWEEP_HALF_ARC: f32 = 65.0 * std::f32::consts::PI / 180.0;
    pub const SLAM_R: f32 = 2.0;
    pub const SLAM_AHEAD: f32 = 1.0;
    pub const RING_IN: f32 = 1.6;
    pub const RING_OUT: f32 = 4.0;
    pub const CHARGE_LEN: f32 = 9.0;
    pub const CHARGE_HALF_W: f32 = 0.8;
    pub const LEAP_R: f32 = 1.8;
    pub const LEAP_RANGE: f32 = 9.0;
    pub const AIMED_HALF_W: f32 = 0.25;
    pub const PYRE_R: f32 = 2.2;
    pub const PYRE_RANGE: f32 = 12.0;
}

/// ai/blowShapes.js TELL_NOW: the last stretch before a landing, seconds.
pub const TELL_NOW: f32 = 0.2;
/// ai/blowShapes.js TELL_NEAR_M / TELL_NEAR_FLOOR: a wind-up this near the player draws at no less than the floor
/// through the fog.
pub const TELL_NEAR_M: f32 = 6.0;
pub const TELL_NEAR_FLOOR: f32 = 0.6;
/// foeTelegraph.js BLOW_LIFT: metres over its ground.
pub const BLOW_LIFT: f32 = 0.06;
/// foeTelegraph.js OUTLINE: metres of rim.
const OUTLINE: f32 = 0.12;
/// The JS's default blow colour.
pub const BLOW_COLOR: [f32; 3] = [1.0, 0.42, 0.12];

/// foeTelegraph.js telegraphLift: over its ground, and over the frame's deep snow.
pub fn telegraph_lift(snow_rise: f32) -> f32 {
    BLOW_LIFT + snow_rise.max(0.0)
}

/// The blow's kind (ai/blowShapes.js BLOW's keys).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowKind {
    Lunge,
    Sweep,
    Slam,
    Ring,
    Charge,
    Leap,
    Aimed,
    Pyre,
}

impl BlowKind {
    pub fn of(name: &str) -> Option<BlowKind> {
        Some(match name {
            "lunge" => BlowKind::Lunge,
            "sweep" => BlowKind::Sweep,
            "slam" => BlowKind::Slam,
            "ring" => BlowKind::Ring,
            "charge" => BlowKind::Charge,
            "leap" => BlowKind::Leap,
            "aimed" => BlowKind::Aimed,
            "pyre" => BlowKind::Pyre,
            _ => return None,
        })
    }
    /// BLOW_KIND: the shader's `uKind` (the charge and the aimed line the lunge's branch, the leap and the pyre the
    /// slam's).
    pub fn shader_kind(self) -> u8 {
        match self {
            BlowKind::Lunge | BlowKind::Charge | BlowKind::Aimed => 0,
            BlowKind::Sweep => 1,
            BlowKind::Slam | BlowKind::Leap | BlowKind::Pyre => 2,
            BlowKind::Ring => 3,
        }
    }
    /// REACH: a shape's farthest point from the foe's feet.
    pub fn reach(self) -> f32 {
        use blow::*;
        match self {
            BlowKind::Lunge => LUNGE_LEN,
            BlowKind::Sweep => SWEEP_R,
            BlowKind::Slam => SLAM_AHEAD + SLAM_R,
            BlowKind::Ring => RING_OUT,
            BlowKind::Charge => CHARGE_LEN,
            BlowKind::Leap => LEAP_RANGE + LEAP_R,
            BlowKind::Aimed => 0.0,
            BlowKind::Pyre => PYRE_RANGE + PYRE_R,
        }
    }
    /// quadHalf: the quad's half-extent, a leap's, an aimed line's or a pyre's by its own point.
    pub fn quad_half(self, ahead: Option<f32>) -> f32 {
        let own = match (self, ahead.filter(|a| a.is_finite())) {
            (BlowKind::Leap, Some(a)) => a + blow::LEAP_R,
            (BlowKind::Pyre, Some(a)) => a + blow::PYRE_R,
            (BlowKind::Aimed, Some(a)) => a,
            _ => self.reach(),
        };
        own + 0.6
    }
    /// The shader's `uP` (FoeTelegraphPass.draw).
    fn params(self, ahead: f32) -> [f32; 4] {
        use blow::*;
        match self {
            BlowKind::Lunge => [LUNGE_LEN, LUNGE_HALF_W, 0.0, 0.0],
            BlowKind::Charge => [CHARGE_LEN, CHARGE_HALF_W, 0.0, 0.0],
            BlowKind::Sweep => [SWEEP_R, SWEEP_HALF_ARC, 0.0, 0.0],
            BlowKind::Ring => [RING_IN, RING_OUT, 0.0, 0.0],
            BlowKind::Leap => [LEAP_R, ahead, 0.0, 0.0],
            BlowKind::Pyre => [PYRE_R, ahead, 0.0, 0.0],
            BlowKind::Aimed => [ahead, AIMED_HALF_W, 0.0, 0.0],
            BlowKind::Slam => [SLAM_R, SLAM_AHEAD, 0.0, 0.0],
        }
    }
}

/// blowField's answer: the point is in the shape, how far toward its far edge (the fill's reach), and on its rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Field {
    pub inside: bool,
    pub edge: f32,
    pub rim: bool,
}

/// foeTelegraph.js blowField: the shader's reading at (across, along) in the blow's frame.
pub fn blow_field(kind: BlowKind, across: f32, along: f32, ahead: f32) -> Field {
    use blow::*;
    let lane = |len: f32, w: f32| {
        let inside = (-0.3..=len).contains(&along) && across.abs() <= w;
        let edge = ((along + 0.3) / (len + 0.3)).max(0.0);
        let rim = inside && (len - along < OUTLINE || along + 0.3 < OUTLINE || w - across.abs() < OUTLINE);
        Field { inside, edge, rim }
    };
    let disc = |r: f32, at: f32| {
        let d = across.hypot(along - at);
        Field { inside: d <= r, edge: d / r, rim: d <= r && r - d < OUTLINE }
    };
    match kind {
        BlowKind::Lunge => lane(LUNGE_LEN, LUNGE_HALF_W),
        BlowKind::Charge => lane(CHARGE_LEN, CHARGE_HALF_W),
        BlowKind::Aimed => {
            let f = lane(ahead, AIMED_HALF_W);
            // the aimed line's rim has no root edge
            let rim = f.inside && (ahead - along < OUTLINE || AIMED_HALF_W - across.abs() < OUTLINE);
            Field { rim, ..f }
        }
        BlowKind::Sweep => {
            let d = across.hypot(along);
            let ang = if d < 1e-9 { 0.0 } else { (along / d).clamp(-1.0, 1.0).acos() };
            let inside = d <= SWEEP_R && (d < 0.5 || ang <= SWEEP_HALF_ARC);
            let rim = inside && (SWEEP_R - d < OUTLINE || (d >= 0.5 && (SWEEP_HALF_ARC - ang) * d < OUTLINE));
            Field { inside, edge: d / SWEEP_R, rim }
        }
        BlowKind::Ring => {
            let d = across.hypot(along);
            let inside = (RING_IN..=RING_OUT).contains(&d);
            let edge = ((d - RING_IN) / (RING_OUT - RING_IN)).max(0.0);
            Field { inside, edge, rim: inside && (d - RING_IN < OUTLINE || RING_OUT - d < OUTLINE) }
        }
        BlowKind::Leap => disc(LEAP_R, ahead),
        BlowKind::Pyre => disc(PYRE_R, ahead),
        BlowKind::Slam => disc(SLAM_R, SLAM_AHEAD),
    }
}

/// nowShare: how far through the last TELL_NOW before its landing a blow of `windup` s stands at fill `t`.
pub fn now_share(windup: f32, t: f32) -> f32 {
    (1.0 - windup * (1.0 - t) / TELL_NOW).clamp(0.0, 1.0)
}

/// One mark (ai/foeBlows.js drawableBlows' { blow, phase, nearFloor }): the foe's feet, its facing, its kind and own
/// point (`ahead`), the phase (fill `t`, landing `flash`, a feint's `cut` fade, a broken wind-up's `shatter`, each 1..0
/// and 0 for none), the wind-up's length, the ground's slope (rise per metre across, along), its colour, an iron
/// guard, and the fog's floor near the player.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeMark {
    pub origin: [f32; 3],
    pub yaw: f32,
    pub kind: BlowKind,
    pub ahead: Option<f32>,
    pub t: f32,
    pub flash: f32,
    pub cut: f32,
    pub shatter: f32,
    pub windup: f32,
    pub slope: [f32; 2],
    pub color: [f32; 3],
    pub iron: bool,
    pub near_floor: f32,
    /// A technique mark's own numbers in place of its kind's (techniqueUniform's `uP` x and y, techniqueQuadHalf).
    pub own: Option<OwnSize>,
}

/// A technique mark's own size: the lane's length and half-width (lunge, charge), the aimed line's length and
/// half-width, or a disc's radius and its point along the yaw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnSize {
    pub p: [f32; 2],
    pub half: f32,
}

impl OwnSize {
    /// techniqueUniform and techniqueQuadHalf for `kind`: `len`/`half_w` a lane's, `ahead` an aimed line's length or a
    /// disc's point, `r` a disc's radius.
    pub fn of(kind: BlowKind, len: f32, half_w: f32, ahead: f32, r: f32) -> OwnSize {
        match kind {
            BlowKind::Lunge | BlowKind::Charge => OwnSize { p: [len, half_w], half: len + half_w + 0.6 },
            BlowKind::Aimed => OwnSize { p: [ahead, half_w], half: ahead + half_w + 0.6 },
            _ => OwnSize { p: [r, ahead], half: ahead + r + 0.6 },
        }
    }
}

/// The uniform block's floats (seven vec4s).
const BLOCK: usize = 28;
const QUAD: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];

/// A mark's uniform block, `contrast` the player's telegraph contrast, `lift` telegraph_lift's.
pub fn mark_block(m: &FoeMark, contrast: bool, lift: f32) -> [f32; BLOCK] {
    let now = if m.flash > 0.0 { 0.0 } else { now_share(m.windup, m.t) };
    let mut p = m.kind.params(m.ahead.unwrap_or(0.0));
    let mut half = m.kind.quad_half(m.ahead);
    if let Some(own) = m.own {
        p = [own.p[0], own.p[1], 0.0, 0.0];
        half = own.half;
    }
    let o = m.origin;
    [
        o[0],
        o[1],
        o[2],
        m.yaw,
        half,
        lift,
        m.slope[0],
        m.slope[1],
        p[0],
        p[1],
        p[2],
        p[3],
        m.kind.shader_kind() as f32,
        m.t,
        m.flash,
        now,
        m.near_floor.max(0.0),
        m.iron as u8 as f32,
        m.cut.max(0.0),
        m.shatter.max(0.0),
        contrast as u8 as f32,
        0.0,
        0.0,
        0.0,
        m.color[0],
        m.color[1],
        m.color[2],
        0.0,
    ]
}

/// foeTelegraph.js VS/FS and telegraphStyle.js, in WGSL over the frame's group 0 and fog.
pub const FOE_TELEGRAPH_WGSL: &str = r#"
struct Foe {
  a: vec4<f32>,   // xyz uOrigin, w uYaw
  b: vec4<f32>,   // x uHalf, y uLift, zw uSlope
  p: vec4<f32>,   // uP
  c: vec4<f32>,   // x uKind, y uT, z uFlash, w uNow
  d: vec4<f32>,   // x uNearFloor, y uIron, z uCut, w uShatter
  e: vec4<f32>,   // x uContrast
  col: vec4<f32>, // rgb uColor
};
@group(1) @binding(0) var<uniform> foe: Foe;

struct VOut {
  @builtin(position) pos: vec4<f32>,
  @location(0) local: vec2<f32>,
  @location(1) world: vec3<f32>,
};

@vertex
fn vs_main(@location(0) corner: vec2<f32>) -> VOut {
  let f = vec2<f32>(sin(foe.a.w), cos(foe.a.w));
  let w = vec2<f32>(-f.y, f.x);
  var o: VOut;
  o.local = corner * foe.b.x;
  let xz = foe.a.xz + w * o.local.x + f * o.local.y;
  o.world = vec3<f32>(xz.x, foe.a.y + foe.b.y + dot(foe.b.zw, o.local), xz.y);
  o.pos = frame.proj * frame.view * vec4<f32>(o.world, 1.0);
  return o;
}

fn telegraph_style(edge: f32, fin: f32, s: f32, t: f32, now_k: f32, flash: f32, col: vec3<f32>, fog_k: f32) -> vec4<f32> {
  let aa = min(max(fwidth(edge), 1e-4), 0.1);
  let core = 1.0 - smoothstep(aa, 2.2 * aa, edge);
  let keyl = (1.0 - fin) * (1.0 - core) * (1.0 - smoothstep(2.2 * aa, 5.0 * aa, edge));
  let glow = (1.0 - fin) * smoothstep(4.0 * aa, 6.0 * aa, edge) * exp(-(edge - 5.0 * aa) / (4.0 * aa + 0.08));
  let fs = max(fwidth(s), 1e-4);
  let filled = fin * (1.0 - smoothstep(t - fs, t + fs, s));
  let line_col = mix(col, vec3<f32>(1.0, 0.95, 0.85), 0.45 * now_k);
  var rgb = col * (fin * 0.10 + filled * (0.22 + 0.40 * t * t + 0.25 * now_k)) + line_col * (core * (0.9 + 0.6 * now_k) + glow * 0.2);
  var a = fin * (0.20 + 0.20 * filled) + keyl * 0.55 + core * 0.6;
  if (flash > 0.0) {
    let hot = mix(col, vec3<f32>(1.0, 0.96, 0.88), 0.6);
    rgb = hot * fin * (0.25 + 1.1 * flash) + line_col * core;
    a = fin * (0.35 + 0.35 * flash) + core * 0.6;
  }
  return vec4<f32>(rgb * fog_k, clamp(a, 0.0, 1.0) * fog_k);
}

// telegraphIron: the iron mark's second rim IRON_INSET inside and its hatch every IRON_HATCH metres
fn telegraph_iron(o: vec4<f32>, edge: f32, fin: f32, p: vec2<f32>, col: vec3<f32>, fog_k: f32) -> vec4<f32> {
  let aa = min(max(fwidth(edge), 1e-4), 0.1);
  let inner = fin * (1.0 - smoothstep(aa, 2.2 * aa, abs(edge - 0.25)));
  let u = (p.x + p.y) / 0.35;
  let fu = max(fwidth(u), 1e-4);
  let hatch = fin * (1.0 - smoothstep(0.12, 0.12 + fu, abs(fract(u) - 0.5))) * step(0.25 + 2.2 * aa, edge);
  let rgb = col * (inner * 0.9 + hatch * 0.35);
  return vec4<f32>(o.rgb + rgb * fog_k, clamp(o.a + (inner * 0.55 + hatch * 0.18) * fog_k, 0.0, 1.0));
}

// telegraphContrast: the line twice as thick, a dark band, a white keyline, a poise mark's fill dotted
fn telegraph_contrast(o: vec4<f32>, edge: f32, fin: f32, p: vec2<f32>, iron: f32, col: vec3<f32>, fog_k: f32) -> vec4<f32> {
  let aa = min(max(fwidth(edge), 1e-4), 0.0625);
  let thick = (1.0 - smoothstep(2.2 * aa, 4.4 * aa, edge)) * smoothstep(aa, 2.2 * aa, edge);
  let kd = (1.0 - fin) * smoothstep(4.0 * aa, 4.4 * aa, edge) * (1.0 - smoothstep(5.0 * aa, 5.4 * aa, edge));
  let kw = (1.0 - fin) * smoothstep(5.0 * aa, 5.4 * aa, edge) * (1.0 - smoothstep(7.0 * aa, 7.5 * aa, edge));
  let q = (fract(p / 0.3 + 0.5) - 0.5) * 0.3;
  let fq = max(fwidth(length(q)), 1e-4);
  let dots = (1.0 - iron) * fin * (1.0 - smoothstep(0.06, 0.06 + fq, length(q))) * step(0.1 + 4.4 * aa, edge);
  let rgb = col * (thick * 0.9 + dots * 0.55) + vec3<f32>(1.0) * kw * 0.85;
  return vec4<f32>(o.rgb * (1.0 - kd * 0.7 * fog_k) + rgb * fog_k, clamp(o.a + (thick * 0.6 + kd * 0.6 + kw * 0.6 + dots * 0.3) * fog_k, 0.0, 1.0));
}

@fragment
fn fs_main(v: VOut) -> @location(0) vec4<f32> {
  let across = v.local.x;
  let along = v.local.y;
  let k = i32(foe.c.x);
  let p = foe.p;
  var inside = false;
  var edge = 0.0;
  var dist = 0.0;
  if (k == 0) {
    inside = along >= -0.3 && along <= p.x && abs(across) <= p.y;
    edge = max(0.0, (along + 0.3) / (p.x + 0.3));
    let q = abs(vec2<f32>(across, along - (p.x - 0.3) * 0.5)) - vec2<f32>(p.y, (p.x + 0.3) * 0.5);
    dist = abs(length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0));
  } else if (k == 1) {
    let d = length(vec2<f32>(across, along));
    var ang = 0.0;
    if (d >= 1e-9) { ang = acos(clamp(along / d, -1.0, 1.0)); }
    inside = d <= p.x && (d < 0.5 || ang <= p.y);
    edge = d / p.x;
    if (inside) {
      if (d < 0.5 && ang > p.y) { dist = 0.5 - d; } else {
        var side = 1e3;
        if (d >= 0.5) { side = (p.y - ang) * d; }
        dist = min(p.x - d, side);
      }
    } else {
      dist = min(max(d - p.x, (ang - p.y) * d), d - 0.5);
    }
  } else if (k == 2) {
    let d = length(vec2<f32>(across, along - p.y));
    inside = d <= p.x;
    edge = d / p.x;
    dist = abs(p.x - d);
  } else {
    let d = length(vec2<f32>(across, along));
    inside = d >= p.x && d <= p.y;
    edge = max(0.0, (d - p.x) / (p.y - p.x));
    if (inside) { dist = min(d - p.x, p.y - d); } else if (d < p.x) { dist = p.x - d; } else { dist = d - p.y; }
  }
  let beyond = !inside && dist > 0.5;
  var fin = 0.0;
  if (inside) { fin = 1.0; }
  let fog_k = max(fog_factor_at(v.world), foe.d.x);
  let lp = vec2<f32>(across, along);
  var o = telegraph_style(dist, fin, edge, foe.c.y, foe.c.w, foe.c.z, foe.col.rgb, fog_k);
  let iron_o = telegraph_iron(o, dist, fin, lp, foe.col.rgb, fog_k);
  if (foe.d.y > 0.5) { o = iron_o; }
  let con_o = telegraph_contrast(o, dist, fin, lp, foe.d.y, foe.col.rgb, fog_k);
  if (foe.e.x > 0.5) { o = con_o; }
  // a broken wind-up: white and whole-filled, cracked into shards, going out
  let cr = min(abs(fract(across * 1.9 + along * 0.7) - 0.5), abs(fract(along * 1.3 - across * 0.6) - 0.5));
  var shard = 1.0;
  if (inside) { shard = smoothstep(0.04, 0.09, cr); }
  let shat_o = telegraph_style(dist, fin, edge, 1.0, 0.0, 0.0, vec3<f32>(1.0), fog_k) * (foe.d.w * shard);
  if (foe.d.w > 0.0) { o = shat_o; }
  // a cut feint: dashed, fading
  if (foe.d.z > 0.0) { o = o * (foe.d.z * step(0.5, fract((across + along) * 2.5))); }
  if (beyond) { return vec4<f32>(0.0); }
  return o;
}
"#;

/// The pass: [`FoeTelegraphPass::set`] each frame with the dungeon's marks, [`FoeTelegraphPass::draw`] in the world
/// pass with the frame's group 0 bound.
pub struct FoeTelegraphPass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    quad: wgpu::Buffer,
    groups: Vec<wgpu::BindGroup>,
    /// How many marks the last set put down.
    pub drawn: usize,
}

impl FoeTelegraphPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "foe telegraph", FOE_TELEGRAPH_WGSL);
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("foe telegraph"),
            bind_group_layouts: &[Some(frame_layout), Some(&layout)],
            immediate_size: 0,
        });
        let one = wgpu::BlendFactor::One;
        let blend = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: one,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: one,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
        };
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("foe telegraph"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 8,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x2,
                        offset: 0,
                        shader_location: 0,
                    }],
                })],
            },
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: wgpu::DepthBiasState { constant: -4, slope_scale: -2.0, clamp: 0.0 },
            }),
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(blend),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let quad = buffer(device, bytemuck::cast_slice(&QUAD), wgpu::BufferUsages::VERTEX);
        FoeTelegraphPass { layout, pipeline, quad, groups: Vec::new(), drawn: 0 }
    }

    /// The frame's marks, `contrast` the player's telegraph contrast, `snow_rise` the frame's snow over the ground.
    /// Answers how many will draw.
    pub fn set(&mut self, device: &wgpu::Device, marks: &[FoeMark], contrast: bool, snow_rise: f32) -> usize {
        let lift = telegraph_lift(snow_rise);
        self.groups = marks
            .iter()
            .map(|m| uniform_group(device, &self.layout, bytemuck::cast_slice(&mark_block(m, contrast, lift))).1)
            .collect();
        self.drawn = self.groups.len();
        self.drawn
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.groups.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        pass.set_vertex_buffer(0, self.quad.slice(..));
        for g in &self.groups {
            pass.set_bind_group(1, g, &[]);
            pass.draw(0..6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fields_answer_as_blow_field() {
        let l = blow_field(BlowKind::Lunge, 0.0, 2.0, 0.0);
        assert!(l.inside && !l.rim);
        assert!((l.edge - 2.3 / 4.8).abs() < 1e-6);
        assert!(blow_field(BlowKind::Lunge, 0.55, 2.0, 0.0).rim);
        assert!(!blow_field(BlowKind::Lunge, 0.0, -0.5, 0.0).inside);
        assert!(blow_field(BlowKind::Charge, 0.7, 8.0, 0.0).inside, "the charge's lane is longer and wider");
        assert!(blow_field(BlowKind::Sweep, 0.0, 0.2, 0.0).inside, "the disc at its feet");
        assert!(!blow_field(BlowKind::Sweep, 0.0, -2.0, 0.0).inside, "behind the arc");
        assert!(blow_field(BlowKind::Slam, 0.0, 2.95, 0.0).rim);
        assert!(!blow_field(BlowKind::Ring, 0.0, 1.0, 0.0).inside, "safe at its feet");
        assert!(blow_field(BlowKind::Ring, 3.0, 0.0, 0.0).inside);
        assert!(blow_field(BlowKind::Leap, 0.0, 6.0, 6.0).inside && !blow_field(BlowKind::Leap, 0.0, 0.0, 6.0).inside);
        assert!(
            blow_field(BlowKind::Aimed, 0.2, 7.0, 8.0).inside && !blow_field(BlowKind::Aimed, 0.3, 7.0, 8.0).inside
        );
        assert_eq!(BlowKind::Ring.quad_half(None), 4.6);
        assert_eq!(BlowKind::Leap.quad_half(Some(5.0)), 5.0 + 1.8 + 0.6);
        assert_eq!(BlowKind::Leap.quad_half(None), 9.0 + 1.8 + 0.6);
        assert_eq!(BlowKind::of("pyre").map(BlowKind::shader_kind), Some(2));
    }

    #[test]
    fn now_runs_over_the_last_stretch() {
        assert_eq!(now_share(0.7, 0.0), 0.0);
        assert_eq!(now_share(0.7, 1.0), 1.0);
        assert!((now_share(0.8, 0.875) - 0.5).abs() < 1e-6);
        let m = FoeMark {
            origin: [1.0, 2.0, 3.0],
            yaw: 0.5,
            kind: BlowKind::Slam,
            ahead: None,
            t: 1.0,
            flash: 0.5,
            cut: 0.0,
            shatter: 0.0,
            windup: 0.9,
            slope: [0.0; 2],
            color: BLOW_COLOR,
            iron: true,
            near_floor: TELL_NEAR_FLOOR,
            own: None,
        };
        let b = mark_block(&m, true, telegraph_lift(0.0));
        assert_eq!((b[4], b[5], b[8], b[9], b[12], b[15]), (3.6, 0.06, 2.0, 1.0, 2.0, 0.0), "a flash has no now");
        assert_eq!((b[16], b[17], b[20]), (0.6, 1.0, 1.0));
        let own = OwnSize::of(BlowKind::Leap, 0.0, 0.0, 0.0, 4.0);
        let b = mark_block(&FoeMark { kind: BlowKind::Leap, own: Some(own), ..m }, false, 0.06);
        assert_eq!((b[4], b[8], b[9], b[12]), (4.6, 4.0, 0.0, 2.0), "a Volley's disc at its own radius");
    }

    #[test]
    fn the_wgsl_validates() {
        let src = [include_str!("shaders/frame.wgsl"), include_str!("shaders/fog.wgsl"), FOE_TELEGRAPH_WGSL].join("\n");
        let module = wgpu::naga::front::wgsl::parse_str(&src).expect("foe telegraph parses");
        wgpu::naga::valid::Validator::new(Default::default(), Default::default())
            .validate(&module)
            .expect("foe telegraph validates");
    }
}
