//! Shared geometry for armour pieces on the neutral rig (src/characters/pieces/pieceLoft.js): the one loft whose
//! normals face outward, the key-light shade, the quad and box emitters and the weapon grip bake.

use crate::motion::body_kit::{js_max, js_min};
use dfo_mw::jsmath::{hypot3, js_round, v8math};

pub const SEG_DEFAULT: usize = 24;
/// neutralBody.js ARM_X: the arm axis's distance off the middle.
pub const ARM_X: f64 = 0.235;

/// One flat face: four corners (a triangle repeats its last), its normal, its rig group, and once shaded its ramp
/// colour and intensity.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub p: [f64; 12],
    pub n: [f64; 3],
    pub g: &'static str,
    pub c: Option<[u8; 3]>,
    pub i: Option<f64>,
}
impl Face {
    fn new(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], n: [f64; 3], g: &'static str) -> Face {
        Face { p: [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], d[0], d[1], d[2]], n, g, c: None, i: None }
    }
}

/// A lofted row: its height, its radii, its squareness (`p` < 1 plated, 1 round) and its centre's z.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub y: f64,
    pub rx: f64,
    pub rz: f64,
    pub p: f64,
    pub cz: f64,
}
impl Row {
    pub const fn new(y: f64, rx: f64, rz: f64) -> Row {
        Row { y, rx, rz, p: 1.0, cz: 0.0 }
    }
}

/// loftPiece's options.
#[derive(Clone, Copy, Debug)]
pub struct Loft {
    pub cx: f64,
    pub seg: usize,
    pub group: &'static str,
    pub cap_top: bool,
    pub cap_bottom: bool,
    /// An open arc [from, to] (radians): no caps.
    pub arc: Option<[f64; 2]>,
}
impl Default for Loft {
    fn default() -> Self {
        Loft { cx: 0.0, seg: SEG_DEFAULT, group: "", cap_top: true, cap_bottom: true, arc: None }
    }
}

fn sq(u: f64, p: f64) -> f64 {
    let sign = if u > 0.0 {
        1.0
    } else if u < 0.0 {
        -1.0
    } else {
        u
    };
    sign * u.abs().powf(p)
}
#[allow(clippy::too_many_arguments)]
fn ring(cx: f64, y: f64, cz: f64, rx: f64, rz: f64, i: usize, seg: usize, p: f64, a0: f64, span: f64) -> [f64; 3] {
    let a = a0 + (i as f64 / seg as f64) * span;
    [cx + rx * sq(v8math::cos(a), p), y, cz + rz * sq(v8math::sin(a), p)]
}

