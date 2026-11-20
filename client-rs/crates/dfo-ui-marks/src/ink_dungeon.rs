//! The dungeon's 3D map in ink, ported from `src/ui/ink/inkDungeonGL.js`: the dungeon's own revealed faces drawn as
//! seen (back faces dropped, so a room lies open), then a second pass that inks the outline, the creases and the
//! depth steps, and fills each face with its tone (stone joints on floors, hatching on walls, waves on water, lead on
//! a stair's risers).
//!
//! The JS runs the two passes as WebGL2 shaders. This port runs the same two passes on the CPU into a [`UiImage`]
//! the caller uploads: the projection is orthographic, so every attribute is affine across a triangle and the
//! shader's `fwidth` is the triangle's own screen gradient. The noise uses the shaders' sine hash in `f32`.
//! [`row_mesh`] (the per-row world mesh, its riser marks and its storey) is held to the JS by the unit tests.

use dfo_ui::image::UiImage;

/// src/ui/ink/inkMap.js INK_RGB.
pub const INK_RGB: [f64; 3] = [58.0, 40.0, 22.0];
/// `slicingPositionY(0, EYE_HEIGHT, DEFAULT_SLICING_BIAS_Y)`: how far above a storey's floor its slice is cut.
pub const SLICE_ABOVE: f64 = 1.7 + 0.2;
pub const FADE_FROM: f64 = 1.5;
pub const FADE_OVER: f64 = 9.0;
pub const FADE_FLOOR: f64 = 0.35;
/// A near-vertical face no taller than this is a stair's riser (drawn in lead).
pub const RISER_MAX: f64 = 0.45;
pub const LEAD_RGB: [f64; 3] = [74.0, 74.0, 80.0];
pub const WATER_RGB: [f64; 3] = [40.0, 86.0, 128.0];
pub const WAVE_STEP: f64 = 1.6;
pub const WAVE_SHARE: f64 = 0.6;
pub const STONE: f64 = 1.0;
pub const JOINT_TONE: f64 = 0.24;
pub const WATER_RULE: f64 = 0.3;
/// Every storey but the player's is drawn at this share of the ink.
pub const OTHER_FLOOR: f64 = 0.3;
/// src/systems/automap/automapFloors.js `FLOOR_NY`: cos of the motor's 70 degree slope limit.
pub fn floor_face_ny() -> f64 {
    (70.0f64 * std::f64::consts::PI / 180.0).cos()
}
/// A floor this level or more is flat; between [`floor_face_ny`] and this it is a ramp.
pub const CLIMB_NY: f64 = 0.999;

/// `faceInkOf`: which ink a face of normal `ny` takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceInk {
    Floor,
    Ceiling,
    Wall,
}

pub fn face_ink_of(ny: f64) -> FaceInk {
    if ny > floor_face_ny() {
        FaceInk::Floor
    } else if ny < -0.6 {
        FaceInk::Ceiling
    } else {
        FaceInk::Wall
    }
}

/// `climbsOf`: a ramp or a stair's tread climbs between storeys (it is never cut at a storey's slice).
pub fn climbs_of(ny: f64, mark: f64) -> bool {
    (ny > floor_face_ny() && ny < CLIMB_NY) || (mark > 1.2 && mark < 1.5)
}

/// One revealed model row: its positions (x, y, z triples), its triangle indices, its column-major model matrix and
/// its water level, as the automap hands them.
#[derive(Debug, Clone, Default)]
pub struct InkRow {
    pub positions: Vec<f64>,
    pub indices: Vec<u32>,
    pub matrix: Option<[f64; 16]>,
    pub water_level: Option<f64>,
}

/// `rowMesh`: a row's triangles in world space, one normal per face with its mark in `w` (1 a face, 2 a riser, 1.4
/// a tread of a stair), the water level and the row's storey (the height holding the most level area).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RowMesh {
    pub pos: Vec<[f64; 3]>,
    pub nrm: Vec<[f64; 4]>,
    pub water: f64,
    pub row_y: f64,
}

