//! A dungeon foe's telegraph on the ground (src/render/foeTelegraph.js FoeTelegraphPass, TACT4): one flat quad at the
//! foe's feet in its blow's frame, the shape (lunge, sweep, slam, ring) read in the fragment as ai/foeBlows.js inBlow
//! reads it: a dim outline at once, the fill reaching outward as the wind-up runs, bright at the landing. The look is
//! render/telegraphStyle.js TELEGRAPH_STYLE_GLSL (the line, its dark keyline and the glow past it). Premultiplied over
//! the frame (ONE, ONE_MINUS_SRC_ALPHA), depth-tested, never depth-written, pulled toward the eye (polygonOffset(-2,
//! -4)), no culling, fogged as the frame's. Dungeon marks only: the gate's court has its own pass (gate_telegraph).
// shortcut: no iron rim/hatch (TELL3), cut feint (TELL5), shatter (AUDIT TELL 3.2), contrast (TELL9), charge/leap/aimed/
// pyre kinds or technique marks (TECH1); port them with the dungeon fight's guards and the player's preference.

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
}

/// ai/blowShapes.js TELL_NOW: the last stretch before a landing, seconds.
pub const TELL_NOW: f32 = 0.35;
/// foeTelegraph.js BLOW_LIFT: metres over its ground.
pub const BLOW_LIFT: f32 = 0.06;
/// foeTelegraph.js OUTLINE: metres of rim.
const OUTLINE: f32 = 0.12;
/// The JS's default blow colour.
pub const BLOW_COLOR: [f32; 3] = [1.0, 0.42, 0.12];

/// BLOW_KIND, as the shader's `uKind` says them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowKind {
    Lunge = 0,
    Sweep = 1,
    Slam = 2,
    Ring = 3,
}

