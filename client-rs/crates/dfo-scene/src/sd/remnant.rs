//! src/world/superDungeon/sdRemnantModel.js: the Brass Remnant, its Echoes and the Reset's Hearts, meshes in their own frames (feet at the
//! origin, facing +z, y up): the body whole or as the rig's seven parts, the back-dial and its hand, the rib lamps, the
//! torn heart, the Volley's gear and a Heart, and the matrix that stands a body.

use super::hall_art::SD_HALL_GLOW_RECORD;
use super::remnant_art::{
    dial_record, ending_record, rim_record, tell_record, tell_region, Metal, SD_LAMP_ART, SD_REMNANT_ARCHIVE,
    SD_REMNANT_GOLD_RECORD, SD_REMNANT_HAND_COLD_RECORD, SD_REMNANT_LAMP_RECORD, SD_REMNANT_SILVER_RECORD,
    SD_TELL_ART_SIZE,
};
use super::{Faces, Uv, SD_REALM_BRASS_RECORD, SD_REALM_ROOT_RECORD, V3};
use crate::makers::js::PI;
use crate::makers::js::{cos, sin};
use crate::mesh::{js_hypot, ModelMesh};

/// src/net/superDungeon/sdRemnant.js (the rule thread's): the Remnant's and an Echo's height, a Heart's height and radius.
pub const SD_REM_H: f64 = 7.2;
pub const SD_ECHO_H: f64 = 5.6;
pub const SD_HEART_H: f64 = 2.4;
pub const SD_HEART_R: f64 = 0.9;

// SD_REMNANT_BODY: the parts' measures, its own frame.
pub const LEG_X: f64 = 0.85;
pub const LEG_W: f64 = 0.95;
pub const LEG_H: f64 = 3.0;
pub const HIP_H: f64 = 0.6;
pub const CAGE_H: f64 = 2.3;
pub const CAGE_RX: f64 = 1.15;
pub const CAGE_RZ: f64 = 0.75;
pub const BARS: usize = 8;
pub const BAR: f64 = 0.13;
pub const HEART_Y: f64 = 4.75;
pub const HEART_R: f64 = 0.55;
pub const SHOULDER_H: f64 = 0.6;
pub const SHOULDER_W: f64 = 3.0;
pub const SHOULDER_D: f64 = 1.1;
pub const ARM_X: f64 = 1.95;
pub const ARM_W: f64 = 0.64;
pub const ARM_BOT: f64 = 3.1;
pub const EYE_Y: f64 = 0.36;
pub const EYE_X: f64 = 0.15;
pub const EYE_W: f64 = 0.18;
pub const EYE_H: f64 = 0.06;

/// A gear of the kit (the knee's, the elbow's): its height, tips, roots, teeth, thickness, how far out.
#[derive(Clone, Copy, Debug)]
pub struct KitGear {
    pub y: f64,
    pub r: f64,
    pub root: f64,
    pub teeth: u32,
    pub d: f64,
    pub out: f64,
}

// SD_REMNANT_KIT.
pub const KIT_SIDES: u32 = 10;
pub const KNEE: KitGear = KitGear { y: 1.6, r: 0.42, root: 0.33, teeth: 10, d: 0.14, out: 0.44 };
pub const ELBOW: KitGear = KitGear { y: 4.62, r: 0.36, root: 0.28, teeth: 9, d: 0.14, out: 0.36 };
const BELL_X: f64 = 1.8;
const BELL_TOP: f64 = 6.78;
const BELL_MOUTH: f64 = 5.85;
const BELL_R: f64 = 0.6;
const HELM_R: f64 = 0.5;
const HELM_TOP: f64 = 7.08;
const CROWN_N: usize = 7;
const CROWN_BASE: f64 = 0.3;
const CROWN_Y: f64 = 7.0;
const CROWN_REACH: f64 = 0.78;
const CROWN_W: f64 = 0.07;
const BLADE_ROOT: f64 = 4.5;
const BLADE_W0: f64 = 0.36;
const BLADE_W1: f64 = 0.18;
const BLADE_SPADE: f64 = 3.62;
const BLADE_SPADE_W: f64 = 0.5;
const BLADE_D: f64 = 0.12;
const PIPES: [[f64; 2]; 4] = [[-0.52, 5.95], [-0.26, 6.3], [0.26, 6.42], [0.52, 6.1]];

/// SD_REMNANT_WEAR: what a body in a metal wears (metal, joint, tells cold, dial, rim).
#[derive(Clone, Copy, Debug)]
pub struct Wear {
    pub metal: u32,
    pub joint: u32,
    pub tell: u32,
    pub dial: u32,
    pub rim: u32,
}

pub fn wear(m: Metal) -> Wear {
    let (metal, joint) = match m {
        Metal::Brass => (SD_REALM_BRASS_RECORD, SD_REALM_ROOT_RECORD),
        Metal::Gold => (SD_REMNANT_GOLD_RECORD, SD_REMNANT_GOLD_RECORD),
        Metal::Silver => (SD_REMNANT_SILVER_RECORD, SD_REMNANT_SILVER_RECORD),
    };
    Wear { metal, joint, tell: tell_record(m)[0], dial: dial_record(m), rim: rim_record(m) }
}