pub fn row_mesh(r: &InkRow) -> RowMesh {
    let n = r.indices.len() - r.indices.len() % 3;
    let p = &r.positions;
    let tx = |i: usize| -> [f64; 3] {
        let (x, y, z) = (p[i * 3], p[i * 3 + 1], p[i * 3 + 2]);
        match &r.matrix {
            None => [x, y, z],
            Some(m) => [
                m[0] * x + m[4] * y + m[8] * z + m[12],
                m[1] * x + m[5] * y + m[9] * z + m[13],
                m[2] * x + m[6] * y + m[10] * z + m[14],
            ],
        }
    };
    let mut pos = Vec::with_capacity(n);
    let mut nrm = Vec::with_capacity(n);
    for t in (0..n).step_by(3) {
        let (a, b, c) = (tx(r.indices[t] as usize), tx(r.indices[t + 1] as usize), tx(r.indices[t + 2] as usize));
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let (nx, ny, nz) = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]);
        let l = {
            let l = (nx * nx + ny * ny + nz * nz).sqrt();
            if l == 0.0 {
                1.0
            } else {
                l
            }
        };
        let rise = a[1].max(b[1]).max(c[1]) - a[1].min(b[1]).min(c[1]);
        let riser = if (ny / l).abs() < 0.35 && rise <= RISER_MAX { 2.0 } else { 1.0 };
        pos.extend([a, b, c]);
        nrm.extend([[nx / l, ny / l, nz / l, riser]; 3]);
    }
    let risers = (0..n).step_by(3).filter(|&k| nrm[k][3] > 1.5).count();
    if risers >= 8 {
        for k in (0..n).step_by(3) {
            if nrm[k][3] < 1.5 && nrm[k][1] > floor_face_ny() {
                for v in 0..3 {
                    nrm[k + v][3] = 1.4;
                }
            }
        }
    }
    // Level area by height (quarter metres), kept in first-seen order as the JS Map is.
    let mut area: Vec<(f64, f64)> = Vec::new();
    for k in (0..n).step_by(3) {
        if nrm[k][1].abs() <= 0.6 || nrm[k][3] > 1.5 {
            continue;
        }
        let (a, b, c) = (pos[k], pos[k + 1], pos[k + 2]);
        let (ux, uz, vx, vz) = (b[0] - a[0], b[2] - a[2], c[0] - a[0], c[2] - a[2]);
        let s = (ux * vz - uz * vx).abs() / 2.0;
        let key = ((a[1] + b[1] + c[1]) / 3.0 * 4.0).round() / 4.0;
        match area.iter_mut().find(|(y, _)| *y == key) {
            Some(e) => e.1 += s,
            None => area.push((key, s)),
        }
    }
    let (mut row_y, mut most) = (f64::INFINITY, 0.0f64);
    for &(y, a) in &area {
        if a > most * 1.0001 || ((a - most).abs() <= most * 1e-4 && y < row_y) {
            most = a;
            row_y = y;
        }
    }
    if !row_y.is_finite() {
        for q in &pos {
            row_y = row_y.min(q[1]);
        }
    }
    RowMesh {
        pos,
        nrm,
        water: r.water_level.filter(|w| w.is_finite()).unwrap_or(-1e9),
        row_y: if row_y.is_finite() { row_y } else { 0.0 },
    }
}

/// The sheet's projection: a world point's paper pixel is `origin + axes[0] * x + axes[1] * y + axes[2] * z` (the
/// JS's `paper`), and its depth `d0 + d[0] * x + d[1] * y + d[2] * z` grows toward the eye (the JS's `depth`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InkProjection {
    pub origin: [f64; 2],
    pub axes: [[f64; 2]; 3],
    pub d0: f64,
    pub d: [f64; 3],
}

