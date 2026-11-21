//! The Burning Court's telegraphs, drawn (src/render/gate/gateTelegraph.js GateTelegraphRenderer, the gate's program):
//! each shape (dfo-hosts `events::gate_telegraph::TelegraphShape`, handed here as a [`TelegraphDraw`]) on a quad laid over
//! its own ground within each court it covers, a path's or a tether's on its own strip, and on along each laid walkway
//! its courts join. Light added and the floor under a fill darkened (ONE, ONE_MINUS_SRC_ALPHA; the frame's alpha kept),
//! no depth written, pulled toward the eye (polygonOffset(-2, -4)), no culling. The fog is the frame's.
// shortcut: the Spire's stage (spireTelegraphFs/Vs: the fog floor, the fill's opacity, the looks, the grammars' pools
// 3..8 and drawFloors' fight-floor triangles) is not ported; port it with the Elite Spire's fight (src/scenes/eliteGates/egFight.js).

use crate::renderer::{buffer, shader, uniform_group, uniform_layout, DEPTH_FORMAT};

/// TELEGRAPH_KIND, as the shader's `uKind` says them.
pub mod kind {
    pub const CONE: u8 = 0;
    pub const DISC: u8 = 1;
    pub const DISCS: u8 = 2;
    pub const LANE: u8 = 3;
    pub const RING: u8 = 4;
    pub const ALL: u8 = 5;
    pub const SPOKES: u8 = 6;
    pub const MARK: u8 = 7;
    pub const WEDGES: u8 = 8;
}
/// TELEGRAPH_POOL, and the Spire's pools the quad's bounds still know (TELEGRAPH_POOL_SPIRE).
pub mod pool {
    pub const BLOW: u8 = 0;
    pub const GROUND: u8 = 1;
    pub const PATH: u8 = 2;
    pub const PULL: u8 = 5;
    pub const CHAIN: u8 = 6;
    pub const RING: u8 = 7;
}

pub const TELEGRAPH_POINTS_MAX: usize = 10;
pub const TELEGRAPH_LIFT: f32 = 0.05;
pub const TELEGRAPH_MARGIN: f32 = 0.5;
pub const TELEGRAPH_REACH: f32 = 4.0;
pub const TELEGRAPH_MARK_RING: f32 = 0.2;
pub const TELEGRAPH_TIGHT_PAD: f32 = 0.05;
pub const TELEGRAPH_RING_REACH: f32 = 0.5;
pub const TELEGRAPH_TICK_REACH: f32 = 0.1;
pub const TELEGRAPH_LINE_H: f32 = 540.0;
pub const TELEGRAPH_LINE_W_MAX: f32 = 1.6;
pub const TELEGRAPH_EDGE: [f32; 3] = [1.0, 0.36, 0.05];

/// telegraphLineW: the line is two pixels wherever it is seen, wider on a screen shorter than TELEGRAPH_LINE_H.
pub fn telegraph_line_w(h: f32) -> f32 {
    let h = if h > 0.0 { h } else { TELEGRAPH_LINE_H };
    (TELEGRAPH_LINE_H / h.max(1.0)).clamp(1.0, TELEGRAPH_LINE_W_MAX)
}

/// One shape as the host hands it (TelegraphShape in f32): `court` -1 for the whole arena's, `n` the spokes' or the
/// wedges' count.
#[derive(Clone, Debug, PartialEq)]
pub struct TelegraphDraw {
    pub kind: u8,
    pub origin: [f32; 2],
    pub yaw: f32,
    pub r: f32,
    pub half_arc: f32,
    pub body: f32,
    pub end: [f32; 2],
    pub half_w: f32,
    pub r0: f32,
    pub r1: f32,
    pub points: Vec<[f32; 2]>,
    pub n: f32,
    pub t: f32,
    pub flash: f32,
    pub alpha: f32,
    pub color: [f32; 3],
    pub edge: [f32; 3],
    pub run_s: f32,
    pub pool: u8,
    pub court: i32,
    pub style: u8,
    pub since: f32,
    pub span: f32,
    pub after: f32,
}

/// The floor the shapes lie over: the court frame's origin in the scene (COURT_CENTRE), its courts' centres in that
/// frame (COURTS), their radius (COURT_R) and, for the whole arena's shapes, the night's floors among them (None: all).
#[derive(Clone, Copy, Debug)]
pub struct TelegraphFloor<'a> {
    pub centre: [f32; 3],
    pub courts: &'a [[f32; 2]],
    pub r: f32,
    pub ks: Option<&'a [usize]>,
}

/// A walkway (src/net/gate/gateBrain.js walkwayOf): its floors `a` and `b`, its start, its direction, its length, and how far it is
/// laid now (0..1, walkFormed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TelegraphWalk {
    pub a: usize,
    pub b: usize,
    pub start: [f32; 2],
    pub u: [f32; 2],
    pub len: f32,
    pub laid: f32,
}

