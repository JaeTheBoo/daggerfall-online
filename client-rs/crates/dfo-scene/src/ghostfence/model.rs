//! The Ghostfence's pylons and Ghostgate as models (`src/world/tamriel/ghostfenceModel.js`): metres from a foot, x
//! along the fence, z across it, y up; their solids; and their pictures, painted here (the port's own, no Daggerfall
//! art). A face winds so its cross product points out of its solid.

use std::collections::BTreeMap;
use std::f64::consts::{PI, SQRT_2};

use crate::makers::js::{cos, hypot, round, sin};

/// src/world/tamriel/ghostfence.js GHOSTGATE_HALF: the gate's towers' outer faces, metres along the fence from its middle.
pub const GHOSTGATE_HALF: f64 = 17.0;
/// The pseudo-archive the fence's pictures go up under, and its records.
pub const GHOSTFENCE_ARCHIVE: u32 = 38331;
pub const GF_STONE: u32 = 0;
pub const GF_ORB: u32 = 1;

/// The curtain between two pylons, metres over their feet: from under the ground to under the collar.
pub const CURTAIN_FROM: f64 = -4.0;
pub const CURTAIN_TO: f64 = 20.0;

/// The pylon, metres over its foot (src/world/tamriel/ghostfenceModel.js PYLON).
pub mod pylon {
    pub const SINK: f64 = 3.0;
    pub const PLINTH: [f64; 2] = [2.4, 2.1];
    pub const PLINTH_TOP: f64 = 1.6;
    pub const CAP: [f64; 2] = [2.3, 0.5];
    pub const SHAFT_FROM: f64 = 2.1;
    pub const SHAFT_TO: f64 = 20.0;
    pub const SHAFT_R: [f64; 2] = [1.25, 0.8];
    pub const SHAFT_SIDES: u32 = 8;
    pub const BAND_AT: f64 = 11.0;
    pub const BAND_HALF: f64 = 0.4;
    pub const BAND_R: f64 = 1.15;
    pub const COLLAR_TO: f64 = 21.4;
    pub const COLLAR_R: f64 = 1.6;
    pub const COLLAR_RIM: f64 = 0.6;
    pub const HORN_BASE: f64 = 1.2;
    pub const HORN_MID: [f64; 2] = [1.6, 25.2];
    pub const HORN_TIP: [f64; 2] = [0.3, 28.6];
    pub const HORN_THICK: [f64; 2] = [0.35, 0.2];
    pub const ORB_AT: f64 = 24.8;
    pub const ORB_R: f64 = 1.25;
}

/// Ghostgate (src/world/tamriel/ghostfenceModel.js GHOSTGATE): two towers either side of the passage, a lintel over it.
pub mod gate {
    pub const SINK: f64 = 8.0;
    pub const HALF: f64 = super::GHOSTGATE_HALF;
    pub const PASSAGE: f64 = 5.0;
    pub const DEPTH: f64 = 6.0;
    pub const HEIGHT: f64 = 30.0;
    pub const CORNICE: f64 = 1.5;
    pub const TOP: [f64; 3] = [5.0, 3.0, 5.5];
    pub const LINTEL: [f64; 2] = [12.0, 17.0];
    pub const ORB_OVER: f64 = 1.6;
    pub const ORB_R: f64 = 1.6;
}

/// One picture's run of the index list.
#[derive(Clone, Debug, PartialEq)]
pub struct SubMesh {
    pub texture_archive: u32,
    pub texture_record: u32,
    pub start_index: u32,
    pub primitive_count: u32,
}

/// A model in meshReader's shape: one picture a sub-mesh, in record order.
#[derive(Clone, Debug)]
pub struct GfModel {
    pub positions: Vec<f32>,
    pub normals: Vec<f32>,
    pub uvs: Vec<f32>,
    pub indices: Vec<u32>,
    pub sub_meshes: Vec<SubMesh>,
}

type V3 = [f64; 3];
type Uv = [f64; 2];