/// One frame's view (`render`'s arguments).
#[derive(Debug, Clone, PartialEq)]
pub struct InkFrame {
    pub proj: InkProjection,
    /// The slice: nothing above this height is drawn.
    pub clip_y: f64,
    pub w: u32,
    pub h: u32,
    pub dpr: f64,
    /// Paper pixels a metre: thickens the line and the wobble.
    pub scale: f64,
    /// Every storey's floor height (the all-floors view), or empty for one slice.
    pub storeys: Vec<f64>,
    pub focus_y: f64,
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}
fn hash_a(x: f32, y: f32) -> f32 {
    fract((x * 127.1 + y * 311.7).sin() * 43758.547)
}
fn hash_b(x: f32, y: f32) -> f32 {
    fract((x * 12.9898 + y * 78.233).sin() * 43758.547)
}
fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn vnoise(h: fn(f32, f32) -> f32, x: f64, y: f64) -> f64 {
    let (ix, iy) = (x.floor() as f32, y.floor() as f32);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let g = |a: f32, b: f32| h(ix + a, iy + b) as f64;
    mix(mix(g(0.0, 0.0), g(1.0, 0.0), fx), mix(g(0.0, 1.0), g(1.0, 1.0), fx), fy)
}

/// The first pass's texels: facing (0..1 per axis) and tone, then fade, pencil (0 ink, 0.5 water, 1 lead) and drawn,
/// each kept at 8 bits as the RGBA8 targets are; depth in 0..1, nearer smaller.
#[derive(Clone, Copy, Default)]
struct Texel {
    n: [u8; 4],
    k: [u8; 4],
    depth: f32,
}

