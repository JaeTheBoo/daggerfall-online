//! The shared geometry of the neutral rig's pieces, ported from src/characters/pieces/pieceLoft.js: the face every
//! piece emits, the outward loft, the key-light ramp snap, the quad emitter, the height compress, the material ramps
//! and the grip bake's pitch.

use dfo_mw::jsmath::{hypot3, js_round, v8math};

use super::neutral::ARM_X;

/// A ramp colour, dark to light. The JS keeps whatever numbers the ramp holds (palette bytes).
pub type Rgb = [f64; 3];

/// The rig's animation groups (src/characters/engineRig.js GI: body 0, head 1, armL 2, armR 3, legL 4, legR 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Body = 0,
    Head = 1,
    ArmL = 2,
    ArmR = 3,
    LegL = 4,
    LegR = 5,
}

impl Group {
    pub fn name(self) -> &'static str {
        ["body", "head", "armL", "armR", "legL", "legR"][self as usize]
    }
}

/// One rig face: a quad (a triangle repeats its last vertex), its normal, its baked colour, its group, the armour or
/// cloth material that thickened it, and the shading intensity the colour was snapped from.
#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub p: [f64; 12],
    pub n: [f64; 3],
    pub c: Rgb,
    pub g: Group,
    pub mat: Option<String>,
    pub i: f64,
}

impl Face {
    pub fn new(p: [f64; 12], n: [f64; 3], g: Group) -> Self {
        Face { p, n, c: [0.0; 3], g, mat: None, i: 0.0 }
    }
    /// The mean of the four corners.
    pub fn centre(&self) -> [f64; 3] {
        let mut c = [0.0; 3];
        for i in 0..4 {
            for (k, ck) in c.iter_mut().enumerate() {
                *ck += self.p[i * 3 + k];
            }
        }
        c.map(|v| v / 4.0)
    }
}

/// A loft row: height, half-extents, the super-ellipse power, and the ring centre's offsets.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    pub y: f64,
    pub rx: f64,
    pub rz: f64,
    pub p: Option<f64>,
    pub cx: Option<f64>,
    pub cz: Option<f64>,
    pub dx: f64,
}

/// A row with the given height and half-extents.
pub const fn row(y: f64, rx: f64, rz: f64) -> Row {
    Row { y, rx, rz, p: None, cx: None, cz: None, dx: 0.0 }
}

impl Row {
    pub const fn p(mut self, p: f64) -> Self {
        self.p = Some(p);
        self
    }
    pub const fn cx(mut self, cx: f64) -> Self {
        self.cx = Some(cx);
        self
    }
    pub const fn cz(mut self, cz: f64) -> Self {
        self.cz = Some(cz);
        self
    }
    pub const fn dx(mut self, dx: f64) -> Self {
        self.dx = dx;
        self
    }
}

/// src/characters/pieces/pieceLoft.js SEG_DEFAULT.
pub const SEG_DEFAULT: usize = 24;

/// Math.sign(u) * |u|^p: zero keeps its own sign, as the JS's sign does.
pub(crate) fn sq(u: f64, p: f64) -> f64 {
    if u == 0.0 || u.is_nan() {
        return u;
    }
    u.signum() * u.abs().powf(p)
}

#[allow(clippy::too_many_arguments)]
fn ring(cx: f64, y: f64, cz: f64, rx: f64, rz: f64, i: usize, seg: usize, p: f64, a0: f64, span: f64) -> [f64; 3] {
    let a = a0 + (i as f64 / seg as f64) * span;
    [cx + rx * sq(v8math::cos(a), p), y, cz + rz * sq(v8math::sin(a), p)]
}

fn cat4(a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) -> [f64; 12] {
    [a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], d[0], d[1], d[2]]
}

/// loftPiece's options.
#[derive(Clone, Copy, Debug)]
pub struct LoftOpts {
    pub cx: f64,
    pub seg: usize,
    pub group: Group,
    pub cap_top: bool,
    pub cap_bottom: bool,
    pub arc: Option<[f64; 2]>,
}