impl BlowKind {
    /// REACH: a shape's farthest point from the foe's feet.
    pub fn reach(self) -> f32 {
        match self {
            BlowKind::Lunge => blow::LUNGE_LEN,
            BlowKind::Sweep => blow::SWEEP_R,
            BlowKind::Slam => blow::SLAM_AHEAD + blow::SLAM_R,
            BlowKind::Ring => blow::RING_OUT,
        }
    }
    /// quadHalf: the quad's half-extent, the shape and the glow 0.6 m past it.
    pub fn quad_half(self) -> f32 {
        self.reach() + 0.6
    }
    /// The shader's `uP` for the kind (FoeTelegraphPass.draw).
    fn params(self) -> [f32; 4] {
        match self {
            BlowKind::Lunge => [blow::LUNGE_LEN, blow::LUNGE_HALF_W, 0.0, 0.0],
            BlowKind::Sweep => [blow::SWEEP_R, blow::SWEEP_HALF_ARC, 0.0, 0.0],
            BlowKind::Slam => [blow::SLAM_R, blow::SLAM_AHEAD, 0.0, 0.0],
            BlowKind::Ring => [blow::RING_IN, blow::RING_OUT, 0.0, 0.0],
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
pub fn blow_field(kind: BlowKind, across: f32, along: f32) -> Field {
    use blow::*;
    match kind {
        BlowKind::Lunge => {
            let inside = (-0.3..=LUNGE_LEN).contains(&along) && across.abs() <= LUNGE_HALF_W;
            let edge = ((along + 0.3) / (LUNGE_LEN + 0.3)).max(0.0);
            let rim = inside
                && (LUNGE_LEN - along < OUTLINE || along + 0.3 < OUTLINE || LUNGE_HALF_W - across.abs() < OUTLINE);
            Field { inside, edge, rim }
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
        BlowKind::Slam => {
            let d = across.hypot(along - SLAM_AHEAD);
            let inside = d <= SLAM_R;
            Field { inside, edge: d / SLAM_R, rim: inside && SLAM_R - d < OUTLINE }
        }
    }
}

/// nowShare: how far through the last TELL_NOW before its landing a blow of `windup` s stands at fill `t`.
pub fn now_share(windup: f32, t: f32) -> f32 {
    (1.0 - windup * (1.0 - t) / TELL_NOW).clamp(0.0, 1.0)
}

/// One mark as a dungeon host hands it: the foe's feet, its facing, its kind, its fill `t` (0..1 through the
/// wind-up), its landing flash (1..0, 0 none), the wind-up's length, the ground's slope (rise per metre across,
/// along) and its colour.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeMark {
    pub origin: [f32; 3],
    pub yaw: f32,
    pub kind: BlowKind,
    pub t: f32,
    pub flash: f32,
    pub windup: f32,
    pub slope: [f32; 2],
    pub color: [f32; 3],
}

/// The uniform block's floats (four vec4s).
const BLOCK: usize = 16;
const QUAD: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];

/// foeTelegraph.js VS/FS and telegraphStyle.js's line, in WGSL over the frame's group 0 and fog.
pub const FOE_TELEGRAPH_WGSL: &str = r#"
struct Foe {
  a: vec4<f32>,   // xyz uOrigin, w uYaw
  b: vec4<f32>,   // x uHalf, y uLift, zw uSlope
  p: vec4<f32>,   // uP
  c: vec4<f32>,   // x uKind, y uT, z uFlash, w uNow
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
  let o = telegraph_style(dist, fin, edge, foe.c.y, foe.c.w, foe.c.z, foe.col.rgb, fog_factor_at(v.world));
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

/// A mark's uniform block.
pub fn mark_block(m: &FoeMark) -> [f32; BLOCK + 4] {
    let now = if m.flash > 0.0 { 0.0 } else { now_share(m.windup, m.t) };
    let p = m.kind.params();
    [
        m.origin[0],
        m.origin[1],
        m.origin[2],
        m.yaw,
        m.kind.quad_half(),
        BLOW_LIFT,
        m.slope[0],
        m.slope[1],
        p[0],
        p[1],
        p[2],
        p[3],
        m.kind as u8 as f32,
        m.t,
        m.flash,
        now,
        m.color[0],
        m.color[1],
        m.color[2],
        0.0,
    ]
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

    /// The frame's marks. Answers how many will draw.
    pub fn set(&mut self, device: &wgpu::Device, marks: &[FoeMark]) -> usize {
        self.groups =
            marks.iter().map(|m| uniform_group(device, &self.layout, bytemuck::cast_slice(&mark_block(m))).1).collect();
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
        let l = blow_field(BlowKind::Lunge, 0.0, 2.0);
        assert!(l.inside && !l.rim);
        assert!((l.edge - 2.3 / 4.8).abs() < 1e-6);
        assert!(blow_field(BlowKind::Lunge, 0.55, 2.0).rim);
        assert!(!blow_field(BlowKind::Lunge, 0.0, -0.5).inside);
        assert!(blow_field(BlowKind::Sweep, 0.0, 0.2).inside, "the disc at its feet");
        assert!(!blow_field(BlowKind::Sweep, 0.0, -2.0).inside, "behind the arc");
        assert!(blow_field(BlowKind::Slam, 0.0, 2.95).rim);
        assert!(!blow_field(BlowKind::Ring, 0.0, 1.0).inside, "safe at its feet");
        assert!(blow_field(BlowKind::Ring, 3.0, 0.0).inside);
        assert_eq!(BlowKind::Ring.quad_half(), 4.6);
    }

    #[test]
    fn now_runs_over_the_last_stretch() {
        assert_eq!(now_share(0.7, 0.0), 0.0);
        assert_eq!(now_share(0.7, 1.0), 1.0);
        assert!((now_share(0.7, 0.75) - (1.0 - 0.175 / 0.35)).abs() < 1e-6);
        let m = FoeMark {
            origin: [1.0, 2.0, 3.0],
            yaw: 0.5,
            kind: BlowKind::Slam,
            t: 1.0,
            flash: 0.5,
            windup: 0.9,
            slope: [0.0; 2],
            color: BLOW_COLOR,
        };
        let b = mark_block(&m);
        assert_eq!((b[4], b[8], b[9], b[12], b[15]), (3.6, 2.0, 1.0, 2.0, 0.0), "a flash has no now");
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