// SD_REMNANT_DIAL.
pub const DIAL_Y: f64 = 6.75;
pub const DIAL_Z: f64 = -1.32;
pub const DIAL_R: f64 = 2.2;
const DIAL_RIM: f64 = 2.06;
const DIAL_RING: f64 = 1.55;
const DIAL_D: f64 = 0.1;
const DIAL_TEETH: u32 = 40;
const DIAL_SEG: u32 = 48;
const DIAL_HUB: f64 = 0.3;
const DIAL_SPOKE_W: f64 = 0.16;
const HAND_HZ: f64 = 0.05;
const HAND_LEN: f64 = 2.0;
const HAND_TAIL: f64 = 0.5;
const HAND_W: f64 = 0.12;
const HAND_D: f64 = 0.04;
/// SD_RIB_LAMP.
pub const SD_RIB_LAMP_R: f64 = 0.1;
pub const SD_RIB_LAMP_OUT: f64 = 0.08;

pub const SD_REMNANT_HEART_RECORD: u32 = SD_HALL_GLOW_RECORD.mantella;
pub const SD_REMNANT_EYE_RECORD: u32 = SD_HALL_GLOW_RECORD.brass;

/// remnantScale: how tall a body stands over the model's own height.
pub fn remnant_scale(echo: bool) -> f64 {
    if echo {
        SD_ECHO_H / SD_REM_H
    } else {
        1.0
    }
}

/// SD_REMNANT_PARTS: the rig's parts, in order.
pub const SD_REMNANT_PARTS: [&str; 7] = ["pelvis", "legR", "legL", "torso", "head", "armR", "armL"];

/// heartRecordOf / eyeRecordOf: an Ending's light, else the Mantella's and the brass's glow.
pub fn heart_record_of(ending: Option<&str>) -> u32 {
    ending.and_then(ending_record).unwrap_or(SD_REMNANT_HEART_RECORD)
}
pub fn eye_record_of(ending: Option<&str>) -> u32 {
    ending.and_then(ending_record).unwrap_or(SD_REMNANT_EYE_RECORD)
}

fn vsub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn vcross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn vdot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn vlen(a: V3) -> f64 {
    js_hypot(&a)
}

/// The JS's collectors: faces through as given, or their uvs put into a region of the tell atlas (by the uv, or by
/// the corner's place in a box), or into a cell of the lamps' strip.
#[derive(Clone, Copy)]
enum Map {
    Id,
    Region { r: [f64; 4], su: f64, sv: f64 },
    Place { r: [f64; 4], lo: V3, hi: V3, along: usize },
    Cell { n: f64, w: f64, h: f64 },
}

struct Sink<'a> {
    f: &'a mut Faces,
    m: Map,
}

impl Sink<'_> {
    fn uv(&self, q: Uv) -> Uv {
        let s = SD_TELL_ART_SIZE as f64;
        match self.m {
            Map::Region { r, su, sv } => [
                (r[0] + 0.5 + (q[0] / su).clamp(0.0, 1.0) * (r[2] - 1.0)) / s,
                (r[1] + 0.5 + (q[1] / sv).clamp(0.0, 1.0) * (r[3] - 1.0)) / s,
            ],
            Map::Cell { n, w, h } => [(n * (w / 8.0) + 0.5 + q[0] * (w / 8.0 - 1.0)) / w, (0.5 + q[1] * (h - 1.0)) / h],
            _ => q,
        }
    }

    /// placeRegion's uv of corner p, its v along axis q.
    fn place_at(r: [f64; 4], lo: V3, hi: V3, along: usize, p: V3, q: usize) -> Uv {
        let s = SD_TELL_ART_SIZE as f64;
        let k = |a: usize| ((p[a] - lo[a]) / (hi[a] - lo[a])).clamp(0.0, 1.0);
        [(r[0] + 0.5 + k(along) * (r[2] - 1.0)) / s, (r[1] + 0.5 + k(q) * (r[3] - 1.0)) / s]
    }

    fn across(a: V3, b: V3, c: V3, along: usize) -> usize {
        let n = vcross(vsub(b, a), vsub(c, a));
        let m = [n[0].abs(), n[1].abs(), n[2].abs()];
        let d = if m[0] >= m[1] && m[0] >= m[2] {
            0
        } else if m[1] >= m[2] {
            1
        } else {
            2
        };
        if d == along {
            if along == 2 {
                0
            } else {
                2
            }
        } else {
            3 - d - along
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn tri(&mut self, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv) {
        if let Map::Place { r, lo, hi, along } = self.m {
            let q = Self::across(a, b, c, along);
            let at = |p| Self::place_at(r, lo, hi, along, p, q);
            self.f.tri(rec, a, b, c, at(a), at(b), at(c));
            return;
        }
        let (ua, ub, uc) = (self.uv(ua), self.uv(ub), self.uv(uc));
        self.f.tri(rec, a, b, c, ua, ub, uc);
    }

    #[allow(clippy::too_many_arguments)]
    fn quad(&mut self, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv) {
        if let Map::Place { r, lo, hi, along } = self.m {
            let q = Self::across(a, b, c, along);
            let at = |p| Self::place_at(r, lo, hi, along, p, q);
            self.f.tri(rec, a, b, c, at(a), at(b), at(c));
            self.f.tri(rec, a, c, d, at(a), at(c), at(d));
            return;
        }
        let (ua, ub, uc, ud) = (self.uv(ua), self.uv(ub), self.uv(uc), self.uv(ud));
        self.f.quad(rec, a, b, c, d, ua, ub, uc, ud);
    }

    fn with(&mut self, m: Map) -> Sink<'_> {
        Sink { f: &mut *self.f, m }
    }
}

fn mid4(a: V3, c: V3) -> V3 {
    [(a[0] + c[0]) / 2.0, (a[1] + c[1]) / 2.0, (a[2] + c[2]) / 2.0]
}