/// AUDIT EG V (L6-4): [x0, z0, x1, z1] `pad` out.
fn boxed(x0: f32, z0: f32, x1: f32, z1: f32, pad: f32) -> [f32; 4] {
    [x0 - pad, z0 - pad, x1 + pad, z1 + pad]
}

/// telegraphMarkReach: how far from where he stands his mark can draw anything.
pub fn telegraph_mark_reach(sh: &TelegraphDraw) -> f32 {
    (sh.r + TELEGRAPH_MARK_RING).max(sh.r.hypot(sh.half_w)).max(sh.r + sh.r1) + TELEGRAPH_TIGHT_PAD
}

/// stripW: a path's or a tether's own strip's half-width, None for any other shape.
fn strip_w(sh: &TelegraphDraw) -> Option<f32> {
    if sh.kind != kind::LANE {
        return None;
    }
    let across = match sh.pool {
        pool::PATH | pool::CHAIN => sh.half_w,
        pool::PULL => 2.0 * sh.half_w + TELEGRAPH_TICK_REACH,
        _ => return None,
    };
    Some(across + TELEGRAPH_TIGHT_PAD)
}

/// telegraphBounds: the ground a shape can draw on, [x0, z0, x1, z1] in the court frame; None for one over the whole
/// court (a ring, the whole floor, spokes, wedges) or with no points.
pub fn telegraph_bounds(sh: &TelegraphDraw) -> Option<[f32; 4]> {
    let [ox, oz] = sh.origin;
    match sh.kind {
        kind::CONE | kind::DISC => {
            let ring = sh.kind == kind::DISC && sh.pool == pool::RING;
            Some(boxed(ox, oz, ox, oz, sh.r + if ring { TELEGRAPH_RING_REACH } else { TELEGRAPH_REACH }))
        }
        kind::MARK => Some(boxed(ox, oz, ox, oz, telegraph_mark_reach(sh))),
        kind::LANE => {
            let [ex, ez] = sh.end;
            let pad = strip_w(sh).unwrap_or(sh.half_w + TELEGRAPH_REACH);
            Some(boxed(ox.min(ex), oz.min(ez), ox.max(ex), oz.max(ez), pad))
        }
        kind::DISCS => {
            let first = sh.points.first()?;
            let mut b = [first[0], first[1], first[0], first[1]];
            for p in &sh.points {
                b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
            }
            Some(boxed(b[0], b[1], b[2], b[3], sh.r + TELEGRAPH_REACH))
        }
        _ => None,
    }
}

/// telegraphStrip: a path's or a tether's own strip, (start, direction, length, half-width); None for any other shape.
pub fn telegraph_strip(sh: &TelegraphDraw) -> Option<([f32; 2], [f32; 2], f32, f32)> {
    let w = strip_w(sh)?;
    let (dx, dz) = (sh.end[0] - sh.origin[0], sh.end[1] - sh.origin[1]);
    let l = dx.hypot(dz);
    let u = if l > 1e-6 { [dx / l, dz / l] } else { [0.0, 1.0] };
    Some(([sh.origin[0] - u[0] * w, sh.origin[1] - u[1] * w], u, l + 2.0 * w, w))
}

/// telegraphQuadOver: the ground the pass lays the quad over for `sh` in court `k`, [x0, z0, x1, z1]: its bounds within
/// the court's own square (the floor and TELEGRAPH_MARGIN past it), the whole square for a shape over the whole court,
/// or None where they do not meet.
pub fn telegraph_quad_over(sh: &TelegraphDraw, k: usize, courts: &[[f32; 2]], r: f32) -> Option<[f32; 4]> {
    let c = courts.get(k)?;
    let half = r + TELEGRAPH_MARGIN;
    let b = telegraph_bounds(sh).unwrap_or([f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY]);
    let q = [(c[0] - half).max(b[0]), (c[1] - half).max(b[1]), (c[0] + half).min(b[2]), (c[1] + half).min(b[3])];
    (q[2] > q[0] && q[3] > q[1]).then_some(q)
}

/// The quad, two triangles over 0..1 (telegraphQuad).
const QUAD: [f32; 12] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0];
/// A walkway's or a path's strip: 0..1 along it, -1..1 across (TELEGRAPH_WALK_QUAD).
const WALK_QUAD: [f32; 12] = [0.0, -1.0, 0.0, 1.0, 1.0, 1.0, 0.0, -1.0, 1.0, 1.0, 1.0, -1.0];
/// The uniform block's floats (16 vec4s and the ten points).
const BLOCK: usize = 4 * (14 + TELEGRAPH_POINTS_MAX);

struct Draw {
    group: wgpu::BindGroup,
    strip: bool,
}