/// Loft `rows` into `faces`, centred at (cx, each row's cz), normals forced outward from the ring's centre.
pub fn loft_piece(faces: &mut Vec<Face>, rows: &[Row], o: Loft) {
    let (a0, span) = o.arc.map_or((0.0, std::f64::consts::PI * 2.0), |a| (a[0], a[1] - a[0]));
    let (cap_top, cap_bottom) = if o.arc.is_some() { (false, false) } else { (o.cap_top, o.cap_bottom) };
    let mut r = rows.to_vec();
    r.sort_by(|a, b| (a.y - b.y).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
    let (cx, seg, g) = (o.cx, o.seg, o.group);
    let cap = |faces: &mut Vec<Face>, row: &Row, up: f64| {
        let c = [cx, row.y, row.cz];
        for i in 0..seg {
            let a = ring(cx, row.y, row.cz, row.rx, row.rz, i, seg, row.p, a0, span);
            let b = ring(cx, row.y, row.cz, row.rx, row.rz, i + 1, seg, row.p, a0, span);
            let (t1, t2) = if up > 0.0 { (b, a) } else { (a, b) };
            faces.push(Face::new(c, t1, t2, t2, [0.0, up, 0.0], g));
        }
    };
    if cap_bottom {
        cap(faces, &r[0], -1.0);
    }
    if cap_top {
        cap(faces, &r[r.len() - 1], 1.0);
    }
    for k in 0..r.len().saturating_sub(1) {
        let (a, b) = (r[k], r[k + 1]);
        if (a.y - b.y).abs() < 1e-6 {
            continue;
        }
        for i in 0..seg {
            let p0 = ring(cx, a.y, a.cz, a.rx, a.rz, i, seg, a.p, a0, span);
            let p1 = ring(cx, a.y, a.cz, a.rx, a.rz, i + 1, seg, a.p, a0, span);
            let p2 = ring(cx, b.y, b.cz, b.rx, b.rz, i + 1, seg, b.p, a0, span);
            let p3 = ring(cx, b.y, b.cz, b.rx, b.rz, i, seg, b.p, a0, span);
            let (ux, uy, uz) = (p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]);
            let (vx, vy, vz) = (p3[0] - p0[0], p3[1] - p0[1], p3[2] - p0[2]);
            let (mut nx, mut ny, mut nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
            let l = or1(hypot3(nx, ny, nz));
            nx /= l;
            ny /= l;
            nz /= l;
            let mx = (p0[0] + p2[0]) / 2.0 - cx;
            let mz = (p0[2] + p2[2]) / 2.0 - (a.cz + b.cz) / 2.0;
            if nx * mx + nz * mz < 0.0 {
                nx = -nx;
                ny = -ny;
                nz = -nz;
            }
            faces.push(Face::new(p0, p1, p2, p3, [nx, ny, nz], g));
        }
    }
}

fn or1(x: f64) -> f64 {
    if x == 0.0 || x.is_nan() {
        1.0
    } else {
        x
    }
}

pub type Ramp = [[u8; 3]];

/// A ramp's entry for intensity `t` (0..1), clamped to the ends.
fn ramp_at(ramp: &Ramp, t: f64) -> [u8; 3] {
    let last = (ramp.len() - 1) as f64;
    ramp[js_max(0.0, js_min(last, js_round(t * last))) as usize]
}

/// Bake each face's colour: the ramp by its normal under the upper-right key light, snapped.
pub fn shade_piece(faces: &mut [Face], ramp: &Ramp, floor: f64, bias: f64) {
    let (lx, ly, lz) = (0.5, 0.55, 0.67);
    let ln = hypot3(lx, ly, lz);
    for f in faces {
        let it = js_max(floor, ((f.n[0] * lx + f.n[1] * ly + f.n[2] * lz) / ln) * 0.9 + bias);
        let i = js_min(1.0, it);
        f.i = Some(i);
        f.c = Some(ramp_at(ramp, i));
    }
}
/// shadePiece's default floor and bias.
pub const SHADE_FLOOR: f64 = 0.05;
pub const SHADE_BIAS: f64 = 0.15;

/// One flat face with its normal from (b - a) x (d - a).
pub fn push_quad(out: &mut Vec<Face>, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], g: &'static str) {
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (d[0] - a[0], d[1] - a[1], d[2] - a[2]);
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let l = or1(hypot3(nx, ny, nz));
    out.push(Face::new(a, b, c, d, [nx / l, ny / l, nz / l], g));
}

/// The creature pieces' hand-shaded quad: push_quad's face, its colour snapped straight from `shade`.
#[allow(clippy::too_many_arguments)]
pub fn quad(
    faces: &mut Vec<Face>,
    ramp: &Ramp,
    group: &'static str,
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    d: [f64; 3],
    shade: f64,
) {
    push_quad(faces, a, b, c, d, group);
    let f = faces.last_mut().unwrap();
    f.c = Some(ramp_at(ramp, shade));
    f.i = Some(shade);
}

/// A quad emitter: four corners and a shade.
pub type QuadFn<'a> = dyn FnMut([f64; 3], [f64; 3], [f64; 3], [f64; 3], f64) + 'a;

