//! The harness's ropes (src/systems/wagon/wagonRopes.js): each trace and rein a chain of points stepped by Verlet
//! integration, pinned at both ends where the scene puts them this frame, and drawn as a four-sided tube with both
//! windings. A rope whose end leapt is laid again at rest, never swung across the leap.

// `!(x > y)`: a NaN reads as the JS's own test reads it.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use crate::makers::trig;
use crate::mesh::js_hypot;

/// Points a rope, sides a ring.
pub const POINTS: usize = 9;
pub const SIDES: usize = 4;
pub const GRAVITY: f64 = 9.81;
pub const DAMPING: f64 = 0.97;
pub const ITERATIONS: usize = 10;
pub const MAX_STEP: f64 = 1.0 / 60.0;
pub const MAX_STEPS: f64 = 4.0;
/// How far an end may move in one step and still be a move (m, times the drawn scale).
pub const LEAP: f64 = 3.0;

/// A rope's kind: a trace hangs a little, a rein a little more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RopeKind {
    Trace,
    Rein,
}

impl RopeKind {
    pub fn slack(self) -> f64 {
        match self {
            RopeKind::Trace => 1.02,
            RopeKind::Rein => 1.06,
        }
    }
    pub fn radius(self) -> f64 {
        match self {
            RopeKind::Trace => 0.022,
            RopeKind::Rein => 0.011,
        }
    }
}

/// One rope: its points now (`p`) and a step ago (`q`), its ends as last stepped.
#[derive(Clone, Debug, PartialEq)]
pub struct Rope {
    pub kind: RopeKind,
    pub p: Vec<f64>,
    pub q: Vec<f64>,
    pub a: [f64; 3],
    pub b: [f64; 3],
    pub laid: bool,
}

/// newRope: a fresh rope, unlaid (its first step lays it).
pub fn new_rope(kind: RopeKind) -> Rope {
    Rope { kind, p: vec![0.0; POINTS * 3], q: vec![0.0; POINTS * 3], a: [0.0; 3], b: [0.0; 3], laid: false }
}

/// restSag: the parabola's sag whose arc is `slack` times its chord `d`.
pub fn rest_sag(d: f64, slack: f64) -> f64 {
    ((3.0 * d * (slack * d - d)) / 8.0).max(0.0).sqrt()
}