impl LoftOpts {
    pub fn new(group: Group) -> Self {
        LoftOpts { cx: 0.0, seg: SEG_DEFAULT, group, cap_top: true, cap_bottom: true, arc: None }
    }
}

/// The JS's stable sort of a row list by height.
pub(crate) fn sorted(rows: &[Row]) -> Vec<Row> {
    let mut r = rows.to_vec();
    dfo_js::sort_by(&mut r, |a, b| a.y - b.y);
    r
}

/// src/characters/pieces/pieceLoft.js loftPiece: rows lofted round (cx, each row's cz), normals forced outward, end rings capped by fans
/// unless the loft is an arc.
pub fn loft_piece(faces: &mut Vec<Face>, rows: &[Row], o: LoftOpts) {
    let (a0, span) = o.arc.map_or((0.0, std::f64::consts::PI * 2.0), |a| (a[0], a[1] - a[0]));
    let (cap_top, cap_bottom) = if o.arc.is_some() { (false, false) } else { (o.cap_top, o.cap_bottom) };
    let (cx, seg) = (o.cx, o.seg);
    let r = sorted(rows);
    let cap = |faces: &mut Vec<Face>, row: &Row, up: f64| {
        let (cz, p) = (row.cz.unwrap_or(0.0), row.p.unwrap_or(1.0));
        let c = [cx, row.y, cz];
        for i in 0..seg {
            let a = ring(cx, row.y, cz, row.rx, row.rz, i, seg, p, a0, span);
            let b = ring(cx, row.y, cz, row.rx, row.rz, i + 1, seg, p, a0, span);
            let (t1, t2) = if up > 0.0 { (b, a) } else { (a, b) };
            faces.push(Face::new(cat4(c, t1, t2, t2), [0.0, up, 0.0], o.group));
        }
    };
    if cap_bottom {
        cap(faces, &r[0], -1.0);
    }
    if cap_top {
        cap(faces, &r[r.len() - 1], 1.0);
    }
    for w in r.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if (a.y - b.y).abs() < 1e-6 {
            continue;
        }
        let (pa, pb, az, bz) = (a.p.unwrap_or(1.0), b.p.unwrap_or(1.0), a.cz.unwrap_or(0.0), b.cz.unwrap_or(0.0));
        for i in 0..seg {
            let p0 = ring(cx, a.y, az, a.rx, a.rz, i, seg, pa, a0, span);
            let p1 = ring(cx, a.y, az, a.rx, a.rz, i + 1, seg, pa, a0, span);
            let p2 = ring(cx, b.y, bz, b.rx, b.rz, i + 1, seg, pb, a0, span);
            let p3 = ring(cx, b.y, bz, b.rx, b.rz, i, seg, pb, a0, span);
            let mut n = cross_n(p0, p1, p3);
            let mx = (p0[0] + p2[0]) / 2.0 - cx;
            let mz = (p0[2] + p2[2]) / 2.0 - (az + bz) / 2.0;
            if n[0] * mx + n[2] * mz < 0.0 {
                n = n.map(|v| -v);
            }
            faces.push(Face::new(cat4(p0, p1, p2, p3), n, o.group));
        }
    }
}

/// (b - a) x (d - a), normalised (a zero length divides by 1).
pub(crate) fn cross_n(a: [f64; 3], b: [f64; 3], d: [f64; 3]) -> [f64; 3] {
    let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
    let (vx, vy, vz) = (d[0] - a[0], d[1] - a[1], d[2] - a[2]);
    let (nx, ny, nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
    let l = hypot3(nx, ny, nz);
    let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
    [nx / l, ny / l, nz / l]
}

/// src/characters/pieces/pieceLoft.js rampAt: the ramp step for intensity t, clamped to the ends.
pub fn ramp_at(ramp: &[Rgb], t: f64) -> Rgb {
    let last = ramp.len() as f64 - 1.0;
    ramp[js_round(t * last).min(last).max(0.0) as usize]
}

/// The upper-right key light every piece shades by.
pub(crate) fn key_light(n: &[f64; 3]) -> f64 {
    let (lx, ly, lz) = (0.5, 0.55, 0.67);
    (n[0] * lx + n[1] * ly + n[2] * lz) / hypot3(lx, ly, lz)
}

/// src/characters/pieces/pieceLoft.js shadePiece: each face's colour snapped from the ramp by the key light.
pub fn shade_piece(faces: &mut [Face], ramp: &[Rgb], floor: f64, bias: f64) {
    for f in faces {
        let it = (key_light(&f.n) * 0.9 + bias).max(floor);
        f.i = it.min(1.0);
        f.c = ramp_at(ramp, f.i);
    }
}

/// src/characters/pieces/pieceLoft.js pushQuad: a flat face with its normal from (b - a) x (d - a).
pub fn push_quad(out: &mut Vec<Face>, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3], g: Group) {
    out.push(Face::new(cat4(a, b, c, d), cross_n(a, b, d), g));
}