/// A frustum's shape (the JS's option bag).
struct Frustum {
    cx: f64,
    cz: f64,
    sides: u32,
    r0: f64,
    r1: f64,
    y0: f64,
    y1: f64,
    turn: f64,
    top: bool,
    foot: bool,
}
impl Default for Frustum {
    fn default() -> Self {
        Frustum { cx: 0.0, cz: 0.0, sides: 4, r0: 0.0, r1: 0.0, y0: 0.0, y1: 0.0, turn: 0.5, top: false, foot: false }
    }
}

/// A model under construction: one list of corners, an index list per picture.
#[derive(Default)]
struct B {
    pos: Vec<f64>,
    nrm: Vec<f64>,
    uv: Vec<f64>,
    groups: BTreeMap<u32, Vec<u32>>,
}

impl B {
    fn tri(&mut self, rec: u32, ix: [u32; 3]) {
        self.groups.entry(rec).or_default().extend(ix);
    }
    fn vert(&mut self, p: V3, n: V3, t: Uv) -> u32 {
        self.pos.extend(p);
        self.nrm.extend(n);
        self.uv.extend(t);
        (self.pos.len() / 3 - 1) as u32
    }
    /// A flat face of 3 or 4 corners, wound out from `inside`, its picture's u, v per corner.
    fn face(&mut self, rec: u32, pts: &[V3], uvs: &[Uv], inside: V3) {
        let (a, b, c) = (pts[0], pts[1], pts[2]);
        let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let mut n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let len = pts.len() as f64;
        let m = pts.iter().fold([0.0; 3], |s: V3, p| [s[0] + p[0] / len, s[1] + p[1] / len, s[2] + p[2] / len]);
        let mut order: Vec<usize> = (0..pts.len()).collect();
        if (m[0] - inside[0]) * n[0] + (m[1] - inside[1]) * n[1] + (m[2] - inside[2]) * n[2] < 0.0 {
            order.reverse();
            n = n.map(|x| -x);
        }
        let l = hypot(&n);
        let l = if l == 0.0 || l.is_nan() { 1.0 } else { l };
        let nn = [n[0] / l, n[1] / l, n[2] / l];
        let ix: Vec<u32> = order.iter().map(|&i| self.vert(pts[i], nn, uvs[i])).collect();
        self.tri(rec, [ix[0], ix[1], ix[2]]);
        if ix.len() == 4 {
            self.tri(rec, [ix[0], ix[2], ix[3]]);
        }
    }
    /// A frustum round the y axis at (cx, cz), its top and foot capped when asked.
    fn frustum(&mut self, rec: u32, f: Frustum) {
        let sides = f.sides as f64;
        let at = |k: f64, r: f64, y: f64| {
            let a = ((k + f.turn) / sides) * 2.0 * PI;
            [f.cx + r * cos(a), y, f.cz + r * sin(a)]
        };
        let inside = [f.cx, (f.y0 + f.y1) / 2.0, f.cz];
        let side = 2.0 * f.r0 * sin(PI / sides);
        for k in 0..f.sides {
            let k = k as f64;
            let pts = [at(k, f.r0, f.y0), at(k + 1.0, f.r0, f.y0), at(k + 1.0, f.r1, f.y1), at(k, f.r1, f.y1)];
            let uvs = [
                [(k * side) / 2.0, f.y0 / 2.0],
                [((k + 1.0) * side) / 2.0, f.y0 / 2.0],
                [((k + 1.0) * side) / 2.0, f.y1 / 2.0],
                [(k * side) / 2.0, f.y1 / 2.0],
            ];
            self.face(rec, &pts, &uvs, inside);
        }
        let cap = |b: &mut B, r: f64, y: f64, below: bool| {
            let c = [f.cx, y, f.cz];
            let ins = [f.cx, y + if below { 1.0 } else { -1.0 }, f.cz];
            for k in 0..f.sides {
                let (p, q) = (at(k as f64, r, y), at(k as f64 + 1.0, r, y));
                b.face(
                    rec,
                    &[c, p, q],
                    &[[f.cx / 2.0, f.cz / 2.0], [p[0] / 2.0, p[2] / 2.0], [q[0] / 2.0, q[2] / 2.0]],
                    ins,
                );
            }
        };
        if f.top {
            cap(self, f.r1, f.y1, false);
        }
        if f.foot {
            cap(self, f.r0, f.y0, true);
        }
    }
    /// A box, x0..x1 by y0..y1 by z0..z1.
    #[allow(clippy::too_many_arguments)]
    fn box_(&mut self, rec: u32, x0: f64, x1: f64, y0: f64, y1: f64, z0: f64, z1: f64) {
        let c = [(x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0];
        let s = 0.5;
        let xy = [[x0 * s, y0 * s], [x1 * s, y0 * s], [x1 * s, y1 * s], [x0 * s, y1 * s]];
        let zy = [[z0 * s, y0 * s], [z1 * s, y0 * s], [z1 * s, y1 * s], [z0 * s, y1 * s]];
        let xz = [[x0 * s, z0 * s], [x1 * s, z0 * s], [x1 * s, z1 * s], [x0 * s, z1 * s]];
        self.face(rec, &[[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], &xy, c);
        self.face(rec, &[[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], &xy, c);
        self.face(rec, &[[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]], &zy, c);
        self.face(rec, &[[x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]], &zy, c);
        self.face(rec, &[[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], &xz, c);
        self.face(rec, &[[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], &xz, c);
    }
    /// A ball of radius r at c, its normals its own (smooth), 10 around by 6 up.
    fn ball(&mut self, rec: u32, c: V3, r: f64) {
        let (around, up) = (10u32, 6u32);
        let base = (self.pos.len() / 3) as u32;
        for j in 0..=up {
            let t = (j as f64 / up as f64) * PI;
            let (y, s) = (cos(t), sin(t));
            for i in 0..=around {
                let a = (i as f64 / around as f64) * 2.0 * PI;
                let n = [s * cos(a), y, s * sin(a)];
                self.vert(
                    [c[0] + r * n[0], c[1] + r * n[1], c[2] + r * n[2]],
                    n,
                    [i as f64 / around as f64, j as f64 / up as f64],
                );
            }
        }
        for j in 0..up {
            for i in 0..around {
                let a = base + j * (around + 1) + i;
                let (b, d) = (a + 1, a + around + 1);
                let e = d + 1;
                self.tri(rec, [a, b, d]);
                self.tri(rec, [b, e, d]); // out of the ball: the rows run down from its top
            }
        }
    }
    fn done(self) -> GfModel {
        let mut indices = Vec::new();
        let mut sub_meshes = Vec::new();
        for (rec, g) in self.groups {
            sub_meshes.push(SubMesh {
                texture_archive: GHOSTFENCE_ARCHIVE,
                texture_record: rec,
                start_index: indices.len() as u32,
                primitive_count: (g.len() / 3) as u32,
            });
            indices.extend(g);
        }
        let f32s = |v: Vec<f64>| v.into_iter().map(|x| x as f32).collect();
        GfModel { positions: f32s(self.pos), normals: f32s(self.nrm), uvs: f32s(self.uv), indices, sub_meshes }
    }
}

/// The pylon's model: its stone and its orb.
pub fn pylon_model() -> GfModel {
    use pylon::*;
    let mut b = B::default();
    let s = GF_STONE;
    let shaft = |r0, r1, y0, y1| Frustum { sides: SHAFT_SIDES, r0, r1, y0, y1, ..Default::default() };
    b.frustum(
        s,
        Frustum { r0: PLINTH[0] * SQRT_2, r1: PLINTH[1] * SQRT_2, y0: -SINK, y1: PLINTH_TOP, ..Default::default() },
    );
    b.frustum(
        s,
        Frustum {
            r0: CAP[0] * SQRT_2,
            r1: CAP[0] * SQRT_2,
            y0: PLINTH_TOP,
            y1: PLINTH_TOP + CAP[1],
            top: true,
            foot: true,
            ..Default::default()
        },
    );
    b.frustum(s, shaft(SHAFT_R[0], SHAFT_R[1], SHAFT_FROM, SHAFT_TO));
    let r_at = |y: f64| SHAFT_R[0] + (SHAFT_R[1] - SHAFT_R[0]) * ((y - SHAFT_FROM) / (SHAFT_TO - SHAFT_FROM));
    b.frustum(s, Frustum { top: true, foot: true, ..shaft(BAND_R, BAND_R, BAND_AT - BAND_HALF, BAND_AT + BAND_HALF) });
    b.frustum(s, shaft(r_at(SHAFT_TO), COLLAR_R, SHAFT_TO, COLLAR_TO));
    b.frustum(s, Frustum { top: true, ..shaft(COLLAR_R, COLLAR_R * 0.94, COLLAR_TO, COLLAR_TO + COLLAR_RIM) });
    let y0 = COLLAR_TO + COLLAR_RIM;
    for [sx, sz] in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]] {
        // a horn: two tapered four-sided runs, out and up to its bend, then in to its tip over the orb
        let pt = |r: f64, y: f64| [(sx * r) / SQRT_2, y, (sz * r) / SQRT_2];
        let mut run = |a: V3, b2: V3, ta: f64, tb: f64| {
            let ax = [b2[0] - a[0], b2[1] - a[1], b2[2] - a[2]];
            let al = hypot(&ax);
            let side = if ax[1].abs() / al > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            let u = [
                ax[1] * side[2] - ax[2] * side[1],
                ax[2] * side[0] - ax[0] * side[2],
                ax[0] * side[1] - ax[1] * side[0],
            ];
            let ul = hypot(&u);
            let w = [ax[1] * u[2] - ax[2] * u[1], ax[2] * u[0] - ax[0] * u[2], ax[0] * u[1] - ax[1] * u[0]];
            let wl = hypot(&w);
            let ring = |c: V3, t: f64| -> [V3; 4] {
                [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]]
                    .map(|[p, q]| std::array::from_fn(|k| c[k] + (u[k] / ul) * p * t + (w[k] / wl) * q * t))
            };
            let (ra, rb) = (ring(a, ta), ring(b2, tb));
            let mid = [(a[0] + b2[0]) / 2.0, (a[1] + b2[1]) / 2.0, (a[2] + b2[2]) / 2.0];
            for k in 0..4 {
                let pts = [ra[k], ra[(k + 1) % 4], rb[(k + 1) % 4], rb[k]];
                b.face(s, &pts, &[[0.0, 0.0], [0.5, 0.0], [0.5, al / 2.0], [0.0, al / 2.0]], mid);
            }
            b.face(s, &rb, &[[0.0, 0.0], [0.5, 0.0], [0.5, 0.5], [0.0, 0.5]], a);
        };
        run(pt(HORN_BASE, y0), pt(HORN_MID[0], HORN_MID[1]), HORN_THICK[0], HORN_THICK[1]);
        run(pt(HORN_MID[0], HORN_MID[1]), pt(HORN_TIP[0], HORN_TIP[1]), HORN_THICK[1], 0.04);
    }
    b.ball(GF_ORB, [0.0, ORB_AT, 0.0], ORB_R);
    b.done()
}

/// The pylon's solid: its plinth and its shaft to the collar, two boxes (the horns and the orb overhead).
pub fn pylon_solid() -> GfModel {
    use pylon::*;
    let mut b = B::default();
    b.box_(0, -CAP[0], CAP[0], -SINK, PLINTH_TOP + CAP[1], -CAP[0], CAP[0]);
    let r = SHAFT_R[0] * cos(PI / SHAFT_SIDES as f64);
    b.box_(0, -r, r, PLINTH_TOP, COLLAR_TO + COLLAR_RIM, -r, r);
    b.done()
}

/// A pylon's footing: the plinth's foot carried down `depth` metres under its sunk foot - its model and its solid.
pub fn pylon_footing(depth: f64) -> (GfModel, GfModel) {
    let w = pylon::PLINTH[0];
    let y1 = -pylon::SINK + 0.25;
    let y0 = -pylon::SINK - depth;
    let (mut m, mut s) = (B::default(), B::default());
    m.box_(GF_STONE, -w, w, y0, y1, -w, w);
    s.box_(0, -w, w, y0, y1, -w, w);
    (m.done(), s.done())
}

/// Ghostgate's model: its two towers, their cornices and stepped tops, the lintel, and an orb on each.
pub fn ghostgate_model() -> GfModel {
    use gate::*;
    let mut b = B::default();
    let s = GF_STONE;
    for sg in [-1.0, 1.0] {
        let (x0, x1) = (sg * PASSAGE, sg * HALF);
        let cx = (x0 + x1) / 2.0;
        let half = (x1 - x0).abs() / 2.0;
        b.box_(s, x0.min(x1), x0.max(x1), -SINK, HEIGHT, -DEPTH, DEPTH);
        b.box_(s, cx - half - 0.4, cx + half + 0.4, HEIGHT, HEIGHT + CORNICE, -DEPTH - 0.4, DEPTH + 0.4);
        let y = HEIGHT + CORNICE;
        b.frustum(
            s,
            Frustum {
                cx,
                r0: TOP[0] * SQRT_2,
                r1: TOP[1] * SQRT_2,
                y0: y,
                y1: y + TOP[2],
                top: true,
                ..Default::default()
            },
        );
        b.ball(GF_ORB, [cx, y + TOP[2] + ORB_OVER, 0.0], ORB_R);
    }
    b.box_(s, -PASSAGE, PASSAGE, LINTEL[0], LINTEL[1], -DEPTH * 0.7, DEPTH * 0.7);
    b.done()
}

/// Ghostgate's solid: its towers and the lintel (the passage under it open).
pub fn ghostgate_solid() -> GfModel {
    use gate::*;
    let mut b = B::default();
    for sg in [-1.0f64, 1.0] {
        let (p, h) = (sg * PASSAGE, sg * HALF);
        b.box_(0, p.min(h), p.max(h), -SINK, HEIGHT + CORNICE, -DEPTH, DEPTH);
    }
    b.box_(0, -PASSAGE, PASSAGE, LINTEL[0], LINTEL[1], -DEPTH * 0.7, DEPTH * 0.7);
    b.done()
}

/// A texel's hash, 0..1 (its picture's own grain).
fn grain(x: u32, y: u32, s: u32) -> f64 {
    let mut h =
        x.wrapping_mul(374761393).wrapping_add(y.wrapping_mul(668265263)).wrapping_add(s.wrapping_mul(2246822519));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}

/// An RGBA picture, top row first.
#[derive(Clone, Debug)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>,
}

/// The fence's pictures: the stone (64 x 64, dark basalt in courses with a paler seam) and the orb (16 x 16).
pub fn ghostfence_pictures() -> (Picture, Picture) {
    const W: u32 = 64;
    let mut stone = Vec::with_capacity((W * W * 4) as usize);
    for y in 0..W {
        for x in 0..W {
            let n = 0.6 * grain(x, y, 1) + 0.4 * grain(x >> 2, y >> 2, 2);
            let joint = y % 16 == 0 || (x + ((y >> 4) & 1) * 16) % 32 == 0;
            let k = (if joint { 0.62 } else { 0.85 + 0.3 * n }) * (1.0 - 0.08 * (((x >> 3) + (y >> 3)) & 1) as f64);
            stone.extend([round(58.0 * k) as u8, round(50.0 * k) as u8, round(50.0 * k) as u8, 255]);
        }
    }
    const O: u32 = 16;
    let mut orb = Vec::with_capacity((O * O * 4) as usize);
    for y in 0..O {
        for x in 0..O {
            let d = (hypot(&[x as f64 - 7.5, y as f64 - 7.5]) / 9.0).min(1.0);
            let k = 1.0 - 0.45 * d;
            orb.extend([round(176.0 * k) as u8, round(255.0 * k) as u8, round(226.0 * k) as u8, 255]);
        }
    }
    (Picture { width: W, height: W, data: stone }, Picture { width: O, height: O, data: orb })
}