/// plate: a quad wound away from `ref`, a metre a tile along its own sides.
fn plate(f: &mut Sink, rec: u32, a: V3, b: V3, c: V3, d: V3, rf: V3) {
    let n = vcross(vsub(b, a), vsub(c, a));
    let mid = mid4(a, c);
    let (u, v) = (vlen(vsub(b, a)), vlen(vsub(d, a)));
    if vdot(n, vsub(mid, rf)) >= 0.0 {
        f.quad(rec, a, b, c, d, [0.0, 0.0], [u, 0.0], [u, v], [0.0, v]);
    } else {
        f.quad(rec, d, c, b, a, [0.0, v], [u, v], [u, 0.0], [0.0, 0.0]);
    }
}

/// facet: a triangle wound away from `ref`.
fn facet(f: &mut Sink, rec: u32, a: V3, b: V3, c: V3, rf: V3) {
    let n = vcross(vsub(b, a), vsub(c, a));
    let mid = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0, (a[2] + b[2] + c[2]) / 3.0];
    if vdot(n, vsub(mid, rf)) >= 0.0 {
        f.tri(rec, a, b, c, [0.0, 0.0], [1.0, 0.0], [0.5, 1.0]);
    } else {
        f.tri(rec, c, b, a, [0.5, 1.0], [1.0, 0.0], [0.0, 0.0]);
    }
}

/// lathe: `profile` [[r, y], ...] turned `n` times about the vertical through (cx, cz), squashed `sz` along z.
#[allow(clippy::too_many_arguments)]
fn lathe(f: &mut Sink, rec: u32, cx: f64, cz: f64, profile: &[[f64; 2]], n: u32, sz: f64, sx: f64) {
    let at = |r: f64, y: f64, a: f64| [cx + cos(a) * r * sx, y, cz + sin(a) * r * sz];
    for w in profile.windows(2) {
        let ([r0, y0], [r1, y1]) = (w[0], w[1]);
        let ym = (y0 + y1) / 2.0;
        for k in 0..n {
            let (a0, a1) = ((k as f64 / n as f64) * PI * 2.0, ((k as f64 + 1.0) / n as f64) * PI * 2.0);
            let rf = [cx, ym, cz];
            if r0 == 0.0 {
                facet(f, rec, at(0.0, y0, a0), at(r1, y1, a0), at(r1, y1, a1), rf);
            } else if r1 == 0.0 {
                facet(f, rec, at(r0, y0, a0), at(r0, y0, a1), at(0.0, y1, a0), rf);
            } else {
                plate(f, rec, at(r0, y0, a0), at(r0, y0, a1), at(r1, y1, a1), at(r1, y1, a0), rf);
            }
        }
    }
}