/// layRope: along the chord, dropped by the sag, with no velocity.
pub fn lay_rope(rope: &mut Rope, a: [f64; 3], b: [f64; 3]) {
    let d = js_hypot(&[b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let sag = rest_sag(d, rope.kind.slack());
    for i in 0..POINTS {
        let t = i as f64 / (POINTS - 1) as f64;
        let drop = 4.0 * sag * t * (1.0 - t);
        for k in 0..3 {
            rope.p[i * 3 + k] = a[k] + (b[k] - a[k]) * t;
        }
        rope.p[i * 3 + 1] -= drop;
    }
    rope.q.clone_from(&rope.p);
    rope.a = a;
    rope.b = b;
    rope.laid = true;
}

fn len3(x: f64, y: f64, z: f64) -> f64 {
    (x * x + y * y + z * z).sqrt()
}

fn pin_ends(rope: &mut Rope, a: [f64; 3], b: [f64; 3]) {
    let e = (POINTS - 1) * 3;
    rope.p[..3].copy_from_slice(&a);
    rope.q[..3].copy_from_slice(&a);
    rope.p[e..e + 3].copy_from_slice(&b);
    rope.q[e..e + 3].copy_from_slice(&b);
}

/// stepRope: one frame with the ends at `a` and `b`, `dt` seconds in steps no longer than MAX_STEP (at most
/// MAX_STEPS of them; a longer frame's rest is dropped), `scale` the drawn scale (gravity and the leap grow with it).
pub fn step_rope(rope: &mut Rope, a: [f64; 3], b: [f64; 3], dt: f64, scale: f64) {
    let s = if scale > 0.0 { scale } else { 1.0 };
    let leapt = !rope.laid
        || len3(a[0] - rope.a[0], a[1] - rope.a[1], a[2] - rope.a[2]) > LEAP * s
        || len3(b[0] - rope.b[0], b[1] - rope.b[1], b[2] - rope.b[2]) > LEAP * s;
    if leapt || !(dt > 0.0) {
        if leapt {
            lay_rope(rope, a, b);
        } else {
            pin_ends(rope, a, b);
            rope.a = a;
            rope.b = b;
        }
        return;
    }
    let steps = MAX_STEPS.min((dt / MAX_STEP).ceil().max(1.0));
    let h = dt.min(MAX_STEP * steps) / steps;
    let span = len3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let link = (span * rope.kind.slack()) / (POINTS - 1) as f64;
    let (a0, b0) = (rope.a, rope.b);
    let n = POINTS;
    let steps_n = steps as usize;
    for st in 1..=steps_n {
        let t = st as f64 / steps;
        let mut ea = [0.0; 3];
        let mut eb = [0.0; 3];
        for k in 0..3 {
            ea[k] = a0[k] + (a[k] - a0[k]) * t;
            eb[k] = b0[k] + (b[k] - b0[k]) * t;
        }
        let (p, q) = (&mut rope.p, &mut rope.q);
        for i in 1..n - 1 {
            for k in 0..3 {
                let o = i * 3 + k;
                let v = (p[o] - q[o]) * DAMPING;
                q[o] = p[o];
                p[o] += v + if k == 1 { -GRAVITY * s * h * h } else { 0.0 };
            }
        }
        pin_ends(rope, ea, eb);
        let p = &mut rope.p;
        for _ in 0..ITERATIONS {
            for i in 0..n - 1 {
                let (o, u) = (i * 3, i * 3 + 3);
                let (dx, dy, dz) = (p[u] - p[o], p[u + 1] - p[o + 1], p[u + 2] - p[o + 2]);
                let len = len3(dx, dy, dz);
                if !(len > 1e-9) {
                    continue;
                }
                let wa = if i == 0 { 0.0 } else { 1.0 };
                let wb = if i + 1 == n - 1 { 0.0 } else { 1.0 };
                if wa + wb == 0.0 {
                    continue;
                }
                let f = (len - link) / len / (wa + wb);
                p[o] += dx * f * wa;
                p[o + 1] += dy * f * wa;
                p[o + 2] += dz * f * wa;
                p[u] -= dx * f * wb;
                p[u + 1] -= dy * f * wb;
                p[u + 2] -= dz * f * wb;
            }
        }
    }
    rope.a = a;
    rope.b = b;
}

/// tubeVertexCount: each rope's rings, each ring SIDES + 1 (the seam's vertex twice, so the picture wraps).
pub fn tube_vertex_count(ropes: usize) -> usize {
    ropes * POINTS * (SIDES + 1)
}

/// tubeModel's laid-once half for `count` ropes: the uvs (round the strap, half a picture a link along it) and the
/// indices, both windings.
pub fn tube_model(count: usize) -> (Vec<f32>, Vec<u32>) {
    let ring = SIDES + 1;
    let verts = tube_vertex_count(count);
    let mut uvs = vec![0f32; verts * 2];
    let mut idx = Vec::new();
    for r in 0..count {
        let base = r * POINTS * ring;
        for i in 0..POINTS {
            for k in 0..=SIDES {
                let v = base + i * ring + k;
                uvs[v * 2] = (k as f64 / SIDES as f64) as f32;
                uvs[v * 2 + 1] = (i as f64 * 0.5) as f32;
            }
        }
        for i in 0..POINTS - 1 {
            for k in 0..SIDES {
                let a = (base + i * ring + k) as u32;
                let b = (base + (i + 1) * ring + k) as u32;
                let (c, d) = (a + 1, b + 1);
                idx.extend_from_slice(&[a, b, c, c, b, d, a, c, b, c, d, b]);
            }
        }
    }
    (uvs, idx)
}

/// tubeInto: rope `r`'s tube into `positions` / `normals` - a ring of `radius` round each point, square to the chord
/// through its neighbours, its first side level (the world's up crossed with it; a rope hanging straight down takes
/// the world's x).
pub fn tube_into(rope: &Rope, r: usize, radius: f64, positions: &mut [f32], normals: &mut [f32]) {
    let ring = SIDES + 1;
    let p = &rope.p;
    let n = POINTS;
    for i in 0..n {
        let i0 = i.saturating_sub(1) * 3;
        let i1 = (i + 1).min(n - 1) * 3;
        let (mut tx, mut ty, mut tz) = (p[i1] - p[i0], p[i1 + 1] - p[i0 + 1], p[i1 + 2] - p[i0 + 2]);
        let tl = js_hypot(&[tx, ty, tz]);
        let tl = if tl == 0.0 || tl.is_nan() { 1.0 } else { tl };
        tx /= tl;
        ty /= tl;
        tz /= tl;
        let (mut sx, mut sy, mut sz) = (-tz, 0.0, tx);
        let mut sl = js_hypot(&[sx, sy, sz]);
        if sl < 1e-6 {
            (sx, sy, sz, sl) = (1.0, 0.0, 0.0, 1.0);
        }
        sx /= sl;
        sy /= sl;
        sz /= sl;
        let (ux, uy, uz) = (sy * tz - sz * ty, sz * tx - sx * tz, sx * ty - sy * tx);
        for k in 0..=SIDES {
            let th = (k as f64 / SIDES as f64) * std::f64::consts::PI * 2.0;
            let (c, sn) = (trig::cos(th), trig::sin(th));
            let (nx, ny, nz) = (c * sx + sn * ux, c * sy + sn * uy, c * sz + sn * uz);
            let v = ((r * n + i) * ring + k) * 3;
            positions[v] = (p[i * 3] + nx * radius) as f32;
            positions[v + 1] = (p[i * 3 + 1] + ny * radius) as f32;
            positions[v + 2] = (p[i * 3 + 2] + nz * radius) as f32;
            normals[v] = nx as f32;
            normals[v + 1] = ny as f32;
            normals[v + 2] = nz as f32;
        }
    }
}