/// A box family's shading: the front's share and the back, flank and under factors.
#[derive(Clone, Copy, Debug)]
pub struct Boxer {
    pub side: f64,
    pub under: f64,
    pub back: f64,
    pub flank: f64,
}
impl Default for Boxer {
    fn default() -> Self {
        Boxer { side: 0.66, under: 0.3, back: 0.7, flank: 0.85 }
    }
}
impl Boxer {
    /// A six-sided box through `quad`, the front (z1) face at `side`; `top` 0.95 by default.
    #[allow(clippy::too_many_arguments)]
    pub fn emit(&self, q: &mut QuadFn, x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, top: f64) {
        let (side, under) = (self.side, self.under);
        q([x0, y1, z1], [x1, y1, z1], [x1, y0, z1], [x0, y0, z1], side);
        q([x1, y1, z0], [x0, y1, z0], [x0, y0, z0], [x1, y0, z0], side * self.back);
        q([x1, y1, z1], [x1, y1, z0], [x1, y0, z0], [x1, y0, z1], side * self.flank);
        q([x0, y1, z0], [x0, y1, z1], [x0, y0, z1], [x0, y0, z0], side * self.flank);
        q([x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1], top);
        q([x0, y0, z1], [x1, y0, z1], [x1, y0, z0], [x0, y0, z0], under);
    }
}

/// The body's vertical compress (neutralBody.js).
pub const HSCALE: f64 = 0.9;
pub fn compress(faces: &mut [Face]) {
    for f in faces {
        for i in 0..4 {
            f.p[i * 3 + 1] *= HSCALE;
        }
    }
}

pub const STEEL_RAMP: [[u8; 3]; 6] =
    [[38, 40, 46], [64, 68, 78], [102, 108, 120], [146, 152, 166], [184, 192, 206], [214, 222, 236]];
pub const CLOTH_RAMP: [[u8; 3]; 6] =
    [[58, 48, 38], [86, 72, 54], [118, 100, 74], [150, 128, 96], [180, 158, 122], [206, 186, 150]];
pub const MAIL_RAMP: [[u8; 3]; 6] =
    [[32, 34, 40], [52, 56, 64], [80, 86, 96], [112, 120, 132], [146, 154, 168], [180, 188, 202]];
pub const LEATHER_RAMP: [[u8; 3]; 6] =
    [[40, 28, 20], [62, 44, 30], [88, 62, 42], [116, 84, 56], [146, 110, 76], [176, 140, 100]];

/// The weapon grip: every weapon is authored at the left fist and baked about the grip point in it.
pub const LEFT_FIST_X: f64 = -ARM_X;
pub const GRIP_Y: f64 = 0.9;
/// The seat: a sword's handle crosses the palm, so the blade sweeps up-forward from a hanging arm.
pub const SEAT_PITCH: f64 = -2.4 + std::f64::consts::PI / 4.0;
/// The two-hand grip block every two-handed family lofts: the grip at 0.90, the off-hand station at 0.74.
pub const TWO_HAND_GRIP_ROWS: [Row; 4] = [
    Row::new(0.72, 0.026, 0.027),
    Row::new(0.74, 0.028, 0.029),
    Row::new(0.9, 0.028, 0.029),
    Row::new(1.058, 0.026, 0.027),
];

/// Rotate faces (corners and normals) in the y-z plane by `angle` about the line y = pivot_y, z = 0.
pub fn pitch_about(faces: &mut [Face], pivot_y: f64, angle: f64) {
    let (c, s) = (v8math::cos(angle), v8math::sin(angle));
    for f in faces {
        for i in 0..4 {
            let dy = f.p[i * 3 + 1] - pivot_y;
            let z = f.p[i * 3 + 2];
            f.p[i * 3 + 1] = pivot_y + c * dy - s * z;
            f.p[i * 3 + 2] = s * dy + c * z;
        }
        let (ny, nz) = (f.n[1], f.n[2]);
        f.n[1] = c * ny - s * nz;
        f.n[2] = s * ny + c * nz;
    }
}