/// rod: an `n`-sided prism from `a` to `b`, radius r0 at a and r1 at b, capped.
#[allow(clippy::too_many_arguments)]
fn rod(f: &mut Sink, rec: u32, a: V3, b: V3, r0: f64, n: u32, r1: f64) {
    let t = vsub(b, a);
    let l = vlen(t);
    let d = [t[0] / l, t[1] / l, t[2] / l];
    let up = if d[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let e1 = vcross(d, up);
    let l1 = vlen(e1);
    let e1 = [e1[0] / l1, e1[1] / l1, e1[2] / l1];
    let e2 = vcross(d, e1);
    let ring = |c: V3, r: f64, k: u32| {
        let g = (k as f64 / n as f64) * PI * 2.0;
        let (cg, sg) = (cos(g), sin(g));
        [
            c[0] + (e1[0] * cg + e2[0] * sg) * r,
            c[1] + (e1[1] * cg + e2[1] * sg) * r,
            c[2] + (e1[2] * cg + e2[2] * sg) * r,
        ]
    };
    let mid = mid4(a, b);
    for k in 0..n {
        plate(f, rec, ring(a, r0, k), ring(a, r0, k + 1), ring(b, r1, k + 1), ring(b, r1, k), mid);
        facet(f, rec, a, ring(a, r0, k), ring(a, r0, k + 1), mid);
        facet(f, rec, b, ring(b, r1, k + 1), ring(b, r1, k), mid);
    }
}

/// rib: a square bar `w` across along `path`.
fn rib(f: &mut Sink, rec: u32, path: &[V3], w: f64) {
    for i in 0..path.len() - 1 {
        let (a, b) = (path[i], path[i + 1]);
        let t = vsub(b, a);
        let h = w / 2.0;
        let n1 = vcross(t, [0.0, 1.0, 0.0]);
        let l = vlen(n1);
        let n1 = [(n1[0] / l) * h, (n1[1] / l) * h, (n1[2] / l) * h];
        let n2 = [0.0, h, 0.0];
        let mid = mid4(a, b);
        let c = |p: V3, s1: f64, s2: f64| {
            [p[0] + n1[0] * s1 + n2[0] * s2, p[1] + n1[1] * s1 + n2[1] * s2, p[2] + n1[2] * s1 + n2[2] * s2]
        };
        for [s1, s2, s3, s4] in
            [[1.0, 1.0, 1.0, -1.0], [1.0, -1.0, -1.0, -1.0], [-1.0, -1.0, -1.0, 1.0], [-1.0, 1.0, 1.0, 1.0]]
        {
            plate(f, rec, c(a, s1, s2), c(b, s1, s2), c(b, s3, s4), c(a, s3, s4), mid);
        }
        if i == 0 {
            plate(f, rec, c(a, 1.0, 1.0), c(a, 1.0, -1.0), c(a, -1.0, -1.0), c(a, -1.0, 1.0), b);
        }
        if i + 2 == path.len() {
            plate(f, rec, c(b, 1.0, 1.0), c(b, -1.0, 1.0), c(b, -1.0, -1.0), c(b, 1.0, -1.0), a);
        }
    }
}

/// gearX: a gear about the x axis through `c`, both sides of every face.
fn gear_x(f: &mut Sink, rec: u32, c: V3, g: &KitGear) {
    let n = g.teeth * 2;
    let (x0, x1, hub) = (c[0] - g.d / 2.0, c[0] + g.d / 2.0, g.root * 0.35);
    let p = |a: f64, rr: f64, x: f64| [x, c[1] + sin(a) * rr, c[2] + cos(a) * rr];
    let mut both = |a: V3, b: V3, e: V3, h: V3| {
        f.quad(rec, a, b, e, h, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
        f.quad(rec, h, e, b, a, [0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
    };
    for i in 0..n {
        let (a0, a1) = ((i as f64 / n as f64) * PI * 2.0, ((i as f64 + 1.0) / n as f64) * PI * 2.0);
        let r = if i % 2 == 1 { g.root } else { g.r };
        both(p(a0, hub, x1), p(a1, hub, x1), p(a1, r, x1), p(a0, r, x1));
        both(p(a0, r, x0), p(a1, r, x0), p(a1, hub, x0), p(a0, hub, x0));
        both(p(a0, r, x0), p(a0, r, x1), p(a1, r, x1), p(a1, r, x0));
        let r1 = if i % 2 == 1 { g.r } else { g.root };
        both(p(a1, r, x0), p(a1, r1, x0), p(a1, r1, x1), p(a1, r, x1));
    }
}

/// slab: a box of plates; its underside through `under` (a collector and its record) when one is given.
#[allow(clippy::too_many_arguments)]
fn slab(f: &mut Sink, rec: u32, cx: f64, y0: f64, cz: f64, w: f64, h: f64, d: f64, under: Option<(Map, u32)>) {
    let (x0, x1, z0, z1, y1) = (cx - w / 2.0, cx + w / 2.0, cz - d / 2.0, cz + d / 2.0, y0 + h);
    let rf = [cx, y0 + h / 2.0, cz];
    let c = [
        [x0, y1, z0],
        [x1, y1, z0],
        [x1, y1, z1],
        [x0, y1, z1],
        [x0, y0, z0],
        [x1, y0, z0],
        [x1, y0, z1],
        [x0, y0, z1],
    ];
    for [a, b, e, g] in [[0, 3, 2, 1], [4, 5, 6, 7], [0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7]] {
        match under {
            Some((m, urec)) if a == 4 => plate(&mut f.with(m), urec, c[a], c[b], c[e], c[g], rf),
            _ => plate(f, rec, c[a], c[b], c[e], c[g], rf),
        }
    }
}

/// quadUV: a quad with its own uvs, wound away from `ref`.
#[allow(clippy::too_many_arguments)]
fn quad_uv(f: &mut Sink, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, rf: V3) {
    let n = vcross(vsub(b, a), vsub(c, a));
    if vdot(n, vsub(mid4(a, c), rf)) >= 0.0 {
        f.quad(rec, a, b, c, d, ua, ub, uc, ud);
    } else {
        f.quad(rec, d, c, b, a, ud, uc, ub, ua);
    }
}

/// cut: a flat piece cut to the convex outline `pts` ([z, y] in the plane x = cx), `d` thick along x.
fn cut(f: &mut Sink, rec: u32, cx: f64, pts: &[[f64; 2]], d: f64) {
    let (x0, x1) = (cx - d / 2.0, cx + d / 2.0);
    let len = pts.len() as f64;
    let m = pts.iter().fold([0.0, 0.0], |o, q| [o[0] + q[0] / len, o[1] + q[1] / len]);
    let rf = [cx, m[1], m[0]];
    for k in 0..pts.len() {
        let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
        plate(f, rec, [x0, a[1], a[0]], [x0, b[1], b[0]], [x1, b[1], b[0]], [x1, a[1], a[0]], rf);
        facet(f, rec, [x1, m[1], m[0]], [x1, a[1], a[0]], [x1, b[1], b[0]], rf);
        facet(f, rec, [x0, m[1], m[0]], [x0, b[1], b[0]], [x0, a[1], a[0]], rf);
    }
}

/// ribPath: a rib's line (side `s`, row `k` from the bottom), five points from the spine round to the front.
pub fn rib_path(s: f64, k: usize) -> Vec<V3> {
    let yr = LEG_H + HIP_H + 0.5 + k as f64 * 0.4;
    (0..=4)
        .map(|i| {
            let g = (-80.0 + (148.0 * i as f64) / 4.0) * (PI / 180.0);
            [s * cos(g) * CAGE_RX, yr + 0.08 - 0.23 * (i as f64 / 4.0), sin(g) * CAGE_RZ]
        })
        .collect()
}

/// packRemnantFaces: packed, each record from 100 in the Remnant's own archive.
pub fn pack_remnant_faces(f: &Faces) -> ModelMesh {
    let mut m = f.pack();
    for d in &mut m.draws {
        if d.record >= 100 {
            d.archive = SD_REMNANT_ARCHIVE;
        }
    }
    m
}

fn region(key: &str, su: f64, sv: f64) -> Map {
    Map::Region { r: tell_region(key), su, sv }
}

/// emitRemnant: every face of a body, each into `out[part_of(part)]` (parts as SD_REMNANT_PARTS names them).
fn emit_remnant(metal: Metal, out: &mut [Faces], part_of: &dyn Fn(usize) -> usize, ending: Option<&str>) {
    let w = wear(metal);
    let n = KIT_SIDES;
    let part = |name: &str| part_of(SD_REMNANT_PARTS.iter().position(|p| *p == name).expect("a part"));
    for s in [-1.0, 1.0] {
        let f = &mut Sink { f: &mut out[part(if s > 0.0 { "legR" } else { "legL" })], m: Map::Id };
        let x = s * LEG_X;
        slab(f, w.metal, x, 0.0, 0.16, LEG_W, 0.32, 1.45, Some((region("sole", LEG_W, 1.45), w.tell)));
        lathe(f, w.joint, x, 0.0, &[[0.34, 0.32], [0.36, 0.5]], 8, 1.0, 1.0);
        lathe(f, w.metal, x, 0.02, &[[0.36, 0.5], [0.46, 0.9], [0.5, 1.4], [0.44, 1.48]], n, 0.92, 1.0);
        slab(f, w.joint, x, 1.4, 0.4, 0.58, 0.42, 0.3, None);
        gear_x(f, w.joint, [x + s * KNEE.out, KNEE.y, 0.0], &KNEE);
        lathe(f, w.metal, x, 0.0, &[[0.44, 1.48], [0.52, 1.85], [0.58, 2.6], [0.55, LEG_H]], n, 0.9, 1.0);
        for (y0, z) in [(2.48, 0.6), (2.1, 0.66)] {
            slab(f, w.metal, x + s * 0.06, y0, z, 0.86, 0.48, 0.08, None);
        }
    }
    {
        let f = &mut Sink { f: &mut out[part("pelvis")], m: Map::Id };
        let prof = [
            [0.0, LEG_H],
            [1.18, LEG_H],
            [1.25, LEG_H + 0.12],
            [1.25, LEG_H + HIP_H - 0.12],
            [1.12, LEG_H + HIP_H],
            [0.0, LEG_H + HIP_H],
        ];
        lathe(f, w.joint, 0.0, 0.0, &prof, 12, 0.62, 1.0);
        slab(f, w.metal, 0.0, LEG_H + 0.08, 0.76, 0.6, 0.44, 0.08, None);
    }
    let cy0 = LEG_H + HIP_H;
    let sy = cy0 + CAGE_H;
    let ny = sy + SHOULDER_H;
    {
        let f = &mut Sink { f: &mut out[part("torso")], m: Map::Id };
        lathe(f, w.joint, 0.0, 0.0, &[[0.0, cy0], [0.8, cy0], [0.86, cy0 + 0.45], [0.0, cy0 + 0.45]], n, 0.62, 1.0);
        slab(f, w.metal, 0.0, cy0 + 0.3, -0.62, 0.38, 2.2, 0.32, None);
        slab(f, w.metal, 0.0, cy0 + 0.7, -0.8, 1.6, 1.6, 0.12, None);
        {
            let ribs = &mut f.with(region("rib", 0.6, BAR));
            for s in [-1.0, 1.0] {
                for k in 0..BARS / 2 {
                    rib(ribs, w.tell, &rib_path(s, k), BAR);
                }
            }
        }
        let (h, r) = (HEART_Y, HEART_R);
        lathe(
            f,
            heart_record_of(ending),
            0.0,
            0.0,
            &[[0.0, h - r], [r, h + 0.1], [r * 0.68, h + 0.36], [0.0, h + 0.44]],
            8,
            1.0,
            1.0,
        );
        lathe(f, w.joint, 0.0, 0.0, &[[0.0, sy - 0.35], [1.0, sy - 0.35], [1.1, sy], [0.0, sy]], 12, 0.62, 1.0);
        slab(f, w.metal, 0.0, sy, 0.0, SHOULDER_W, SHOULDER_H - 0.05, SHOULDER_D, None);
        slab(f, w.joint, 0.0, cy0 + 1.3, -0.95, 1.3, 0.22, 0.22, None);
        for [x, top] in PIPES {
            rod(f, w.joint, [x, cy0 + 1.4, -0.98], [x, top.min(ny - 0.05), -0.98], 0.09, 6, 0.09);
        }
    }
    {
        let f = &mut Sink { f: &mut out[part("head")], m: Map::Id };
        lathe(f, w.joint, 0.0, 0.0, &[[0.0, ny], [0.3, ny], [0.3, ny + 0.1], [0.0, ny + 0.1]], 8, 1.0, 1.0);
        let helm = [
            [0.0, ny + 0.1],
            [0.42, ny + 0.1],
            [HELM_R, ny + 0.26],
            [HELM_R, ny + 0.42],
            [0.42, ny + 0.52],
            [0.24, ny + 0.57],
            [0.0, HELM_TOP],
        ];
        lathe(f, w.metal, 0.0, 0.0, &helm, n, 1.0, 1.0);
        slab(f, w.joint, 0.0, ny + 0.17, 0.48, 0.62, 0.36, 0.08, None);
        for s in [-1.0, 1.0] {
            let (ex, ey, ez) = (s * EYE_X, ny + EYE_Y, 0.525);
            f.quad(
                eye_record_of(ending),
                [ex - EYE_W / 2.0, ey, ez],
                [ex + EYE_W / 2.0, ey, ez],
                [ex + EYE_W / 2.0, ey + EYE_H, ez],
                [ex - EYE_W / 2.0, ey + EYE_H, ez],
                [0.0, 0.0],
                [1.0, 0.0],
                [1.0, 1.0],
                [0.0, 1.0],
            );
        }
        for k in 0..CROWN_N {
            let g = ((k as f64 - (CROWN_N as f64 - 1.0) / 2.0) / CROWN_N as f64) * PI * 1.5 + PI;
            let out = [sin(g), 0.0, cos(g)];
            let odd = k % 2 == 1;
            let reach = CROWN_REACH * if odd { 0.55 } else { 1.0 };
            let tip_y = if odd { CROWN_Y + 0.12 } else { SD_REM_H };
            let base = [out[0] * CROWN_BASE, CROWN_Y, out[2] * CROWN_BASE];
            let tip = [out[0] * (CROWN_BASE + reach), tip_y, out[2] * (CROWN_BASE + reach)];
            rod(f, w.metal, base, tip, CROWN_W, 4, if odd { CROWN_W } else { 1e-5 });
        }
    }
    for s in [-1.0, 1.0] {
        let f = &mut Sink { f: &mut out[part(if s > 0.0 { "armR" } else { "armL" })], m: Map::Id };
        let x = s * ARM_X;
        let top = sy + SHOULDER_H;
        let bell = [
            [0.0, BELL_TOP],
            [0.36, BELL_TOP - 0.05],
            [0.5, 6.5],
            [0.57, 6.12],
            [BELL_R, BELL_MOUTH],
            [BELL_R - 0.06, BELL_MOUTH],
        ];
        lathe(f, w.metal, s * BELL_X, 0.0, &bell, n, 1.0, 1.0);
        lathe(
            f,
            w.joint,
            x,
            0.0,
            &[[0.0, top - 0.1], [0.3, top - 0.1], [0.32, ELBOW.y + 0.1], [0.0, ELBOW.y + 0.1]],
            8,
            1.0,
            1.0,
        );
        gear_x(f, w.joint, [x + s * ELBOW.out, ELBOW.y, 0.0], &ELBOW);
        if s < 0.0 {
            lathe(
                f,
                w.metal,
                x,
                0.0,
                &[[0.0, ELBOW.y], [0.3, ELBOW.y], [0.27, ARM_BOT + 0.62], [0.0, ARM_BOT + 0.62]],
                8,
                1.0,
                1.0,
            );
            let fist = &mut f.with(region("fist", 0.72, 0.62));
            slab(fist, w.tell, x, ARM_BOT, 0.04, ARM_W, 0.62, 0.72, None);
            for k in 0..4 {
                let y = ARM_BOT + 0.5 - k as f64 * 0.13;
                rod(fist, w.tell, [x - 0.27, y, 0.42], [x + 0.27, y, 0.42], 0.065, 6, 0.065);
            }
        } else {
            lathe(
                f,
                w.joint,
                x,
                0.0,
                &[[0.0, ELBOW.y], [0.22, ELBOW.y], [0.2, BLADE_ROOT], [0.0, BLADE_ROOT]],
                8,
                1.0,
                1.0,
            );
            let place = Map::Place {
                r: tell_region("blade"),
                lo: [x - 1.0, ARM_BOT, -1.0],
                hi: [x + 1.0, BLADE_ROOT, 1.0],
                along: 1,
            };
            let blade = &mut f.with(place);
            let shaft = [
                [-BLADE_W0 / 2.0, BLADE_ROOT],
                [BLADE_W0 / 2.0, BLADE_ROOT],
                [BLADE_W1 / 2.0, BLADE_SPADE],
                [-BLADE_W1 / 2.0, BLADE_SPADE],
            ];
            cut(blade, w.tell, x, &shaft, BLADE_D);
            let spade = [
                [0.0, BLADE_SPADE + 0.14],
                [BLADE_SPADE_W / 2.0, (BLADE_SPADE + ARM_BOT) / 2.0 + 0.05],
                [0.0, ARM_BOT],
                [-BLADE_SPADE_W / 2.0, (BLADE_SPADE + ARM_BOT) / 2.0 + 0.05],
            ];
            cut(blade, w.tell, x, &spade, BLADE_D);
        }
    }
}

/// buildRemnantModel: the Remnant (or an Echo in gold or silver), one mesh in its own frame.
pub fn build_remnant_model(metal: Metal, ending: Option<&str>) -> ModelMesh {
    let mut f = [Faces::new()];
    emit_remnant(metal, &mut f, &|_| 0, ending);
    pack_remnant_faces(&f[0])
}

/// buildRemnantParts: the body as its seven parts (SD_REMNANT_PARTS' order), each in the body's own frame.
pub fn build_remnant_parts(metal: Metal, ending: Option<&str>) -> Vec<ModelMesh> {
    let mut fs: Vec<Faces> = (0..SD_REMNANT_PARTS.len()).map(|_| Faces::new()).collect();
    emit_remnant(metal, &mut fs, &|i| i, ending);
    fs.iter().map(pack_remnant_faces).collect()
}

/// buildBackDialModel: the back-dial in `metal`: a toothed rim, the chapter ring behind, four spokes and a hub.
pub fn build_back_dial_model(metal: Metal) -> ModelMesh {
    let mut faces = Faces::new();
    let f = &mut Sink { f: &mut faces, m: Map::Id };
    let w = wear(metal);
    let n = DIAL_SEG as f64;
    let (z0, z1) = (DIAL_Z - DIAL_D / 2.0, DIAL_Z + DIAL_D / 2.0);
    let at = |a: f64, r: f64, z: f64| [sin(a) * r, DIAL_Y + cos(a) * r, z];
    for k in 0..DIAL_SEG {
        let kf = k as f64;
        let (a0, a1) = ((kf / n) * PI * 2.0, ((kf + 1.0) / n) * PI * 2.0);
        let rm = (DIAL_RING + DIAL_RIM) / 2.0;
        let rf = [sin((a0 + a1) / 2.0) * rm, DIAL_Y + cos((a0 + a1) / 2.0) * rm, DIAL_Z];
        let (u0, u1) = (kf / n, (kf + 1.0) / n);
        quad_uv(
            f,
            w.dial,
            at(a0, DIAL_RING, z0),
            at(a1, DIAL_RING, z0),
            at(a1, DIAL_RIM, z0),
            at(a0, DIAL_RIM, z0),
            [u0, 0.0],
            [u1, 0.0],
            [u1, 1.0],
            [u0, 1.0],
            rf,
        );
        plate(f, w.metal, at(a0, DIAL_RING, z1), at(a1, DIAL_RING, z1), at(a1, DIAL_RIM, z1), at(a0, DIAL_RIM, z1), rf);
        plate(
            f,
            w.metal,
            at(a0, DIAL_RING, z0),
            at(a1, DIAL_RING, z0),
            at(a1, DIAL_RING, z1),
            at(a0, DIAL_RING, z1),
            [0.0, DIAL_Y, DIAL_Z],
        );
    }
    let nt = (DIAL_TEETH * 2) as f64;
    for k in 0..DIAL_TEETH * 2 {
        let kf = k as f64;
        let (a0, a1) = ((kf / nt) * PI * 2.0, ((kf + 1.0) / nt) * PI * 2.0);
        let odd = k % 2 == 1;
        let r = if odd { DIAL_RIM } else { DIAL_R };
        let mid = (a0 + a1) / 2.0;
        let rf = [sin(mid) * (DIAL_RIM - 0.05), DIAL_Y + cos(mid) * (DIAL_RIM - 0.05), DIAL_Z];
        if r > DIAL_RIM {
            for z in [z0, z1] {
                let rec = if z == z1 { w.rim } else { w.metal };
                plate(f, rec, at(a0, DIAL_RIM, z), at(a1, DIAL_RIM, z), at(a1, r, z), at(a0, r, z), rf);
            }
        }
        plate(f, w.rim, at(a0, r, z0), at(a1, r, z0), at(a1, r, z1), at(a0, r, z1), rf);
        let r1 = if odd { DIAL_R } else { DIAL_RIM };
        let e = a1 + if odd { 0.02 } else { -0.02 };
        let flank = [sin(e) * (DIAL_RIM + 0.05), DIAL_Y + cos(e) * (DIAL_RIM + 0.05), DIAL_Z];
        plate(f, w.metal, at(a1, r, z0), at(a1, r1, z0), at(a1, r1, z1), at(a1, r, z1), flank);
    }
    for k in 0..4 {
        let a = PI / 4.0 + (k as f64 * PI) / 2.0;
        let (s, c) = (sin(a), cos(a));
        let hw = DIAL_SPOKE_W / 2.0;
        let p = |r: f64, e: f64, z: f64| [s * r + c * e, DIAL_Y + c * r - s * e, z];
        let rf = [s * (DIAL_RING / 2.0), DIAL_Y + c * (DIAL_RING / 2.0), DIAL_Z];
        let q =
            |z: f64| [p(DIAL_HUB, -hw, z), p(DIAL_RING + 0.02, -hw, z), p(DIAL_RING + 0.02, hw, z), p(DIAL_HUB, hw, z)];
        let (q0, q1) = (q(z0), q(z1));
        plate(f, w.metal, q0[0], q0[1], q0[2], q0[3], rf);
        plate(f, w.metal, q1[0], q1[1], q1[2], q1[3], rf);
        plate(f, w.metal, q0[0], q0[1], q1[1], q1[0], rf);
        plate(f, w.metal, q0[3], q0[2], q1[2], q1[3], rf);
    }
    rod(f, w.joint, [0.0, DIAL_Y, z1 + 0.02], [0.0, DIAL_Y, z0 - 0.08], DIAL_HUB, 10, DIAL_HUB);
    pack_remnant_faces(&faces)
}

/// buildDialHandModel: the dial's hand pointing at XII over its back face, both faces, on the cold hand's record.
pub fn build_dial_hand_model() -> ModelMesh {
    let mut faces = Faces::new();
    let f = &mut Sink { f: &mut faces, m: Map::Id };
    let rec = SD_REMNANT_HAND_COLD_RECORD;
    let z = DIAL_Z - DIAL_D / 2.0 - HAND_HZ;
    let y = DIAL_Y;
    let outline = [
        [0.0, y + HAND_LEN],
        [HAND_W * 1.6, y + HAND_LEN - 0.32],
        [HAND_W / 2.0, y + HAND_LEN - 0.3],
        [HAND_W / 2.0, y - HAND_TAIL + 0.12],
        [HAND_W * 1.2, y - HAND_TAIL],
        [-HAND_W * 1.2, y - HAND_TAIL],
        [-HAND_W / 2.0, y - HAND_TAIL + 0.12],
        [-HAND_W / 2.0, y + HAND_LEN - 0.3],
        [-HAND_W * 1.6, y + HAND_LEN - 0.32],
    ];
    let cz = [z - HAND_D / 2.0, z + HAND_D / 2.0];
    for k in 0..outline.len() {
        let (a, b) = (outline[k], outline[(k + 1) % outline.len()]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = js_hypot(&[dx, dy]);
        let l = if l == 0.0 { 1.0 } else { l };
        let inside = [(a[0] + b[0]) / 2.0 + (dy / l) * 0.01, (a[1] + b[1]) / 2.0 - (dx / l) * 0.01, z];
        facet(f, rec, [0.0, y, cz[0]], [a[0], a[1], cz[0]], [b[0], b[1], cz[0]], [0.0, y, z]);
        facet(f, rec, [0.0, y, cz[1]], [a[0], a[1], cz[1]], [b[0], b[1], cz[1]], [0.0, y, z]);
        plate(f, rec, [a[0], a[1], cz[0]], [b[0], b[1], cz[0]], [b[0], b[1], cz[1]], [a[0], a[1], cz[1]], inside);
    }
    pack_remnant_faces(&faces)
}

/// ribLampAt: lamp n's place, from the bottom up, each row the body's left then its right.
pub fn rib_lamp_at(n: usize) -> V3 {
    let p = rib_path(if n % 2 == 1 { 1.0 } else { -1.0 }, n / 2)[4];
    [p[0], p[1], p[2] + SD_RIB_LAMP_OUT]
}

/// buildRibLampsModel: eight faceted lamps; lamp n's faces sample cell n of the lamps' strip.
pub fn build_rib_lamps_model() -> ModelMesh {
    let mut faces = Faces::new();
    let r = SD_RIB_LAMP_R;
    let rec = SD_REMNANT_LAMP_RECORD[0];
    let (w, h) = (SD_LAMP_ART.0 as f64, SD_LAMP_ART.1 as f64);
    for n in 0..8 {
        let c = rib_lamp_at(n);
        let cell = &mut Sink { f: &mut faces, m: Map::Cell { n: n as f64, w, h } };
        let p = [[c[0] + r, c[1], c[2]], [c[0], c[1], c[2] + r], [c[0] - r, c[1], c[2]], [c[0], c[1], c[2] - r * 0.4]];
        let top = [c[0], c[1] + r * 1.3, c[2]];
        let bot = [c[0], c[1] - r * 1.3, c[2]];
        for k in 0..4 {
            facet(cell, rec, top, p[k], p[(k + 1) % 4], c);
            facet(cell, rec, bot, p[(k + 1) % 4], p[k], c);
        }
    }
    pack_remnant_faces(&faces)
}

/// buildTornHeartModel: the cage's faceted gem alone, about its own centre.
pub fn build_torn_heart_model(ending: Option<&str>) -> ModelMesh {
    let mut faces = Faces::new();
    let r = HEART_R;
    let prof = [[0.0, -r], [r, 0.1], [r * 0.68, 0.36], [0.0, 0.44]];
    lathe(&mut Sink { f: &mut faces, m: Map::Id }, heart_record_of(ending), 0.0, 0.0, &prof, 8, 1.0, 1.0);
    pack_remnant_faces(&faces)
}

/// SD_GEAR: the Volley's cog.
pub const SD_GEAR_R: f64 = 0.62;
pub const SD_GEAR_ROOT: f64 = 0.46;
pub const SD_GEAR_HUB: f64 = 0.16;
pub const SD_GEAR_TEETH: u32 = 9;
pub const SD_GEAR_D: f64 = 0.2;

/// buildGearModel: a gear of the Volley, its disc in the x-y plane, both sides of every face.
pub fn build_gear_model() -> ModelMesh {
    let mut f = Faces::new();
    let n = SD_GEAR_TEETH * 2;
    let (z0, z1) = (-SD_GEAR_D / 2.0, SD_GEAR_D / 2.0);
    let rec = SD_REALM_BRASS_RECORD;
    let mut both = |a: V3, b: V3, c: V3, d: V3| {
        f.quad(rec, a, b, c, d, [0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]);
        f.quad(rec, d, c, b, a, [0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]);
    };
    for i in 0..n {
        let (a0, a1) = ((i as f64 / n as f64) * PI * 2.0, ((i as f64 + 1.0) / n as f64) * PI * 2.0);
        let r = if i % 2 == 1 { SD_GEAR_ROOT } else { SD_GEAR_R };
        let p = |a: f64, rr: f64, z: f64| [cos(a) * rr, sin(a) * rr, z];
        both(p(a0, SD_GEAR_HUB, z1), p(a1, SD_GEAR_HUB, z1), p(a1, r, z1), p(a0, r, z1));
        both(p(a0, r, z0), p(a1, r, z0), p(a1, SD_GEAR_HUB, z0), p(a0, SD_GEAR_HUB, z0));
        both(p(a0, r, z0), p(a0, r, z1), p(a1, r, z1), p(a1, r, z0));
    }
    for i in 0..n {
        let a = ((i as f64 + 1.0) / n as f64) * PI * 2.0;
        let (r0, r1) = if i % 2 == 1 { (SD_GEAR_ROOT, SD_GEAR_R) } else { (SD_GEAR_R, SD_GEAR_ROOT) };
        let p = |rr: f64, z: f64| [cos(a) * rr, sin(a) * rr, z];
        both(p(r0, z0), p(r1, z0), p(r1, z1), p(r0, z1));
    }
    f.pack()
}

/// buildHeartModel: a Heart of the Reset, a shard of the heart's own light, its waist low.
pub fn build_heart_model(ending: Option<&str>) -> ModelMesh {
    let mut f = Faces::new();
    let rec = heart_record_of(ending);
    let (lo, wy, hi, r) = (0.0, SD_HEART_H * 0.35, SD_HEART_H, SD_HEART_R);
    let ring = [[r, wy, 0.0], [0.0, wy, r], [-r, wy, 0.0], [0.0, wy, -r]];
    let (top, bot) = ([0.0, hi, 0.0], [0.0, lo, 0.0]);
    for k in 0..4 {
        let (a, b) = (ring[k], ring[(k + 1) % 4]);
        f.tri(rec, top, b, a, [0.5, 1.0], [1.0, 0.0], [0.0, 0.0]);
        f.tri(rec, bot, a, b, [0.5, 0.0], [0.0, 1.0], [1.0, 1.0]);
    }
    f.pack()
}

/// remnantMatrix: a body stood at (x, y, z) in the dungeon's frame, facing `yw`, at `scale` (column-major, 32-bit).
pub fn remnant_matrix(x: f64, y: f64, z: f64, yw: f64, scale: f64) -> [f32; 16] {
    let (c, s) = (cos(yw) * scale, sin(yw) * scale);
    [c, 0.0, -s, 0.0, 0.0, scale, 0.0, 0.0, s, 0.0, c, 0.0, x, y, z, 1.0].map(|v| v as f32)
}