fn q8(x: f64) -> u8 {
    (x.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The per-fragment inputs of the first pass.
struct Frag {
    w: [f64; 3],
    // the world position's screen gradients (per pixel in x and y)
    dx: [f64; 3],
    dy: [f64; 3],
    n: [f64; 4],
    water: f64,
    row_y: f64,
}

struct Uniforms {
    clip_y: f64,
    eye: [f64; 3],
    light: [f64; 3],
    storeys: Vec<f64>,
    focus: f64,
}

fn fw(g: [f64; 3], f: &Frag) -> f64 {
    let d = |v: [f64; 3]| g[0] * v[0] + g[1] * v[1] + g[2] * v[2];
    d(f.dx).abs() + d(f.dy).abs()
}

fn stone_joint(f: &Frag, s: f64) -> (f64, f64, [f64; 2]) {
    let (x, z) = (f.w[0], f.w[2]);
    let qy = z / s;
    let q = [x / s + 0.5 * (qy.floor().rem_euclid(2.0)), qy];
    let cell = [q[0].floor(), q[1].floor()];
    let fr = [q[0] - cell[0], q[1] - cell[1]];
    let fwq = [fw([1.0 / s, 0.0, 0.0], f).max(1e-5), fw([0.0, 0.0, 1.0 / s], f).max(1e-5)];
    let e = [fr[0].min(1.0 - fr[0]) / fwq[0], fr[1].min(1.0 - fr[1]) / fwq[1]];
    let joint = 1.0 - smooth(0.5, 1.35, e[0].min(e[1]));
    let far = [(1.0 - fr[0]) / fwq[0], (1.0 - fr[1]) / fwq[1]];
    let bevel = 1.0 - smooth(1.2, 2.6, far[0].min(far[1]));
    (joint, bevel, cell)
}

/// FS_A: the face's texel, or `None` where it is discarded.
fn shade(f: &Frag, u: &Uniforms) -> Option<([f64; 4], [f64; 4])> {
    let fny = floor_face_ny();
    if f.w[1] > u.clip_y {
        return None;
    }
    let n = [f.n[0], f.n[1], f.n[2]];
    let mut clip_here = u.clip_y;
    let mut dim = 1.0;
    if !u.storeys.is_empty() {
        let mut base = u.storeys[0];
        for &s in &u.storeys {
            if s <= f.row_y + 0.75 {
                base = base.max(s);
            }
        }
        clip_here = u.clip_y.min(base + SLICE_ABOVE);
        if f.w[1] > clip_here && !climbs_of(n[1], f.n[3]) {
            return None;
        }
        if (base - u.focus).abs() > 0.75 {
            dim = OTHER_FLOOR;
        }
    }
    if n[0] * u.eye[0] + n[1] * u.eye[1] + n[2] * u.eye[2] < 0.0 {
        return None;
    }
    let fade = dim * mix(1.0, FADE_FLOOR, ((clip_here - f.w[1] - FADE_FROM) / FADE_OVER).clamp(0.0, 1.0));
    if f.n[3] > 1.5 {
        return Some(([0.5, 1.0, 0.5, 0.15], [fade, 0.0, 1.0, 1.0]));
    }
    let (w, h) = (f.w, |x: f64, y: f64| hash_a(x as f32, y as f32) as f64);
    let mut pencil = 0.0;
    let wet = w[1] <= f.water;
    let mut joint = 0.0;
    let mut tone;
    if n[1] > fny {
        let base = (fw([1.0, 0.0, 0.0], f).max(fw([0.0, 0.0, 1.0], f)) / STONE).max(1e-5);
        let lvl = (base / 0.1).log2().max(0.0);
        let (k0, t) = (lvl.floor(), lvl - lvl.floor());
        let (ja, ba, ca) = stone_joint(f, STONE * k0.exp2());
        let (jb, bb, _) = stone_joint(f, STONE * (k0 + 1.0).exp2());
        let weak = 1.0 / (1.0 + 0.45 * k0);
        joint = mix(ja * weak, jb / (1.0 + 0.45 * (k0 + 1.0)), t);
        let bevel = mix(ba, bb, t) * if k0 < 0.5 { 1.0 - t } else { 0.0 };
        let (cell, stones) = (ca, 1.0);
        let grain =
            0.5 + 0.5 * ((w[0] - w[2]) * 23.0 + h(((w[0] + w[2]) * 1.3).floor(), (w[1] * 1.3).floor()) * 6.0).sin();
        let grain_aa = 1.0 - smooth(0.35, 0.9, fw([23.0, 0.0, -23.0], f) / std::f64::consts::TAU);
        tone = 0.105
            + 0.04 * grain * grain_aa
            + (0.045 * h(cell[0] + 3.0, cell[1] + 3.0) - 0.018) * stones
            + 0.03 * bevel
            + JOINT_TONE * joint;
        pencil = 1.0;
    } else if n[1] < -0.6 {
        tone = 0.18;
    } else {
        let lit = ((n[0] * u.light[0] + n[1] * u.light[1] + n[2] * u.light[2]) * 0.5 + 0.5).clamp(0.0, 1.0);
        let (ax, az) = (-n[2] + 1e-5, n[0] + 1e-5);
        let al = (ax * ax + az * az).sqrt();
        let (ax, az) = (ax / al, az / al);
        let along = w[0] * ax + w[2] * az;
        let uu = along * 4.0 + h((w[1] * 2.0).floor(), (along * 4.0).floor()) * 0.25;
        let hatch =
            (1.0 - smooth(0.06, 0.16, ((uu - uu.floor()) - 0.5).abs() * 2.0 - 0.78)) * (1.0 - smooth(0.2, 0.55, lit));
        tone = 0.06 + 0.1 * (1.0 - lit) + hatch * 0.16;
    }
    if wet {
        pencil = 0.5;
        let deep = ((f.water - w[1]) / 2.5).clamp(0.0, 1.0);
        if n[1] > fny {
            let cloud = vnoise(hash_a, w[0] * 0.45, w[2] * 0.45) * 0.6
                + vnoise(hash_a, w[0] * 1.3 + 17.0, w[2] * 1.3 + 17.0) * 0.4;
            tone = 0.2 + 0.12 * deep + 0.07 * (cloud - 0.5) + 0.05 * joint;
            let qy = w[2] / WAVE_STEP;
            let q = [w[0] / WAVE_STEP + 0.5 * qy.floor().rem_euclid(2.0), qy];
            let wc = [q[0].floor(), q[1].floor()];
            let fr = [q[0] - wc[0], q[1] - wc[1]];
            if h(wc[0] + 11.0, wc[1] + 11.0) < WAVE_SHARE {
                let j = [(h(wc[0] + 3.0, wc[1] + 3.0) - 0.5) * 0.3, (h(wc[0] + 5.0, wc[1] + 5.0) - 0.5) * 0.3];
                let len = 0.3 + 0.12 * h(wc[0] + 9.0, wc[1] + 9.0);
                let uu = (fr[0] - 0.5 - j[0]) / len;
                let pi = std::f64::consts::PI;
                let crest = 0.5 + j[1] + 0.045 * (uu * pi + 0.35 * (uu * pi).sin()).sin();
                let d_px = (fr[1] - crest).abs() / fw([0.0, 0.0, 1.0 / WAVE_STEP], f).max(1e-5);
                let taper = 1.0 - smooth(0.7, 1.0, uu.abs());
                let on = if uu.abs() <= 1.0 { 1.0 } else { 0.0 };
                let stroke = (1.0 - smooth(0.45 + 0.5 * taper, 1.2 + 0.5 * taper, d_px)) * on;
                let small = 1.0 - smooth(0.35, 0.8, fw([1.0 / WAVE_STEP, 0.0, 0.0], f));
                tone = tone.max((0.62 + 0.2 * taper) * stroke * small);
            }
        } else if n[1] >= -0.6 {
            let ry = w[1] / WATER_RULE;
            let fry = ry - ry.floor();
            let fwr = fw([0.0, 1.0 / WATER_RULE, 0.0], f);
            let r_px = fry.min(1.0 - fry) / fwr.max(1e-5);
            let rule = (1.0 - smooth(0.4, 1.2, r_px)) * (1.0 - smooth(0.25, 0.6, fwr));
            tone = 0.16 + 0.1 * deep + 0.28 * rule;
        }
    }
    if f.water > -1e8 && n[1] <= fny && n[1] >= -0.6 {
        let w_px = (w[1] - f.water).abs() / fw([0.0, 1.0, 0.0], f).max(1e-5);
        let line = 1.0 - smooth(0.7, 1.7, w_px);
        if line > 0.0 {
            pencil = 0.5;
            tone = tone.max(0.9 * line);
        }
    }
    Some(([n[0] * 0.5 + 0.5, n[1] * 0.5 + 0.5, n[2] * 0.5 + 0.5, tone.clamp(0.02, 1.0)], [fade, 0.0, pencil, 1.0]))
}

/// The two passes over `meshes`: the inked dungeon as straight RGBA, `frame.w` x `frame.h`, transparent off the
/// faces.
pub fn render_ink(meshes: &[RowMesh], frame: &InkFrame) -> UiImage {
    let (wpx, hpx) = (frame.w as usize, frame.h as usize);
    let mut buf = vec![Texel { depth: 1.0, ..Default::default() }; wpx * hpx];
    let pr = &frame.proj;
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for m in meshes {
        for p in &m.pos {
            for a in 0..3 {
                lo[a] = lo[a].min(p[a]);
                hi[a] = hi[a].max(p[a]);
            }
        }
    }
    let dep = |p: [f64; 3]| pr.d0 + pr.d[0] * p[0] + pr.d[1] * p[1] + pr.d[2] * p[2];
    let (mut dmin, mut dmax) = (f64::INFINITY, f64::NEG_INFINITY);
    for x in [lo[0], hi[0]] {
        for y in [lo[1], hi[1]] {
            for z in [lo[2], hi[2]] {
                let v = dep([x, y, z]);
                dmin = dmin.min(v);
                dmax = dmax.max(v);
            }
        }
    }
    if dmax.partial_cmp(&dmin) != Some(std::cmp::Ordering::Greater) {
        (dmin, dmax) = (-1.0, 1.0);
    }
    let span = dmax - dmin + 2.0;
    let mid = (dmax + dmin) / 2.0;
    let el = {
        let l = (pr.d[0] * pr.d[0] + pr.d[1] * pr.d[1] + pr.d[2] * pr.d[2]).sqrt();
        if l == 0.0 {
            1.0
        } else {
            l
        }
    };
    let (lx, lz) = (-pr.axes[0][0], -pr.axes[2][0]);
    let ll = {
        let l = (lx * lx + lz * lz).sqrt();
        if l == 0.0 {
            1.0
        } else {
            l
        }
    };
    let st: Vec<f64> = frame.storeys.iter().copied().filter(|s| s.is_finite()).take(32).collect();
    let mut focus = st.first().copied().unwrap_or(0.0);
    for &y in &st {
        if (y - frame.focus_y).abs() < (focus - frame.focus_y).abs() {
            focus = y;
        }
    }
    let u = Uniforms {
        clip_y: frame.clip_y,
        eye: [pr.d[0] / el, pr.d[1] / el, pr.d[2] / el],
        light: [(lx / ll) * 0.6 - 0.3, 0.5, (lz / ll) * 0.6],
        storeys: st,
        focus,
    };
    let dpr = frame.dpr;
    let scr = |p: [f64; 3]| -> [f64; 3] {
        let x = (pr.origin[0] + pr.axes[0][0] * p[0] + pr.axes[1][0] * p[1] + pr.axes[2][0] * p[2]) * dpr;
        let y = (pr.origin[1] + pr.axes[0][1] * p[0] + pr.axes[1][1] * p[1] + pr.axes[2][1] * p[2]) * dpr;
        // the depth texel: 0.5 - (d - mid) / span, nearer smaller
        [x, y, 0.5 - (dep(p) - mid) / span]
    };
    for m in meshes {
        for t in (0..m.pos.len()).step_by(3) {
            let (a, b, c) = (m.pos[t], m.pos[t + 1], m.pos[t + 2]);
            let (sa, sb, sc) = (scr(a), scr(b), scr(c));
            let area = (sb[0] - sa[0]) * (sc[1] - sa[1]) - (sc[0] - sa[0]) * (sb[1] - sa[1]);
            if area.abs() < 1e-12 {
                continue;
            }
            // world position as an affine function of the screen point: its gradients
            let grad = |va: f64, vb: f64, vc: f64| -> (f64, f64) {
                let gx = ((vb - va) * (sc[1] - sa[1]) - (vc - va) * (sb[1] - sa[1])) / area;
                let gy = ((vc - va) * (sb[0] - sa[0]) - (vb - va) * (sc[0] - sa[0])) / area;
                (gx, gy)
            };
            let g = [grad(a[0], b[0], c[0]), grad(a[1], b[1], c[1]), grad(a[2], b[2], c[2])];
            let gz = grad(sa[2], sb[2], sc[2]);
            let x0 = sa[0].min(sb[0]).min(sc[0]).floor().max(0.0) as usize;
            let x1 = (sa[0].max(sb[0]).max(sc[0]).ceil() as isize).min(wpx as isize - 1);
            let y0 = sa[1].min(sb[1]).min(sc[1]).floor().max(0.0) as usize;
            let y1 = (sa[1].max(sb[1]).max(sc[1]).ceil() as isize).min(hpx as isize - 1);
            if x1 < 0 || y1 < 0 {
                continue;
            }
            let mut frag = Frag {
                w: [0.0; 3],
                dx: [g[0].0, g[1].0, g[2].0],
                dy: [g[0].1, g[1].1, g[2].1],
                n: m.nrm[t],
                water: m.water,
                row_y: m.row_y,
            };
            let edge =
                |p: [f64; 3], q: [f64; 3], x: f64, y: f64| (q[0] - p[0]) * (y - p[1]) - (q[1] - p[1]) * (x - p[0]);
            for py in y0..=y1 as usize {
                for px in x0..=x1 as usize {
                    let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
                    let (e0, e1, e2) = (edge(sa, sb, x, y), edge(sb, sc, x, y), edge(sc, sa, x, y));
                    let inside = (e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0) || (e0 <= 0.0 && e1 <= 0.0 && e2 <= 0.0);
                    if !inside {
                        continue;
                    }
                    let (ox, oy) = (x - sa[0], y - sa[1]);
                    let z = sa[2] + gz.0 * ox + gz.1 * oy;
                    let cell = &mut buf[py * wpx + px];
                    if z >= cell.depth as f64 || !(0.0..=1.0).contains(&z) {
                        continue;
                    }
                    frag.w = [0, 1, 2].map(|i| a[i] + g[i].0 * ox + g[i].1 * oy);
                    if let Some((n4, k4)) = shade(&frag, &u) {
                        *cell = Texel { n: n4.map(q8), k: k4.map(q8), depth: z as f32 };
                    }
                }
            }
        }
    }
    ink_pass(&buf, frame, span)
}

/// FS_B: the outline, the creases and the depth steps over the first pass, then the tones.
fn ink_pass(buf: &[Texel], frame: &InkFrame, span: f64) -> UiImage {
    let (w, h) = (frame.w as i64, frame.h as i64);
    let dpr = frame.dpr;
    let wob = (frame.scale * 0.12).clamp(0.6, 2.2) * dpr;
    let line = ((0.6 + frame.scale * 0.1).min(2.5) * dpr).round().max(1.0);
    let at = |x: f64, y: f64| -> &Texel {
        // nearest texel, clamped; x, y in pixels from the top-left
        let (ix, iy) = ((x.floor() as i64).clamp(0, w - 1), (y.floor() as i64).clamp(0, h - 1));
        &buf[(iy * w + ix) as usize]
    };
    let ink = INK_RGB.map(|c| c / 255.0);
    let lead = LEAD_RGB.map(|c| c / 255.0);
    let water = WATER_RGB.map(|c| c / 255.0);
    let f = |b: u8| b as f64 / 255.0;
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for py in 0..h {
        for px in 0..w {
            // the shader's pixel coordinate counts up from the bottom row
            let (gx, gy) = (px as f64 + 0.5, (h - py) as f64 - 0.5);
            let n2 = |x: f64, y: f64| vnoise(hash_b, x, y);
            let wx = (n2(gx * 0.045, gy * 0.045) - 0.5) * wob;
            let wy = (n2(gx * 0.045 + 31.7, gy * 0.045 + 31.7) - 0.5) * wob;
            // wobble in the shader's y-up frame is y-down here
            let (sx, sy) = (px as f64 + 0.5 + wx, py as f64 + 0.5 - wy);
            let c = at(sx, sy);
            let here = c.k[3] > 0;
            let mut edge: f64 = 0.0;
            let mut fade_e = if here { f(c.k[0]) } else { 0.0 };
            for i in 0..8 {
                let r = if i < 4 { 1.0 } else { line };
                let off = match i % 4 {
                    0 => (r, 0.0),
                    1 => (-r, 0.0),
                    2 => (0.0, -r),
                    _ => (0.0, r),
                };
                let cn = at(sx + off.0, sy + off.1);
                let there = cn.k[3] > 0;
                if here != there {
                    edge = 1.0;
                    fade_e = fade_e.max(if there { f(cn.k[0]) } else { 0.0 });
                    continue;
                }
                if !here {
                    continue;
                }
                if (f(cn.k[1]) - f(c.k[1])).abs() > 0.5 {
                    edge = 1.0;
                }
                let a = [0, 1, 2].map(|j| f(c.n[j]) * 2.0 - 1.0);
                let b = [0, 1, 2].map(|j| f(cn.n[j]) * 2.0 - 1.0);
                if a[0] * b[0] + a[1] * b[1] + a[2] * b[2] < 0.8 {
                    edge = edge.max(0.85);
                }
            }
            if here {
                let d = c.depth as f64;
                for s in [1.0, line] {
                    let l = at(sx - s, sy);
                    let r = at(sx + s, sy);
                    let t = at(sx, sy + s);
                    let b = at(sx, sy - s);
                    let lh = l.k[3] > 0 && r.k[3] > 0;
                    let vh = t.k[3] > 0 && b.k[3] > 0;
                    let lap = (if lh { l.depth as f64 + r.depth as f64 - 2.0 * d } else { 0.0 }).max(if vh {
                        t.depth as f64 + b.depth as f64 - 2.0 * d
                    } else {
                        0.0
                    });
                    if lap * span > 0.3 {
                        edge = 1.0;
                    }
                }
            }
            let tone = if here { f(c.n[3]) * f(c.k[0]) } else { 0.0 };
            let ea = edge * 0.92 * fade_e.max(0.35);
            let kb = if here { f(c.k[2]) } else { 0.0 };
            let surf = if (kb - 0.5).abs() < 0.2 { water } else { [0, 1, 2].map(|j| mix(ink[j], lead[j], kb)) };
            let a = ea + tone * (1.0 - ea);
            let o = ((py * w + px) * 4) as usize;
            if a > 0.0 {
                for j in 0..3 {
                    // the canvas is premultiplied; the UiImage is straight
                    rgba[o + j] = q8((ink[j] * ea + surf[j] * tone * (1.0 - ea)) / a);
                }
                rgba[o + 3] = q8(a);
            }
        }
    }
    UiImage { width: frame.w, height: frame.h, rgba }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_floor(y: f64, size: f64) -> InkRow {
        InkRow {
            positions: vec![0.0, y, 0.0, 0.0, y, size, size, y, size, size, y, 0.0],
            // wound so the normal points up
            indices: vec![0, 1, 2, 0, 2, 3],
            matrix: None,
            water_level: None,
        }
    }

    #[test]
    fn floors_walls_and_ceilings() {
        assert_eq!(face_ink_of(1.0), FaceInk::Floor);
        assert_eq!(face_ink_of(0.0), FaceInk::Wall);
        assert_eq!(face_ink_of(-1.0), FaceInk::Ceiling);
        assert!(climbs_of(0.9, 1.0));
        assert!(!climbs_of(1.0, 1.0));
        assert!(climbs_of(1.0, 1.4));
        assert!((floor_face_ny() - 0.3420201433256687).abs() < 1e-12);
    }

    #[test]
    fn row_mesh_takes_the_floor_with_the_most_area() {
        let mut r = quad_floor(2.0, 4.0);
        // a small floor higher up, and the matrix lifts both by 1
        r.positions.extend([0.0, 5.0, 0.0, 0.0, 5.0, 1.0, 1.0, 5.0, 1.0]);
        r.indices.extend([4, 5, 6]);
        let mut m = [0.0; 16];
        (m[0], m[5], m[10], m[15], m[13]) = (1.0, 1.0, 1.0, 1.0, 1.0);
        r.matrix = Some(m);
        let mesh = row_mesh(&r);
        assert_eq!(mesh.pos.len(), 9);
        assert_eq!(mesh.row_y, 3.0);
        assert!((mesh.nrm[0][1] - 1.0).abs() < 1e-12);
        assert_eq!(mesh.water, -1e9);
    }

    #[test]
    fn short_walls_are_risers_and_eight_make_treads() {
        let mut r = InkRow::default();
        for i in 0..8 {
            let x = i as f64;
            let b = r.positions.len() as u32 / 3;
            r.positions.extend([x, 0.0, 0.0, x, 0.3, 0.0, x + 0.5, 0.0, 0.0]);
            r.indices.extend([b, b + 1, b + 2]);
        }
        let b = r.positions.len() as u32 / 3;
        r.positions.extend([0.0, 0.3, 0.0, 0.0, 0.3, 1.0, 1.0, 0.3, 1.0]);
        r.indices.extend([b, b + 1, b + 2]);
        let mesh = row_mesh(&r);
        assert!(mesh.nrm[0][3] > 1.5);
        assert_eq!(mesh.nrm[24][3], 1.4);
    }

    #[test]
    fn a_floor_seen_from_above_is_inked_and_outlined() {
        let mesh = row_mesh(&quad_floor(0.0, 10.0));
        // paper: x right, z down the sheet; depth grows with y (the eye is above)
        let frame = InkFrame {
            proj: InkProjection {
                origin: [10.0, 10.0],
                axes: [[4.0, 0.0], [0.0, 0.0], [0.0, 4.0]],
                d0: 0.0,
                d: [0.0, 1.0, 0.0],
            },
            clip_y: 1.0,
            w: 64,
            h: 64,
            dpr: 1.0,
            scale: 4.0,
            storeys: vec![],
            focus_y: 0.0,
        };
        let img = render_ink(std::slice::from_ref(&mesh), &frame);
        let px = |x: usize, y: usize| &img.rgba[(y * 64 + x) * 4..(y * 64 + x) * 4 + 4];
        assert_eq!(px(2, 2)[3], 0, "off the floor is clear");
        assert!(px(30, 30)[3] > 0, "the floor has a tone");
        assert!(px(10, 30)[3] > px(30, 30)[3], "its edge is inked darker than its middle");
        // cut above the floor: nothing
        let none = render_ink(&[mesh], &InkFrame { clip_y: -1.0, ..frame });
        assert!(none.rgba.iter().all(|&b| b == 0));
    }
}