/// The pass: [`TelegraphPass::set`] each frame with the frame's shapes, [`TelegraphPass::draw`] in the world pass with
/// the frame's group 0 bound.
pub struct TelegraphPass {
    layout: wgpu::BindGroupLayout,
    pipeline: wgpu::RenderPipeline,
    quad: wgpu::Buffer,
    walk: wgpu::Buffer,
    draws: Vec<Draw>,
    /// The quads the last set laid (one a court a shape covers), and the walkway strips among them.
    pub drawn: usize,
    pub walked: usize,
}

impl TelegraphPass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat, frame_layout: &wgpu::BindGroupLayout) -> Self {
        let layout = uniform_layout(device, wgpu::ShaderStages::VERTEX_FRAGMENT);
        let module = shader(device, "gate telegraph", include_str!("shaders/gate_telegraph.wgsl"));
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gate telegraph"),
            bind_group_layouts: &[Some(frame_layout), Some(&layout)],
            immediate_size: 0,
        });
        let f = wgpu::BlendFactor::One;
        let blend = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: f,
                dst_factor: wgpu::BlendFactor::OneMinusSrcAlpha,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: f,
                operation: wgpu::BlendOperation::Add,
            },
        };
        // Built by hand, not renderer.rs's `pipeline`: the pass needs the depth bias (GL polygonOffset(-2, -4)).
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("gate telegraph"),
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
        let vb = |v: &[f32]| buffer(device, bytemuck::cast_slice(v), wgpu::BufferUsages::VERTEX);
        TelegraphPass {
            layout,
            pipeline,
            quad: vb(&QUAD),
            walk: vb(&WALK_QUAD),
            draws: Vec::new(),
            drawn: 0,
            walked: 0,
        }
    }

    /// The frame's shapes over `floor`, each on along the walkways `walks` (laid ones only; his mark never), `view_h`
    /// the world image's height in pixels. Answers the quads that will draw.
    pub fn set(
        &mut self,
        device: &wgpu::Device,
        shapes: &[TelegraphDraw],
        floor: &TelegraphFloor,
        walks: &[TelegraphWalk],
        view_h: f32,
    ) -> usize {
        self.draws.clear();
        self.drawn = 0;
        self.walked = 0;
        self.add(device, shapes, floor, walks, view_h)
    }

    /// [`TelegraphPass::set`] without clearing: another floor's shapes laid beside the last set's (a dungeon's Delve
    /// sites, each its own floor, as delvePieces.js draws them one after another). Answers the quads laid in all.
    pub fn add(
        &mut self,
        device: &wgpu::Device,
        shapes: &[TelegraphDraw],
        floor: &TelegraphFloor,
        walks: &[TelegraphWalk],
        view_h: f32,
    ) -> usize {
        for sh in shapes.iter().filter(|s| s.alpha > 0.001) {
            self.shape(device, sh, floor, walks, view_h);
        }
        self.drawn
    }

    fn shape(
        &mut self,
        device: &wgpu::Device,
        sh: &TelegraphDraw,
        floor: &TelegraphFloor,
        walks: &[TelegraphWalk],
        view_h: f32,
    ) {
        let count = if sh.kind == kind::SPOKES || sh.kind == kind::WEDGES { sh.n } else { sh.points.len() as f32 };
        let mut base = [0.0f32; BLOCK];
        let c = floor.centre;
        let mut put = |i: usize, v: [f32; 4]| base[i * 4..i * 4 + 4].copy_from_slice(&v);
        put(0, [c[0], c[1], c[2], TELEGRAPH_LIFT]);
        put(4, [sh.kind as f32, count, sh.style as f32, sh.pool as f32]);
        put(5, [sh.origin[0], sh.origin[1], sh.yaw, sh.r]);
        put(6, [sh.half_arc, sh.body, sh.end[0], sh.end[1]]);
        put(7, [sh.half_w, sh.r0, sh.r1, sh.t]);
        put(8, [sh.flash, sh.alpha.min(1.0), sh.since, sh.span]);
        put(9, [sh.after, sh.run_s, telegraph_line_w(view_h), floor.r]);
        put(12, [sh.color[0], sh.color[1], sh.color[2], 0.0]);
        put(13, [sh.edge[0], sh.edge[1], sh.edge[2], 0.0]);
        for (i, p) in sh.points.iter().take(TELEGRAPH_POINTS_MAX).enumerate() {
            put(14 + i, [p[0], p[1], 0.0, 0.0]);
        }
        let mut push = |block: &[f32; BLOCK], strip: bool| {
            let (_, group) = uniform_group(device, &self.layout, bytemuck::cast_slice(block));
            self.draws.push(Draw { group, strip });
        };
        let one = sh.court >= 0;
        let k0 = if one && (sh.court as usize) < floor.courts.len() { sh.court as usize } else { 0 };
        let ks = if one { k0..k0 + 1 } else { 0..floor.courts.len() };
        let strip = telegraph_strip(sh);
        for k in ks {
            if !one && floor.ks.is_some_and(|ks| !ks.contains(&k)) {
                continue;
            }
            let Some(q) = telegraph_quad_over(sh, k, floor.courts, floor.r) else { continue };
            let mut b = base;
            let ck = floor.courts[k];
            b[4..8].copy_from_slice(&q);
            if let Some((a, u, len, w)) = strip {
                b[8..12].copy_from_slice(&[a[0], a[1], u[0], u[1]]);
                b[12..16].copy_from_slice(&[len, w, 0.0, 1.0]);
            }
            b[40..42].copy_from_slice(&ck);
            push(&b, strip.is_some());
            self.drawn += 1;
        }
        if sh.kind == kind::MARK {
            return;
        }
        // on over the walkways its courts join, as far as each is laid
        let Some(&c0) = floor.courts.get(k0) else { return };
        for w in walks.iter().filter(|w| w.laid > 0.0 && (!one || w.a == k0 || w.b == k0)) {
            let (Some(ca), Some(cb)) = (floor.courts.get(w.a), floor.courts.get(w.b)) else { continue };
            let mut b = base;
            b[8..12].copy_from_slice(&[w.start[0], w.start[1], w.u[0], w.u[1]]);
            b[12..16].copy_from_slice(&[w.len * w.laid.min(1.0), 0.0, 1.0, 0.0]);
            b[40..44].copy_from_slice(&[c0[0], c0[1], ca[0], ca[1]]);
            b[44..46].copy_from_slice(cb);
            push(&b, true);
            self.drawn += 1;
            self.walked += 1;
        }
    }

    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.draws.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for d in &self.draws {
            pass.set_vertex_buffer(0, if d.strip { self.walk.slice(..) } else { self.quad.slice(..) });
            pass.set_bind_group(1, &d.group, &[]);
            pass.draw(0..6, 0..1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn disc(r: f32) -> TelegraphDraw {
        TelegraphDraw {
            kind: kind::DISC,
            origin: [0.0, 0.0],
            yaw: 0.0,
            r,
            half_arc: 0.0,
            body: 1.0,
            end: [0.0, 0.0],
            half_w: 0.0,
            r0: 0.0,
            r1: 0.0,
            points: vec![],
            n: 0.0,
            t: 0.5,
            flash: 0.0,
            alpha: 1.0,
            color: [1.0, 0.4, 0.1],
            edge: TELEGRAPH_EDGE,
            run_s: 0.0,
            pool: pool::BLOW,
            court: 0,
            style: 1,
            since: 0.5,
            span: 1.0,
            after: -1.0,
        }
    }

    #[test]
    fn a_shape_covers_its_own_ground_within_its_court() {
        let courts = [[0.0, 0.0], [-68.0, -22.0]];
        let d = disc(5.0);
        assert_eq!(telegraph_bounds(&d), Some([-9.0, -9.0, 9.0, 9.0]));
        assert_eq!(telegraph_quad_over(&d, 0, &courts, 24.0), Some([-9.0, -9.0, 9.0, 9.0]));
        assert_eq!(telegraph_quad_over(&d, 1, &courts, 24.0), None, "far from the second court");
        let all = TelegraphDraw { kind: kind::ALL, ..disc(5.0) };
        assert_eq!(telegraph_quad_over(&all, 1, &courts, 24.0), Some([-92.5, -46.5, -43.5, 2.5]));
        assert_eq!(telegraph_quad_over(&d, 5, &courts, 24.0), None);
    }

    #[test]
    fn a_path_is_its_own_strip_and_a_mark_its_own_reach() {
        let lane = TelegraphDraw { kind: kind::LANE, pool: pool::PATH, end: [0.0, 10.0], half_w: 1.0, ..disc(0.0) };
        let (a, u, len, w) = telegraph_strip(&lane).unwrap();
        assert_eq!((a, u, len, w), ([0.0, -1.05], [0.0, 1.0], 12.1, 1.05));
        assert_eq!(telegraph_bounds(&lane), Some([-1.05, -1.05, 1.05, 11.05]));
        let blow = TelegraphDraw { pool: pool::BLOW, ..lane.clone() };
        assert!(telegraph_strip(&blow).is_none());
        assert_eq!(telegraph_bounds(&blow), Some([-5.0, -5.0, 5.0, 15.0]));
        let mark = TelegraphDraw { kind: kind::MARK, r: 2.0, r1: 1.6, half_w: 0.85, ..disc(2.0) };
        assert!((telegraph_mark_reach(&mark) - 3.65).abs() < 1e-6);
        assert_eq!(telegraph_line_w(270.0), 1.6);
        assert_eq!(telegraph_line_w(1080.0), 1.0);
        assert_eq!(telegraph_line_w(0.0), 1.0);
    }
}