/// src/characters/pieces/pieceLoft.js HSCALE: the rig's vertical compress.
pub const HSCALE: f64 = 0.9;

/// src/characters/pieces/pieceLoft.js compress.
pub fn compress(faces: &mut [Face]) {
    for f in faces {
        for i in 0..4 {
            f.p[i * 3 + 1] *= HSCALE;
        }
    }
}

pub const STEEL_RAMP: [Rgb; 6] = [
    [38.0, 40.0, 46.0],
    [64.0, 68.0, 78.0],
    [102.0, 108.0, 120.0],
    [146.0, 152.0, 166.0],
    [184.0, 192.0, 206.0],
    [214.0, 222.0, 236.0],
];
pub const CLOTH_RAMP: [Rgb; 6] = [
    [58.0, 48.0, 38.0],
    [86.0, 72.0, 54.0],
    [118.0, 100.0, 74.0],
    [150.0, 128.0, 96.0],
    [180.0, 158.0, 122.0],
    [206.0, 186.0, 150.0],
];
pub const MAIL_RAMP: [Rgb; 6] = [
    [32.0, 34.0, 40.0],
    [52.0, 56.0, 64.0],
    [80.0, 86.0, 96.0],
    [112.0, 120.0, 132.0],
    [146.0, 154.0, 168.0],
    [180.0, 188.0, 202.0],
];
pub const LEATHER_RAMP: [Rgb; 6] = [
    [40.0, 28.0, 20.0],
    [62.0, 44.0, 30.0],
    [88.0, 62.0, 42.0],
    [116.0, 84.0, 56.0],
    [146.0, 110.0, 76.0],
    [176.0, 140.0, 100.0],
];

/// src/characters/pieces/pieceLoft.js LEFT_FIST_X, GRIP_Y and SEAT_PITCH: the weapon grip bake's pivot and seat.
pub const LEFT_FIST_X: f64 = -ARM_X;
pub const GRIP_Y: f64 = 0.9;
pub const SEAT_PITCH: f64 = -2.4 + std::f64::consts::PI / 4.0;

/// src/characters/pieces/pieceLoft.js TWO_HAND_GRIP_ROWS.
pub const TWO_HAND_GRIP_ROWS: [Row; 4] =
    [row(0.72, 0.026, 0.027), row(0.74, 0.028, 0.029), row(0.9, 0.028, 0.029), row(1.058, 0.026, 0.027)];

/// src/characters/pieces/pieceLoft.js pitchAbout: faces (corners and normals) turned in y-z about the line y = pivot_y, z = 0.
pub fn pitch_about(faces: &mut [Face], pivot_y: f64, angle: f64) {
    let (c, s) = (v8math::cos(angle), v8math::sin(angle));
    for f in faces {
        for i in 0..4 {
            let (dy, z) = (f.p[i * 3 + 1] - pivot_y, f.p[i * 3 + 2]);
            f.p[i * 3 + 1] = pivot_y + c * dy - s * z;
            f.p[i * 3 + 2] = s * dy + c * z;
        }
        let (ny, nz) = (f.n[1], f.n[2]);
        f.n[1] = c * ny - s * nz;
        f.n[2] = s * ny + c * nz;
    }
}
