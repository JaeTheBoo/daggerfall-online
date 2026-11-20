//! sdHall.js: the Orrery's hall made - where its parts stand and the meshes they are, in the realm's frame and drawn
//! in the dungeon's. The six stones (plinth, chamfered shaft, relief, dial, bezel, levers, cap, crown gear, banner),
//! their hands, the six lecterns, the dial's floor (numerals, rosette, bezel, sunk plates), the lit plates, the fray's
//! tabs, the Concord's band, the bridge of hard light and the first step, with the matrices that stand and move them.
//! The press boxes (beforeStone, handleBox, plaqueBox) and the edge's floors (SD_HALL_FLOORS) are rules: not here.
#![allow(clippy::needless_range_loop)] // the loops mirror the JS index for index

use super::hall_art::{
    atlas_uv, Cell, SD_HALL_ATLAS, SD_HALL_ATLAS_RECORD, SD_HALL_BAND_RECORD, SD_HALL_BRIDGE_RECORD,
    SD_HALL_EMBER_DIM_RECORD, SD_HALL_FLASH_RECORD, SD_HALL_GEM_RECORD, SD_HALL_GLOW_RECORD,
};
use super::sky_art::SD_HOUR_NUMERALS;
use super::{
    cross, realm_island, realm_to_dungeon, stone_bearings, stone_pos, sub, Faces, IslandOpts, Uv, SD_ISLAND_SIDES,
    SD_ORRERY, SD_REALM_ARCHIVE, SD_REALM_BRASS_RECORD, SD_REALM_FLOOR_RECORD, SD_REALM_ORIGIN, SD_STONE_COUNT, V3,
};
use crate::makers::js::{cos, sin, PI};
use crate::mesh::{js_hypot, ModelMesh, SubMeshDraw};

fn deg(d: f64) -> f64 {
    (d * PI) / 180.0
}

/// SD_STONE_SIZE: a stone's slab (across, through, tall).
pub const SD_STONE_W: f64 = 1.6;
pub const SD_STONE_D: f64 = 0.7;
pub const SD_STONE_H: f64 = 2.6;
/// SD_DIAL: the dial's centre height and radius.
pub const SD_DIAL_Y: f64 = 1.55;
pub const SD_DIAL_R: f64 = 0.5;
/// SD_HAND.
pub const SD_HAND_LEN: f64 = 0.42;
pub const SD_HAND_TAIL: f64 = 0.1;
pub const SD_HAND_W: f64 = 0.06;
pub const SD_HAND_HUB: f64 = 0.065;
pub const SD_HAND_OFF: f64 = 0.03;
/// SD_EMBLEM: the sign's centre height and half-size.
pub const SD_EMBLEM_Y: f64 = 2.34;
pub const SD_EMBLEM_HALF: f64 = 0.25;
/// SD_HANDLE.
pub const SD_HANDLE_Y: f64 = 1.2;
pub const SD_HANDLE_OUT: f64 = 0.14;
pub const SD_HANDLE_INSET: f64 = 0.14;
/// SD_PLAQUE: ring, size, post and bearings (degrees from +z).
pub const SD_PLAQUE_R: f64 = 16.4;
pub const SD_PLAQUE_W: f64 = 1.0;
pub const SD_PLAQUE_H: f64 = 0.7;
pub const SD_PLAQUE_POST: f64 = 0.95;
pub const SD_PLAQUE_BEARINGS: [f64; 6] = [200.0, 240.0, 300.0, 60.0, 120.0, 160.0];

/// SD_LIT_RING.
pub struct LitRing {
    pub r0: f64,
    pub r1: f64,
    pub half_hours: f64,
    pub y: f64,
    pub inset: f64,
    pub rise: f64,
    pub sunk: f64,
}
pub const SD_LIT_RING: LitRing = LitRing {
    r0: 0.5 * SD_ORRERY.r,
    r1: 0.56 * SD_ORRERY.r,
    half_hours: 0.84,
    y: 0.012,
    inset: 0.07,
    rise: 0.03,
    sunk: 0.007,
};
/// SD_FRAY_RING (its gap, deg(0.8), is not drawn).
pub const SD_FRAY_R0: f64 = SD_ORRERY.r - 0.75;
pub const SD_FRAY_R1: f64 = SD_ORRERY.r - 0.4;
pub const SD_FRAY_STEPS: usize = 48;
pub const SD_FRAY_Y: f64 = 0.012;
/// SD_FIRST_STEP and SD_BRIDGE.
pub const SD_FIRST_STEP: (f64, f64, f64) = (0.0, 72.0, 3.0);
pub const SD_BRIDGE_X: f64 = 0.0;
pub const SD_BRIDGE_Z0: f64 = SD_ORRERY.z + SD_ORRERY.r - 0.5;
pub const SD_BRIDGE_Z1: f64 = SD_FIRST_STEP.1 - SD_FIRST_STEP.2 + 0.5;
pub const SD_BRIDGE_HALF_W: f64 = 1.5;
pub const SD_BRIDGE_Y: f64 = 0.02;
pub const SD_LAW_MARGIN: f64 = 0.05;

/// SD_STONE_SHAPE.
mod shape {
    pub const PLINTH0: (f64, f64, f64) = (0.845, 0.395, 0.16); // r, o, y
    pub const PLINTH1: (f64, f64, f64) = (0.8, 0.35, 0.3);
    pub const SHAFT: (f64, f64, f64) = (0.77, 0.33, 0.06); // r, o, chamfer
    pub const RELIEF: f64 = 0.365;
    pub const DISC: f64 = 0.355;
    pub const LEVER: (f64, f64, f64) = (0.36, 0.47, 0.05); // base, front, half
    pub const ROD: (f64, f64) = (2.57, 0.375); // y, o
}
/// SD_BEZEL.
pub const SD_BEZEL_R0: f64 = 0.44;
pub const SD_BEZEL_R1: f64 = 0.52;
pub const SD_BEZEL_O0: f64 = 0.355;
pub const SD_BEZEL_O1: f64 = 0.378;
pub const SD_BEZEL_SIDES: usize = 16;
/// SD_CROWN_GEAR.
pub mod gear {
    pub const Y: f64 = 3.26;
    pub const TIP: f64 = 0.6;
    pub const ROOT: f64 = 0.5;
    pub const RIM: f64 = 0.4;
    pub const HUB: f64 = 0.1;
    pub const TEETH: usize = 12;
    pub const SPOKES: usize = 5;
    pub const T: f64 = 0.08;
    pub const RATIO: f64 = 2.0;
}
/// SD_BANNER.
pub mod banner {
    pub const W: f64 = 0.9;
    pub const TOP: f64 = 2.555;
    pub const BOTTOM: f64 = 0.36;
    pub const TAIL: f64 = 0.3;
    pub const O: f64 = 0.375;
    pub const AMP: f64 = 0.017;
    pub const AMP_WIND: f64 = 0.02;
    pub const COLS: usize = 6;
    pub const ROWS: usize = 10;
    pub const SWAY: f64 = 0.28;
    pub const WIND: f64 = 3.0;
}
/// SD_NUMERALS.
pub mod numerals {
    pub const R: f64 = 13.6;
    pub const H: f64 = 0.6;
    pub const UP: f64 = 0.035;
    pub const STROKE: f64 = 0.09;
    pub const LETTER: f64 = 0.44;
    pub const GAP: f64 = 0.07;
}
/// SD_ROSETTE.
mod rosette {
    pub const PETAL: f64 = 1.1;
    pub const PETAL_W: f64 = 0.42;
    pub const BOSS: f64 = 0.28;
    pub const RING0: f64 = 1.24;
    pub const RING1: f64 = 1.34;
    pub const UP: f64 = 0.025;
}
/// SD_INNER_BEZEL.
const INNER_BEZEL: (f64, f64, f64) = (10.15, 10.4, 0.03);
/// SD_FRAY_TAB.
pub const SD_FRAY_TAB_W: f64 = 1.2;
pub const SD_FRAY_TAB_LEN: f64 = SD_FRAY_R1 - SD_FRAY_R0;
pub const SD_FRAY_TAB_H: f64 = 0.35;
pub const SD_FRAY_TAB_T: f64 = 0.016;
/// SD_BAND.
pub const SD_BAND_R0: f64 = 1.45;
pub const SD_BAND_R1: f64 = SD_FRAY_R0 - 0.05;
pub const SD_BAND_HALF_W: f64 = 0.25;
pub const SD_BAND_Y: f64 = 0.04;
/// SD_BRIDGE_PLATES.
pub const SD_BRIDGE_PLATES_N: usize = 12;
pub const SD_BRIDGE_PLATES_GAP: f64 = 0.05;
pub const SD_BRIDGE_PLATES_T: f64 = 0.06;
/// SD_LIT_RECORD: the lit plates' soul-crystal.
pub const SD_LIT_RECORD: u32 = SD_HALL_GEM_RECORD + 5;

fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
const UP: V3 = [0.0, 1.0, 0.0];
fn t3(p: V3) -> V3 {
    realm_to_dungeon(p[0], p[1], p[2])
}

/// A stone's or plaque's frame: its foot `at` (realm), `n` the way its face looks, `r` the right of one facing it.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub at: V3,
    pub n: V3,
    pub r: V3,
}

impl Frame {
    /// frameAt's P: the dungeon's point `r` along R, `y` up and `o` along n from `at`.
    fn p(&self, r: f64, y: f64, o: f64) -> V3 {
        let (a, rr, n) = (self.at, self.r, self.n);
        realm_to_dungeon(a[0] + rr[0] * r + n[0] * o, y, a[2] + rr[2] * r + n[2] * o)
    }
}

/// stoneFrame.
pub fn stone_frame(i: usize) -> Frame {
    let b = stone_bearings()[i];
    let p = stone_pos()[i];
    let n = [-sin(b), 0.0, -cos(b)];
    Frame { at: [p[0], 0.0, p[1]], n, r: [-n[2], 0.0, n[0]] }
}

/// stonePoint: the point on a stone's face (realm) `right` across, `up` high, `out` before it.
pub fn stone_point(i: usize, right: f64, up: f64, out: f64) -> V3 {
    let Frame { at, n, r } = stone_frame(i);
    add(add(add(at, mul(n, SD_STONE_D / 2.0 + out)), mul(r, right)), [0.0, up, 0.0])
}

/// plaqueFrame.
pub fn plaque_frame(k: usize) -> Frame {
    let b = deg(SD_PLAQUE_BEARINGS[k]);
    let n = [-sin(b), 0.0, -cos(b)];
    Frame {
        at: [SD_ORRERY.x + SD_PLAQUE_R * sin(b), 0.0, SD_ORRERY.z + SD_PLAQUE_R * cos(b)],
        n,
        r: [-n[2], 0.0, n[0]],
    }
}

/// uprightQuad: a standing face, its corners (dungeon) bottom-left, top-left, top-right, bottom-right.
fn upright_quad(c: V3, r: V3, w: f64, h: f64) -> [V3; 4] {
    let bl = add(c, mul(r, -w / 2.0));
    let br = add(c, mul(r, w / 2.0));
    [t3(bl), t3(add(bl, mul(UP, h))), t3(add(br, mul(UP, h))), t3(br)]
}
const UPRIGHT_UV: [Uv; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]];
const TOP_UV: [Uv; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// boxQuads: a box's four sides and top (and its underside when `under`), wound out.
fn box_quads(c: V3, r: V3, n: V3, hw: f64, hd: f64, h: f64, under: bool) -> Vec<[V3; 4]> {
    let mut out = Vec::new();
    for (nn, a, half, across) in
        [(n, r, hd, hw), (mul(n, -1.0), mul(r, -1.0), hd, hw), (r, mul(n, -1.0), hw, hd), (mul(r, -1.0), n, hw, hd)]
    {
        out.push(upright_quad(add(c, mul(nn, half)), a, across * 2.0, h));
    }
    let top = add(c, [0.0, h, 0.0]);
    let p = |a: f64, b: f64| t3(add(add(top, mul(r, a * hw)), mul(n, b * hd)));
    out.push([p(-1.0, -1.0), p(1.0, -1.0), p(1.0, 1.0), p(-1.0, 1.0)]);
    if under {
        let q = |a: f64, b: f64| t3(add(add(c, mul(r, a * hw)), mul(n, b * hd)));
        out.push([q(-1.0, -1.0), q(-1.0, 1.0), q(1.0, 1.0), q(1.0, -1.0)]);
    }
    out
}

/// A hall quad or triangle: its record, corners (dungeon) and uvs.
pub type Poly = (u32, Vec<V3>, Vec<Uv>);

#[allow(clippy::too_many_arguments)]
fn facing(out: &mut Vec<Poly>, rec: u32, a: V3, b: V3, c: V3, d: V3, ua: Uv, ub: Uv, uc: Uv, ud: Uv, want: V3) {
    if dot(cross(sub(b, a), sub(c, a)), want) >= 0.0 {
        out.push((rec, vec![a, b, c, d], vec![ua, ub, uc, ud]));
    } else {
        out.push((rec, vec![d, c, b, a], vec![ud, uc, ub, ua]));
    }
}

fn facing4(out: &mut Vec<Poly>, rec: u32, p: [V3; 4], u: [Uv; 4], want: V3) {
    facing(out, rec, p[0], p[1], p[2], p[3], u[0], u[1], u[2], u[3], want);
}

#[allow(clippy::too_many_arguments)]
fn facing_tri(out: &mut Vec<Poly>, rec: u32, a: V3, b: V3, c: V3, ua: Uv, ub: Uv, uc: Uv, want: V3) {
    if dot(cross(sub(b, a), sub(c, a)), want) >= 0.0 {
        out.push((rec, vec![a, b, c], vec![ua, ub, uc]));
    } else {
        out.push((rec, vec![c, b, a], vec![uc, ub, ua]));
    }
}

fn frame_at(at: V3, r: V3, n: V3) -> Frame {
    Frame { at, n, r }
}

/// tile: a face's uvs, a texture every two metres.
fn tile(w: f64, h: f64) -> [Uv; 4] {
    [[0.0, 0.0], [0.0, h / 2.0], [w / 2.0, h / 2.0], [w / 2.0, 0.0]]
}

/// cellUv: an atlas cell's uvs from (s0, t0) to (s1, t1).
fn cell_uv(cell: Cell, s0: f64, t0: f64, s1: f64, t1: f64) -> [Uv; 4] {
    [atlas_uv(cell, s0, t0), atlas_uv(cell, s0, t1), atlas_uv(cell, s1, t1), atlas_uv(cell, s1, t0)]
}
fn cell_all(cell: Cell) -> [Uv; 4] {
    cell_uv(cell, 0.0, 0.0, 1.0, 1.0)
}

/// lbox's options: each face's uvs (the brass tile by default), faces skipped, its underside.
struct BoxOpts<'a> {
    uv: Option<&'a dyn Fn(char, f64, f64) -> [Uv; 4]>,
    skip: &'a str,
    under: bool,
}
const PLAIN: BoxOpts<'static> = BoxOpts { uv: None, skip: "", under: false };
const UNDER: BoxOpts<'static> = BoxOpts { uv: None, skip: "", under: true };

/// lbox: a box in frame F from (r0, y0, o0) to (r1, y1, o1), its faces out.
#[allow(clippy::too_many_arguments)]
fn lbox(out: &mut Vec<Poly>, f: &Frame, rec: u32, r0: f64, r1: f64, y0: f64, y1: f64, o0: f64, o1: f64, o: &BoxOpts) {
    let (r, n) = (f.r, f.n);
    let (nr, nn) = (mul(r, -1.0), mul(n, -1.0));
    let mut put = |key: char, p: [V3; 4], w: f64, h: f64, want: V3| {
        if !o.skip.contains(key) {
            let u = match o.uv {
                Some(uv) => uv(key, w, h),
                None => tile(w, h),
            };
            facing4(out, rec, p, u, want);
        }
    };
    let p = |a, b, c| f.p(a, b, c);
    put('f', [p(r0, y0, o1), p(r0, y1, o1), p(r1, y1, o1), p(r1, y0, o1)], r1 - r0, y1 - y0, n);
    put('k', [p(r1, y0, o0), p(r1, y1, o0), p(r0, y1, o0), p(r0, y0, o0)], r1 - r0, y1 - y0, nn);
    put('r', [p(r1, y0, o1), p(r1, y1, o1), p(r1, y1, o0), p(r1, y0, o0)], o1 - o0, y1 - y0, r);
    put('l', [p(r0, y0, o0), p(r0, y1, o0), p(r0, y1, o1), p(r0, y0, o1)], o1 - o0, y1 - y0, nr);
    put('t', [p(r0, y1, o0), p(r0, y1, o1), p(r1, y1, o1), p(r1, y1, o0)], r1 - r0, o1 - o0, UP);
    if o.under {
        put('u', [p(r0, y0, o0), p(r1, y0, o0), p(r1, y0, o1), p(r0, y0, o1)], r1 - r0, o1 - o0, mul(UP, -1.0));
    }
}

/// faceRing: a ring of `sides` in a face's plane about (0, cy), radii a to b, standing from o0 to o1.
#[allow(clippy::too_many_arguments)]
fn face_ring(out: &mut Vec<Poly>, f: &Frame, rec: u32, cy: f64, a: f64, b: f64, o0: f64, o1: f64, sides: usize) {
    let at = |rad: f64, th: f64, o: f64| f.p(rad * sin(th), cy + rad * cos(th), o);
    let c = f.p(0.0, cy, o1);
    for k in 0..sides {
        let kf = k as f64;
        let t0 = (kf / sides as f64) * PI * 2.0;
        let t1 = ((kf + 1.0) / sides as f64) * PI * 2.0;
        let (u0, u1) = (kf / 4.0, (kf + 1.0) / 4.0);
        facing4(
            out,
            rec,
            [at(a, t0, o1), at(b, t0, o1), at(b, t1, o1), at(a, t1, o1)],
            [[u0, 0.0], [u0, 0.06], [u1, 0.06], [u1, 0.0]],
            f.n,
        );
        let mid = at(b, (t0 + t1) / 2.0, o1);
        facing4(
            out,
            rec,
            [at(b, t0, o0), at(b, t0, o1), at(b, t1, o1), at(b, t1, o0)],
            [[u0, 0.0], [u0, 0.02], [u1, 0.02], [u1, 0.0]],
            sub(mid, c),
        );
        facing4(
            out,
            rec,
            [at(a, t0, o0), at(a, t0, o1), at(a, t1, o1), at(a, t1, o0)],
            [[u0, 0.0], [u0, 0.02], [u1, 0.02], [u1, 0.0]],
            sub(c, at(a, (t0 + t1) / 2.0, o1)),
        );
    }
}

/// stoneQuads: stone `i`'s own visual (plinth, shaft, relief, dial, levers, cradle, rod).
pub fn stone_quads(i: usize) -> Vec<Poly> {
    let mut out = Vec::new();
    let f = stone_frame(i);
    let (r, n) = (f.r, f.n);
    let a = &SD_HALL_ATLAS;
    let rec = SD_HALL_ATLAS_RECORD;
    let brass = SD_REALM_BRASS_RECORD;
    let (p0r, p0o, p0y) = shape::PLINTH0;
    let (p1r, p1o, p1y) = shape::PLINTH1;
    let uv0 = |face: char, _: f64, _: f64| {
        if face == 't' {
            cell_uv(a.plinth, 0.0, 0.4, 1.0, 0.45)
        } else {
            cell_uv(a.plinth, 0.0, 0.0, if face == 'r' || face == 'l' { 0.47 } else { 1.0 }, 0.5)
        }
    };
    lbox(&mut out, &f, rec, -p0r, p0r, 0.0, p0y, -p0o, p0o, &BoxOpts { uv: Some(&uv0), skip: "", under: false });
    let uv1 = |face: char, _: f64, _: f64| {
        if face == 't' {
            cell_uv(a.plinth, 0.0, 0.9, 1.0, 0.95)
        } else {
            cell_uv(a.plinth, 0.0, 0.5, if face == 'r' || face == 'l' { 0.44 } else { 1.0 }, 1.0)
        }
    };
    lbox(&mut out, &f, rec, -p1r, p1r, p0y, p1y, -p1o, p1o, &BoxOpts { uv: Some(&uv1), skip: "", under: false });
    // the shaft: an octagon in plan
    let (w, d, c) = shape::SHAFT;
    let (y0, y1) = (p1y, SD_STONE_H);
    let ring = [
        [-(w - c), d],
        [w - c, d],
        [w, d - c],
        [w, -(d - c)],
        [w - c, -d],
        [-(w - c), -d],
        [-w, -(d - c)],
        [-w, d - c],
    ];
    let mut along = 0.0;
    for k in 0..8 {
        let [ra, oa] = ring[k];
        let [rb, ob] = ring[(k + 1) % 8];
        let len = js_hypot(&[rb - ra, ob - oa]);
        let s0 = (along % 1.6) / 1.6;
        let s1 = (s0 + len / 1.6).min(1.0);
        along += len;
        let mid = [(ra + rb) / 2.0, (oa + ob) / 2.0];
        let want = add(mul(r, mid[0]), mul(n, mid[1]));
        let u = cell_uv(a.stone, s0, 0.0, s1, 1.0);
        facing4(&mut out, rec, [f.p(ra, y0, oa), f.p(ra, y1, oa), f.p(rb, y1, ob), f.p(rb, y0, ob)], u, want);
    }
    // the relief
    let (ey, eh) = (SD_EMBLEM_Y, SD_EMBLEM_HALF);
    lbox(
        &mut out,
        &f,
        brass,
        -eh,
        eh,
        ey - eh,
        ey + eh,
        d,
        shape::RELIEF,
        &BoxOpts { uv: None, skip: "fk", under: true },
    );
    let em = |_: char, _: f64, _: f64| cell_all(a.emblem[i]);
    lbox(
        &mut out,
        &f,
        rec,
        -eh,
        eh,
        ey - eh,
        ey + eh,
        d,
        shape::RELIEF,
        &BoxOpts { uv: Some(&em), skip: "krltu", under: false },
    );
    // the dial
    let (dy, dr) = (SD_DIAL_Y, SD_DIAL_R);
    let cd = f.p(0.0, dy, shape::DISC);
    for k in 0..16 {
        let kf = k as f64;
        let t0 = (kf / 16.0) * PI * 2.0;
        let t1 = ((kf + 1.0) / 16.0) * PI * 2.0;
        let pa = f.p(dr * sin(t0), dy + dr * cos(t0), shape::DISC);
        let pb = f.p(dr * sin(t1), dy + dr * cos(t1), shape::DISC);
        let uv = |t: f64| atlas_uv(a.dial, 0.5 + 0.5 * sin(t), 0.5 + 0.5 * cos(t));
        facing_tri(&mut out, rec, cd, pa, pb, atlas_uv(a.dial, 0.5, 0.5), uv(t0), uv(t1), n);
        let a0 = f.p(dr * sin(t0), dy + dr * cos(t0), d);
        let b0 = f.p(dr * sin(t1), dy + dr * cos(t1), d);
        facing4(
            &mut out,
            brass,
            [a0, pa, pb, b0],
            [[kf / 4.0, 0.0], [kf / 4.0, 0.02], [(kf + 1.0) / 4.0, 0.02], [(kf + 1.0) / 4.0, 0.0]],
            sub(pa, f.p(0.0, dy, shape::DISC)),
        );
    }
    // the levers
    let (lbase, lfront, lhalf) = shape::LEVER;
    for side in [1.0, -1.0] {
        let x = side * (SD_STONE_W / 2.0 - SD_HANDLE_INSET);
        let hy = SD_HANDLE_Y;
        lbox(
            &mut out,
            &f,
            brass,
            x - 0.06,
            x + 0.06,
            hy - 0.11,
            hy + 0.11,
            d,
            lbase,
            &BoxOpts { uv: None, skip: "k", under: true },
        );
        lbox(
            &mut out,
            &f,
            brass,
            x - lhalf,
            x + lhalf,
            hy - 0.085,
            hy + 0.085,
            lbase,
            lfront,
            &BoxOpts { uv: None, skip: "kf", under: true },
        );
        let hu = |_: char, _: f64, _: f64| {
            if side > 0.0 {
                cell_all(a.handle)
            } else {
                cell_uv(a.handle, 1.0, 0.0, 0.0, 1.0)
            }
        };
        lbox(
            &mut out,
            &f,
            rec,
            x - lhalf,
            x + lhalf,
            hy - 0.085,
            hy + 0.085,
            lbase,
            lfront,
            &BoxOpts { uv: Some(&hu), skip: "krltu", under: false },
        );
    }
    // the crown's cradle
    let top = SD_STONE_H + 0.12;
    for o in [0.05, -0.09] {
        lbox(&mut out, &f, brass, -0.05, 0.05, top, gear::Y + 0.08, o, o + 0.04, &PLAIN);
    }
    lbox(&mut out, &f, brass, -0.035, 0.035, gear::Y - 0.035, gear::Y + 0.035, -0.115, 0.115, &UNDER);
    // the banner's rod
    let (rody, rodo) = shape::ROD;
    lbox(
        &mut out,
        &f,
        brass,
        -banner::W / 2.0 - 0.05,
        banner::W / 2.0 + 0.05,
        rody - 0.015,
        rody + 0.015,
        -rodo - 0.01,
        -rodo + 0.01,
        &UNDER,
    );
    out
}

/// lecternQuads: plaque `k`'s lectern and its open ledger.
pub fn lectern_quads(k: usize) -> Vec<Poly> {
    let mut out = Vec::new();
    let pf = plaque_frame(k);
    let f = frame_at(pf.at, pf.r, pf.n);
    let (r, n) = (pf.r, pf.n);
    let post = SD_PLAQUE_POST;
    let brass = SD_REALM_BRASS_RECORD;
    lbox(&mut out, &f, brass, -0.11, 0.11, 0.0, 0.05, -0.11, 0.11, &PLAIN);
    for s in 0..8 {
        let sf = s as f64;
        let a0 = ((sf + 0.5) / 8.0) * PI * 2.0;
        let a1 = ((sf + 1.5) / 8.0) * PI * 2.0;
        let rr = 0.055;
        let pa = [rr * sin(a0), rr * cos(a0)];
        let pb = [rr * sin(a1), rr * cos(a1)];
        facing4(
            &mut out,
            brass,
            [
                f.p(pa[0], 0.05, pa[1]),
                f.p(pa[0], post - 0.05, pa[1]),
                f.p(pb[0], post - 0.05, pb[1]),
                f.p(pb[0], 0.05, pb[1]),
            ],
            [[sf / 8.0, 0.0], [sf / 8.0, 0.4], [(sf + 1.0) / 8.0, 0.4], [(sf + 1.0) / 8.0, 0.0]],
            add(mul(r, pa[0] + pb[0]), mul(n, pa[1] + pb[1])),
        );
    }
    lbox(&mut out, &f, brass, -0.08, 0.08, post - 0.07, post, -0.08, 0.08, &UNDER);
    lbox(&mut out, &f, brass, -0.52, 0.52, post - 0.02, post + 0.02, 0.06, 0.115, &UNDER);
    lbox(&mut out, &f, brass, -0.5, 0.5, post, post + SD_PLAQUE_H, 0.055, 0.075, &UNDER);
    let (y0, y1) = (post + 0.02, post + SD_PLAQUE_H - 0.02);
    let cell = SD_HALL_ATLAS.ledger[k];
    let left = cell_uv(cell, 0.0, 0.0, 0.5, 1.0);
    let right = cell_uv(cell, 0.5, 0.0, 1.0, 1.0);
    facing4(
        &mut out,
        SD_HALL_ATLAS_RECORD,
        [f.p(-0.48, y0, 0.105), f.p(-0.48, y1, 0.105), f.p(0.0, y1, 0.085), f.p(0.0, y0, 0.085)],
        left,
        n,
    );
    facing4(
        &mut out,
        SD_HALL_ATLAS_RECORD,
        [f.p(0.0, y0, 0.085), f.p(0.0, y1, 0.085), f.p(0.48, y1, 0.105), f.p(0.48, y0, 0.105)],
        right,
        n,
    );
    out
}

/// floorAt: the hall's floor frame at bearing `b` (o out from the hub, r across to the right).
fn floor_at(b: f64) -> Frame {
    let d = [sin(b), 0.0, cos(b)];
    frame_at([SD_ORRERY.x, 0.0, SD_ORRERY.z], [d[2], 0.0, -d[0]], d)
}

/// stroke: a raised stroke of a floor glyph from (x0, y0) to (x1, y1), `w` wide, `up` proud.
#[allow(clippy::too_many_arguments)]
fn stroke(out: &mut Vec<Poly>, f: &Frame, rec: u32, x0: f64, y0: f64, x1: f64, y1: f64, w: f64, up: f64) {
    let (dx, dy) = (x1 - x0, y1 - y0);
    let l = js_hypot(&[dx, dy]);
    let l = if l == 0.0 { 1.0 } else { l };
    let (nx, ny) = ((-dy / l) * (w / 2.0), (dx / l) * (w / 2.0));
    let c = [[x0 - nx, y0 - ny], [x1 - nx, y1 - ny], [x1 + nx, y1 + ny], [x0 + nx, y0 + ny]];
    let t = |p: [f64; 2], y: f64| f.p(p[0], y, p[1]);
    facing4(
        out,
        rec,
        [t(c[0], up), t(c[1], up), t(c[2], up), t(c[3], up)],
        [[0.0, 0.0], [0.0, l / 2.0], [w / 2.0, l / 2.0], [w / 2.0, 0.0]],
        UP,
    );
    let mid = t([(x0 + x1) / 2.0, (y0 + y1) / 2.0], 0.0);
    for s in 0..4 {
        let (a, b) = (c[s], c[(s + 1) % 4]);
        facing4(
            out,
            rec,
            [t(a, 0.0), t(a, up), t(b, up), t(b, 0.0)],
            [[0.0, 0.0], [0.0, 0.02], [0.2, 0.02], [0.2, 0.0]],
            sub(t([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], 0.0), mid),
        );
    }
}

/// numeralStrokes: a Roman numeral's strokes, `h` tall, centred: [x0, y0, x1, y1] each.
pub fn numeral_strokes(s: &str, h: f64) -> Vec<[f64; 4]> {
    let half = (numerals::LETTER / 2.0) * 0.78;
    let widths: Vec<f64> = s.chars().map(|ch| if ch == 'I' { numerals::STROKE } else { numerals::LETTER }).collect();
    let n = s.chars().count();
    let mut x = -(widths.iter().fold(0.0, |a, b| a + b) + numerals::GAP * (n as f64 - 1.0)) / 2.0;
    let mut out = Vec::new();
    for (k, ch) in s.chars().enumerate() {
        let cx = x + widths[k] / 2.0;
        match ch {
            'I' => out.push([cx, 0.0, cx, h]),
            'V' => out.extend([[cx - half, h, cx, 0.0], [cx + half, h, cx, 0.0]]),
            _ => out.extend([[cx - half, 0.0, cx + half, h], [cx + half, 0.0, cx - half, h]]),
        }
        x += widths[k] + numerals::GAP;
    }
    out
}

/// dialFloorQuads: the dial's floor - numerals, rosette, bezels and the six sunk plates.
pub fn dial_floor_quads() -> Vec<Poly> {
    let mut out = Vec::new();
    let brass = SD_REALM_BRASS_RECORD;
    use numerals as nu;
    for h in 0..12 {
        let f = floor_at((h as f64 / 12.0) * PI * 2.0);
        for [x0, y0, x1, y1] in numeral_strokes(SD_HOUR_NUMERALS[h], nu::H) {
            stroke(&mut out, &f, brass, x0, nu::R - nu::H / 2.0 + y0, x1, nu::R - nu::H / 2.0 + y1, nu::STROKE, nu::UP);
        }
    }
    let f0 = floor_at(0.0);
    for k in 0..8 {
        let a = (k as f64 / 8.0) * PI * 2.0;
        let pt = |rad: f64, da: f64| [rad * sin(a + da), rad * cos(a + da)];
        let kite = [pt(0.24, 0.0), pt(rosette::PETAL_W, -0.24), pt(rosette::PETAL, 0.0), pt(rosette::PETAL_W, 0.24)];
        let t = |p: [f64; 2], y: f64| f0.p(p[0], y, p[1]);
        let up = rosette::UP;
        facing4(
            &mut out,
            brass,
            [t(kite[0], up), t(kite[1], up), t(kite[2], up), t(kite[3], up)],
            [[0.0, 0.0], [0.2, 0.0], [0.4, 0.4], [0.0, 0.2]],
            UP,
        );
        for s in 0..4 {
            let (p, q) = (kite[s], kite[(s + 1) % 4]);
            facing4(
                &mut out,
                brass,
                [t(p, 0.0), t(p, up), t(q, up), t(q, 0.0)],
                [[0.0, 0.0], [0.0, 0.02], [0.2, 0.02], [0.2, 0.0]],
                sub(t([(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0], 0.0), t([0.5 * sin(a), 0.5 * cos(a)], 0.0)),
            );
        }
    }
    floor_ring(&mut out, brass, 0.0, rosette::BOSS, rosette::UP + 0.02, 16);
    floor_ring(&mut out, brass, rosette::RING0, rosette::RING1, 0.02, 48);
    floor_ring(&mut out, brass, INNER_BEZEL.0, INNER_BEZEL.1, INNER_BEZEL.2, 96);
    for k in 0..6 {
        segment_plate(&mut out, SD_HALL_ATLAS_RECORD, k, SD_LIT_RING.sunk, false, Some(cell_all(SD_HALL_ATLAS.bronze)));
    }
    out
}

fn hub_at(rad: f64, t: f64, y: f64) -> V3 {
    realm_to_dungeon(SD_ORRERY.x + rad * sin(t), y, SD_ORRERY.z + rad * cos(t))
}

/// floorRing: a raised ring on the floor about the hub, radii a to b (a disc from 0), `up` proud.
fn floor_ring(out: &mut Vec<Poly>, rec: u32, a: f64, b: f64, up: f64, steps: usize) {
    let c = realm_to_dungeon(SD_ORRERY.x, 0.0, SD_ORRERY.z);
    let sf = steps as f64;
    for k in 0..steps {
        let kf = k as f64;
        let (t0, t1) = ((kf / sf) * PI * 2.0, ((kf + 1.0) / sf) * PI * 2.0);
        let (u0, u1) = ((kf / sf) * 4.0, ((kf + 1.0) / sf) * 4.0);
        if a > 0.0 {
            facing4(
                out,
                rec,
                [hub_at(a, t0, up), hub_at(b, t0, up), hub_at(b, t1, up), hub_at(a, t1, up)],
                [[u0, 0.0], [u0, 0.1], [u1, 0.1], [u1, 0.0]],
                UP,
            );
        } else {
            facing_tri(
                out,
                rec,
                hub_at(0.0, 0.0, up),
                hub_at(b, t0, up),
                hub_at(b, t1, up),
                [u0, 0.0],
                [u0, 0.1],
                [u1, 0.1],
                UP,
            );
        }
        facing4(
            out,
            rec,
            [hub_at(b, t0, 0.0), hub_at(b, t0, up), hub_at(b, t1, up), hub_at(b, t1, 0.0)],
            [[u0, 0.0], [u0, 0.02], [u1, 0.02], [u1, 0.0]],
            sub(hub_at(b, (t0 + t1) / 2.0, 0.0), c),
        );
        if a > 0.0 {
            facing4(
                out,
                rec,
                [hub_at(a, t0, 0.0), hub_at(a, t0, up), hub_at(a, t1, up), hub_at(a, t1, 0.0)],
                [[u0, 0.0], [u0, 0.02], [u1, 0.02], [u1, 0.0]],
                sub(c, hub_at(a, (t0 + t1) / 2.0, 0.0)),
            );
        }
    }
}

/// segmentPlate: segment `k`'s plate inside its outline, its top `y` high, its sides when `sides`.
fn segment_plate(out: &mut Vec<Poly>, rec: u32, k: usize, y: f64, sides: bool, uv: Option<[Uv; 4]>) {
    let l = &SD_LIT_RING;
    let mid = deg((2.0 * k as f64 + 1.0) * 30.0);
    let half = deg(l.half_hours * 30.0);
    let (a, b) = (l.r0 + l.inset, l.r1 - l.inset);
    let (b0, b1) = (mid - half + l.inset / a, mid + half - l.inset / a);
    let c = hub_at(0.0, 0.0, 0.0);
    let side = [[0.0, 0.0], [0.0, 0.02], [0.2, 0.02], [0.2, 0.0]];
    for s in 0..8 {
        let sf = s as f64;
        let t0 = b0 + ((b1 - b0) * sf) / 8.0;
        let t1 = b0 + ((b1 - b0) * (sf + 1.0)) / 8.0;
        let u = uv.unwrap_or([[sf / 8.0, 0.0], [sf / 8.0, 0.5], [(sf + 1.0) / 8.0, 0.5], [(sf + 1.0) / 8.0, 0.0]]);
        facing4(out, rec, [hub_at(a, t0, y), hub_at(b, t0, y), hub_at(b, t1, y), hub_at(a, t1, y)], u, UP);
        if !sides {
            continue;
        }
        facing4(
            out,
            rec,
            [hub_at(b, t0, 0.0), hub_at(b, t0, y), hub_at(b, t1, y), hub_at(b, t1, 0.0)],
            side,
            sub(hub_at(b, (t0 + t1) / 2.0, 0.0), c),
        );
        facing4(
            out,
            rec,
            [hub_at(a, t0, 0.0), hub_at(a, t0, y), hub_at(a, t1, y), hub_at(a, t1, 0.0)],
            side,
            sub(c, hub_at(a, (t0 + t1) / 2.0, 0.0)),
        );
    }
    if !sides {
        return;
    }
    for (t, way) in [(b0, -1.0), (b1, 1.0)] {
        facing4(
            out,
            rec,
            [hub_at(a, t, 0.0), hub_at(a, t, y), hub_at(b, t, y), hub_at(b, t, 0.0)],
            side,
            [way * cos(t), 0.0, -way * sin(t)],
        );
    }
}

/// emit: quads and triangles into a faces() build.
fn emit(f: &mut Faces, polys: &[Poly]) {
    for (rec, p, u) in polys {
        if p.len() == 3 {
            f.tri(*rec, p[0], p[1], p[2], u[0], u[1], u[2]);
        } else {
            f.quad(*rec, p[0], p[1], p[2], p[3], u[0], u[1], u[2], u[3]);
        }
    }
}

fn faces_of(polys: &[Poly]) -> ModelMesh {
    let mut f = Faces::new();
    emit(&mut f, polys);
    f.pack()
}

/// stoneInto: stone `i`'s standing parts, its cap and its notch.
fn stone_into(f: &mut Faces, i: usize) {
    let r = stone_frame(i).r;
    emit(f, &stone_quads(i));
    let (rec, quads) = &stone_solids(i)[1];
    for q in quads {
        let (a, b, d, e) = (q[0], q[1], q[2], q[3]);
        let uv = if a[1] == b[1] && b[1] == d[1] { TOP_UV } else { UPRIGHT_UV };
        f.quad(*rec, a, b, d, e, uv[0], uv[1], uv[2], uv[3]);
    }
    let tip = stone_point(i, 0.0, SD_DIAL_Y + SD_BEZEL_R0 - 0.01, SD_BEZEL_O1 - SD_STONE_D / 2.0 + 0.007);
    f.tri(
        SD_REALM_BRASS_RECORD,
        t3(tip),
        t3(add(add(tip, [0.0, 0.12, 0.0]), mul(r, -0.07))),
        t3(add(add(tip, [0.0, 0.12, 0.0]), mul(r, 0.07))),
        [0.5, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
    );
}

/// buildHallModel: the six stones, the six lecterns, the dial's floor and the first step, one mesh.
pub fn build_hall_model() -> ModelMesh {
    let mut f = Faces::new();
    for i in 0..SD_STONE_COUNT {
        stone_into(&mut f, i);
    }
    for k in 0..SD_PLAQUE_BEARINGS.len() {
        emit(&mut f, &lectern_quads(k));
    }
    emit(&mut f, &dial_floor_quads());
    let (x, z, r) = SD_FIRST_STEP;
    realm_island(&mut f, x, z, r, SD_REALM_FLOOR_RECORD, &IslandOpts::default());
    f.pack()
}

/// buildStoneModel: stone `i` alone.
pub fn build_stone_model(i: usize) -> ModelMesh {
    let mut f = Faces::new();
    stone_into(&mut f, i);
    f.pack()
}

fn plaque_face_foot(k: usize) -> V3 {
    let Frame { at, n, .. } = plaque_frame(k);
    add(at, add(mul(n, 0.09), [0.0, SD_PLAQUE_POST, 0.0]))
}

/// stoneSolids: stone `i`'s slab, brass cap and two handles, each (record, quads).
pub fn stone_solids(i: usize) -> Vec<(u32, Vec<[V3; 4]>)> {
    let Frame { at, n, r } = stone_frame(i);
    let (w, d, h) = (SD_STONE_W, SD_STONE_D, SD_STONE_H);
    let handles: Vec<[V3; 4]> = [-1.0, 1.0]
        .iter()
        .flat_map(|&side| box_quads(handle_foot(i, side), r, n, 0.06, SD_HANDLE_OUT / 2.0, 0.22, false))
        .collect();
    vec![
        (SD_HALL_ATLAS_RECORD, box_quads(at, r, n, w / 2.0, d / 2.0, h, false)),
        (SD_REALM_BRASS_RECORD, box_quads(add(at, [0.0, h, 0.0]), r, n, w / 2.0 + 0.05, d / 2.0 + 0.05, 0.12, true)),
        (SD_REALM_BRASS_RECORD, handles),
    ]
}

/// hallSolidTris: every stone's slab, cap and handles and every plaque's post and tablet, as triangles (f32).
pub fn hall_solid_tris() -> Vec<f32> {
    let mut out: Vec<f64> = Vec::new();
    let mut tri2 = |q: &[V3; 4]| {
        for v in [q[0], q[1], q[2], q[0], q[2], q[3]] {
            out.extend_from_slice(&v);
        }
    };
    for i in 0..SD_STONE_COUNT {
        for (_, quads) in stone_solids(i) {
            quads.iter().for_each(&mut tri2);
        }
    }
    for k in 0..SD_PLAQUE_BEARINGS.len() {
        let Frame { at, n, r } = plaque_frame(k);
        box_quads(at, r, n, 0.07, 0.07, SD_PLAQUE_POST, false).iter().for_each(&mut tri2);
        tri2(&upright_quad(plaque_face_foot(k), r, SD_PLAQUE_W, SD_PLAQUE_H));
    }
    out.iter().map(|&x| x as f32).collect()
}

/// handleFoot: a handle's foot (realm), `side` 1 the right (forward), -1 the left (back).
pub fn handle_foot(i: usize, side: f64) -> V3 {
    stone_point(i, side * (SD_STONE_W / 2.0 - SD_HANDLE_INSET), SD_HANDLE_Y - 0.11, SD_HANDLE_OUT / 2.0)
}

/// dialCentre: a dial's centre, the dungeon's frame.
pub fn dial_centre(i: usize) -> V3 {
    t3(stone_point(i, 0.0, SD_DIAL_Y, 0.0))
}

/// buildHandModel: a hand in its own frame, a spade from its hub along +y, every triangle facing +z.
pub fn build_hand_model() -> ModelMesh {
    let mut f = Faces::new();
    let (len, tail, w, hub) = (SD_HAND_LEN, SD_HAND_TAIL, SD_HAND_W, SD_HAND_HUB);
    let rec = SD_HALL_GLOW_RECORD.brass;
    let tr = |f: &mut Faces, a: V3, b: V3, c: V3| f.tri(rec, a, b, c, [0.5, 0.5], [1.0, 0.5], [1.0, 1.0]);
    let q = |f: &mut Faces, a: V3, b: V3, c: V3, d: V3| {
        tr(f, a, b, c);
        tr(f, a, c, d);
    };
    let s = w * 0.2;
    q(&mut f, [-s, -tail * 0.4, 0.0], [s, -tail * 0.4, 0.0], [s * 0.7, len * 0.62, 0.0], [-s * 0.7, len * 0.62, 0.0]);
    let head = [
        [0.0, len],
        [w * 0.62, len * 0.74],
        [w * 0.95, len * 0.66],
        [w * 0.62, len * 0.6],
        [0.0, len * 0.64],
        [-w * 0.62, len * 0.6],
        [-w * 0.95, len * 0.66],
        [-w * 0.62, len * 0.74],
    ];
    let c = [0.0, len * 0.7, 0.0];
    for k in 0..head.len() {
        let (a, b) = (head[k], head[(k + 1) % head.len()]);
        tr(&mut f, c, [b[0], b[1], 0.0], [a[0], a[1], 0.0]);
    }
    for k in 0..8 {
        let kf = k as f64;
        let (a0, a1) = ((kf / 8.0) * PI * 2.0, ((kf + 1.0) / 8.0) * PI * 2.0);
        let (cy, r0, r1) = (-tail * 0.7, w * 0.25, w * 0.55);
        let p = |r: f64, a: f64| [sin(a) * r, cy + cos(a) * r, 0.0];
        q(&mut f, p(r0, a0), p(r0, a1), p(r1, a1), p(r1, a0));
    }
    for k in 0..8 {
        let kf = k as f64;
        let (a0, a1) = ((kf / 8.0) * PI * 2.0, ((kf + 1.0) / 8.0) * PI * 2.0);
        f.tri(
            rec,
            [0.0, 0.0, 0.002],
            [cos(a0) * hub, sin(a0) * hub, 0.002],
            [cos(a1) * hub, sin(a1) * hub, 0.002],
            [0.5, 0.5],
            [1.0, 0.5],
            [1.0, 1.0],
        );
    }
    // every triangle faces +z: wind any that does not (its positions swapped, its normals turned; uvs kept)
    let g = f.by_rec.get_mut(&rec).expect("the hand's record");
    for k in (0..g.p.len()).step_by(9) {
        if g.n[k + 2] >= 0.0 {
            continue;
        }
        for j in 0..3 {
            g.p.swap(k + 3 + j, k + 6 + j);
        }
        for j in 0..9 {
            g.n[k + j] = -g.n[k + j];
        }
    }
    f.pack()
}

/// The hand's pivot on stone `i` (dungeon), HAND_AT.
fn hand_at(i: usize) -> V3 {
    t3(stone_point(i, 0.0, SD_DIAL_Y, SD_HAND_OFF))
}

/// The crown gear's centre on stone `i` (dungeon), GEAR_AT.
fn gear_at(i: usize) -> V3 {
    let p = stone_pos()[i];
    realm_to_dungeon(p[0], gear::Y, p[1])
}

fn turn_matrix(n: V3, y: V3, o: V3) -> [f32; 16] {
    let x = [y[1] * n[2] - y[2] * n[1], y[2] * n[0] - y[0] * n[2], y[0] * n[1] - y[1] * n[0]];
    [x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, n[0], n[1], n[2], 0.0, o[0], o[1], o[2], 1.0].map(|v| v as f32)
}

/// handMatrix: the hand's place on stone `i` at `hour` (column-major, dungeon), turned clockwise as one facing it sees.
pub fn hand_matrix(i: usize, hour: f64) -> [f32; 16] {
    let Frame { n, r, .. } = stone_frame(i);
    let t = ((hour % 12.0) / 12.0) * PI * 2.0;
    let (c, s) = (cos(t), sin(t));
    let y = [r[0] * s + UP[0] * c, r[1] * s + UP[1] * c, r[2] * s + UP[2] * c];
    turn_matrix(n, y, hand_at(i))
}

/// buildBezelModel: stone `i`'s bezel, a ring of sixteen about the dial.
pub fn build_bezel_model(i: usize) -> ModelMesh {
    let mut out = Vec::new();
    face_ring(
        &mut out,
        &stone_frame(i),
        SD_REALM_BRASS_RECORD,
        SD_DIAL_Y,
        SD_BEZEL_R0,
        SD_BEZEL_R1,
        SD_BEZEL_O0,
        SD_BEZEL_O1,
        SD_BEZEL_SIDES,
    );
    faces_of(&out)
}

/// buildCrownGearModel: the crown gear in its own frame (face +z, axle the z axis).
pub fn build_crown_gear_model() -> ModelMesh {
    use gear as g;
    let mut out = Vec::new();
    let rec = SD_REALM_BRASS_RECORD;
    let (z0, z1) = (-g::T / 2.0, g::T / 2.0);
    let (zz, nz) = ([0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
    let p = |r: f64, a: f64, z: f64| [r * sin(a), r * cos(a), z];
    type Pt<'a> = &'a dyn Fn(f64) -> V3;
    let both = |out: &mut Vec<Poly>, a: Pt, b: Pt, c: Pt, d: Pt, u: [Uv; 4]| {
        facing4(out, rec, [a(z1), b(z1), c(z1), d(z1)], u, zz);
        facing4(out, rec, [a(z0), b(z0), c(z0), d(z0)], u, nz);
    };
    let side = |out: &mut Vec<Poly>, pp: Pt, qq: Pt, want: V3| {
        facing4(out, rec, [pp(z0), pp(z1), qq(z1), qq(z0)], [[0.0, 0.0], [0.0, 0.04], [0.1, 0.04], [0.1, 0.0]], want)
    };
    let u05 = [[0.0, 0.0], [0.0, 0.05], [0.05, 0.05], [0.05, 0.0]];
    let pitch = (PI * 2.0) / g::TEETH as f64;
    let (rh, th, steps) = (pitch * 0.24, pitch * 0.15, 2usize);
    for k in 0..g::TEETH {
        let a = k as f64 * pitch;
        both(
            &mut out,
            &|z| p(g::ROOT, a - rh, z),
            &|z| p(g::TIP, a - th, z),
            &|z| p(g::TIP, a + th, z),
            &|z| p(g::ROOT, a + rh, z),
            u05,
        );
        side(&mut out, &|z| p(g::ROOT, a - rh, z), &|z| p(g::TIP, a - th, z), p(1.0, a - pitch / 4.0, 0.0));
        side(&mut out, &|z| p(g::TIP, a - th, z), &|z| p(g::TIP, a + th, z), p(1.0, a, 0.0));
        side(&mut out, &|z| p(g::TIP, a + th, z), &|z| p(g::ROOT, a + rh, z), p(1.0, a + pitch / 4.0, 0.0));
        for s in 0..steps {
            let sf = s as f64;
            let b0 = a + rh + ((pitch - 2.0 * rh) * sf) / steps as f64;
            let b1 = a + rh + ((pitch - 2.0 * rh) * (sf + 1.0)) / steps as f64;
            both(
                &mut out,
                &|z| p(g::RIM, b0, z),
                &|z| p(g::ROOT, b0, z),
                &|z| p(g::ROOT, b1, z),
                &|z| p(g::RIM, b1, z),
                u05,
            );
            side(&mut out, &|z| p(g::ROOT, b0, z), &|z| p(g::ROOT, b1, z), p(1.0, (b0 + b1) / 2.0, 0.0));
        }
        for s in 0..2 {
            let sf = s as f64;
            let b0 = a - rh + (rh * 2.0 * sf) / 2.0;
            let b1 = a - rh + (rh * 2.0 * (sf + 1.0)) / 2.0;
            both(
                &mut out,
                &|z| p(g::RIM, b0, z),
                &|z| p(g::ROOT, b0, z),
                &|z| p(g::ROOT, b1, z),
                &|z| p(g::RIM, b1, z),
                u05,
            );
        }
    }
    let ring = 32;
    for s in 0..ring {
        let sf = s as f64;
        let b0 = (sf / ring as f64) * PI * 2.0;
        let b1 = ((sf + 1.0) / ring as f64) * PI * 2.0;
        side(&mut out, &|z| p(g::RIM, b1, z), &|z| p(g::RIM, b0, z), p(-1.0, (b0 + b1) / 2.0, 0.0));
    }
    for s in 0..12 {
        let sf = s as f64;
        let b0 = (sf / 12.0) * PI * 2.0;
        let b1 = ((sf + 1.0) / 12.0) * PI * 2.0;
        let (zt, zb) = (z1 + 0.01, z0 - 0.01);
        facing_tri(
            &mut out,
            rec,
            [0.0, 0.0, zt],
            p(g::HUB, b0, zt),
            p(g::HUB, b1, zt),
            [0.0, 0.0],
            [0.05, 0.0],
            [0.05, 0.05],
            zz,
        );
        facing_tri(
            &mut out,
            rec,
            [0.0, 0.0, zb],
            p(g::HUB, b0, zb),
            p(g::HUB, b1, zb),
            [0.0, 0.0],
            [0.05, 0.0],
            [0.05, 0.05],
            nz,
        );
        facing4(
            &mut out,
            rec,
            [p(g::HUB, b0, zb), p(g::HUB, b0, zt), p(g::HUB, b1, zt), p(g::HUB, b1, zb)],
            [[0.0, 0.0], [0.0, 0.04], [0.05, 0.04], [0.05, 0.0]],
            p(1.0, (b0 + b1) / 2.0, 0.0),
        );
    }
    for k in 0..g::SPOKES {
        let a = (k as f64 / g::SPOKES as f64) * PI * 2.0;
        let w = 0.035;
        let d = [sin(a), cos(a)];
        let nx = [d[1] * w, -d[0] * w];
        let sp = |r: f64, sgn: f64| move |z: f64| [d[0] * r + nx[0] * sgn, d[1] * r + nx[1] * sgn, z];
        both(
            &mut out,
            &sp(g::HUB * 0.9, -1.0),
            &sp(g::RIM + 0.01, -1.0),
            &sp(g::RIM + 0.01, 1.0),
            &sp(g::HUB * 0.9, 1.0),
            [[0.0, 0.0], [0.0, 0.15], [0.02, 0.15], [0.02, 0.0]],
        );
        side(&mut out, &sp(g::HUB * 0.9, 1.0), &sp(g::RIM + 0.01, 1.0), [nx[0], nx[1], 0.0]);
        side(&mut out, &sp(g::RIM + 0.01, -1.0), &sp(g::HUB * 0.9, -1.0), [-nx[0], -nx[1], 0.0]);
    }
    faces_of(&out)
}

/// crownGearMatrix: the crown gear on stone `i` while its hand shows `hour`, turned `ratio` times against it.
pub fn crown_gear_matrix(i: usize, hour: f64) -> [f32; 16] {
    let Frame { n, r, .. } = stone_frame(i);
    let t = -gear::RATIO * ((hour % 12.0) / 12.0) * PI * 2.0;
    let (c, s) = (cos(t), sin(t));
    turn_matrix(n, [r[0] * s, c, r[2] * s], gear_at(i))
}

/// BV: a banner side's vertices.
const BV: usize = (banner::COLS + 1) * (banner::ROWS + 1);
/// SD_BANNER_VERTS: every banner's vertices, both sides.
pub const SD_BANNER_VERTS: usize = SD_STONE_COUNT * 2 * BV;
const BANNER_PHASE: [f64; 6] = [0.4, 2.1, 3.7, 1.3, 5.0, 2.8];

/// bannerPose: every banner's positions and normals (dungeon) `age` seconds into the Concord's wind (< 0: at rest),
/// into `pos` and `nrm` (SD_BANNER_VERTS x 3 each, 32-bit as the JS's Float32Arrays).
pub fn banner_pose(age: f64, pos: &mut [f32], nrm: &mut [f32]) {
    use banner as bn;
    let (c_n, rw) = (bn::COLS, bn::ROWS);
    let o = SD_REALM_ORIGIN;
    let w = if age >= 0.0 { age.min(bn::WIND) } else { 0.0 };
    let e = sin((PI * w) / bn::WIND);
    let amp = bn::AMP_WIND.min(bn::AMP + (bn::AMP_WIND - bn::AMP) * e);
    for i in 0..SD_STONE_COUNT {
        let Frame { at, n, r } = stone_frame(i);
        let base = i * 2 * BV;
        let phase = BANNER_PHASE[i] + 9.0 * w;
        for j in 0..=rw {
            for c in 0..=c_n {
                let s = c as f64 / c_n as f64;
                let t = j as f64 / rw as f64;
                let hang = (t * 5.0).min(1.0);
                let bottom = bn::BOTTOM + bn::TAIL * (1.0 - (2.0 * s - 1.0).abs());
                let rr = bn::W / 2.0 - bn::W * s + (bn::SWAY * t * t + 0.04 * hang * sin(14.0 * w + 6.0 * t)) * e;
                let y = bn::TOP - t * (bn::TOP - bottom);
                let oo = -bn::O + amp * hang * sin(PI * 2.0 * 1.1 * s + 3.4 * t + phase);
                let v = j * (c_n + 1) + c;
                let (q, qb) = ((base + v) * 3, (base + BV + v) * 3);
                let px = (o[0] + at[0] + r[0] * rr + n[0] * oo) as f32;
                let py = (o[1] + y) as f32;
                let pz = (o[2] + at[2] + r[2] * rr + n[2] * oo) as f32;
                pos[q..q + 3].copy_from_slice(&[px, py, pz]);
                pos[qb..qb + 3].copy_from_slice(&[px, py, pz]);
            }
        }
        for j in 0..=rw {
            for c in 0..=c_n {
                let row = base + j * (c_n + 1);
                let cl = if c > 0 { c - 1 } else { 0 };
                let cr = if c < c_n { c + 1 } else { c_n };
                let ju = (if j > 0 { j - 1 } else { 0 }) as i64 - j as i64;
                let jd = (if j < rw { j + 1 } else { rw }) as i64 - j as i64;
                let a = (row + cr) * 3;
                let b = (row + cl) * 3;
                let u = ((row as i64 + jd * (c_n as i64 + 1) + c as i64) * 3) as usize;
                let d = ((row as i64 + ju * (c_n as i64 + 1) + c as i64) * 3) as usize;
                let g = |k: usize| pos[k] as f64;
                let (sx, sy, sz) = (g(a) - g(b), g(a + 1) - g(b + 1), g(a + 2) - g(b + 2));
                let (tx, ty, tz) = (g(u) - g(d), g(u + 1) - g(d + 1), g(u + 2) - g(d + 2));
                let (mut nx, mut ny, mut nz) = (sy * tz - sz * ty, sz * tx - sx * tz, sx * ty - sy * tx);
                let l = (nx * nx + ny * ny + nz * nz).sqrt();
                let l = if l == 0.0 { 1.0 } else { l };
                nx /= l;
                ny /= l;
                nz /= l;
                if nx * n[0] + nz * n[2] > 0.0 {
                    nx = -nx;
                    ny = -ny;
                    nz = -nz;
                }
                let q = (row + c) * 3;
                let qb = q + BV * 3;
                nrm[q..q + 3].copy_from_slice(&[nx as f32, ny as f32, nz as f32]);
                nrm[qb..qb + 3].copy_from_slice(&[-nx as f32, -ny as f32, -nz as f32]);
            }
        }
    }
}

/// buildBannerModel: the banners frozen mid-ripple, indexed, one sub-mesh.
pub fn build_banner_model() -> ModelMesh {
    let (c_n, rw) = (banner::COLS, banner::ROWS);
    let mut positions = vec![0f32; SD_BANNER_VERTS * 3];
    let mut normals = vec![0f32; SD_BANNER_VERTS * 3];
    let mut uvs = vec![0f32; SD_BANNER_VERTS * 2];
    let mut idx: Vec<u32> = Vec::new();
    banner_pose(-1.0, &mut positions, &mut normals);
    for i in 0..SD_STONE_COUNT {
        let base = i * 2 * BV;
        let cell = SD_HALL_ATLAS.banner[i];
        for j in 0..=rw {
            for c in 0..=c_n {
                let v = j * (c_n + 1) + c;
                let (cf, jf) = (c as f64 / c_n as f64, j as f64 / rw as f64);
                let [u0, v0] = atlas_uv(cell, cf, 1.0 - jf);
                let [u1, _] = atlas_uv(cell, 1.0 - cf, 1.0 - jf);
                uvs[(base + v) * 2..(base + v) * 2 + 2].copy_from_slice(&[u0 as f32, v0 as f32]);
                uvs[(base + BV + v) * 2..(base + BV + v) * 2 + 2].copy_from_slice(&[u1 as f32, v0 as f32]);
            }
        }
        for j in 0..rw {
            for c in 0..c_n {
                let a = (base + j * (c_n + 1) + c) as u32;
                let (b, cc, d) = (a + 1, a + c_n as u32 + 2, a + c_n as u32 + 1);
                let bv = BV as u32;
                idx.extend([a, b, cc, a, cc, d]);
                idx.extend([a + bv, cc + bv, b + bv, a + bv, d + bv, cc + bv]);
            }
        }
    }
    let n = idx.len() as u32;
    ModelMesh {
        positions,
        normals,
        uvs,
        indices: idx,
        draws: vec![SubMeshDraw {
            archive: SD_REALM_ARCHIVE,
            record: SD_HALL_ATLAS_RECORD,
            start_index: 0,
            index_count: n,
        }],
    }
}

/// buildLitModel: the dial's light for `n` stones true - the first `n` plates risen, alight in `rec`; None for none.
pub fn build_lit_model(n: f64, rec: u32) -> Option<ModelMesh> {
    if n.is_nan() || n <= 0.0 {
        return None;
    }
    let mut out = Vec::new();
    let mut k = 0usize;
    while (k as f64) < n.min(SD_STONE_COUNT as f64) {
        segment_plate(&mut out, rec, k, SD_LIT_RING.rise, true, None);
        k += 1;
    }
    Some(faces_of(&out))
}

/// frayTabBearing: tab `k` of `count`'s bearing.
pub fn fray_tab_bearing(k: usize, count: usize) -> f64 {
    ((k as f64 + 0.5) / count as f64) * PI * 2.0
}

/// buildFrayModel: the fray after `fray` turns of a Hollow's `count`; `blaze` every tab up, white. None when nothing shows.
pub fn build_fray_model(fray: f64, count: usize, blaze: bool) -> Option<ModelMesh> {
    let up = if blaze { count } else { fray.floor().clamp(0.0, count as f64) as usize };
    let warn = !blaze && up + 8 >= count;
    if up == 0 && !warn {
        return None;
    }
    let mut out = Vec::new();
    let h1 = SD_FRAY_R1;
    let hw = SD_FRAY_TAB_W / 2.0;
    for k in 0..count {
        let f = floor_at(fray_tab_bearing(k, count));
        if k < up {
            let rec = if blaze { SD_HALL_FLASH_RECORD } else { SD_HALL_GLOW_RECORD.fray };
            lbox(&mut out, &f, rec, -hw, hw, SD_FRAY_Y, SD_FRAY_Y + SD_FRAY_TAB_H, h1 - SD_FRAY_TAB_T, h1, &PLAIN);
        } else {
            let rec = if warn { SD_HALL_EMBER_DIM_RECORD } else { SD_REALM_BRASS_RECORD };
            lbox(&mut out, &f, rec, -hw, hw, 0.004, SD_FRAY_Y, h1 - SD_FRAY_TAB_LEN, h1, &PLAIN);
        }
    }
    Some(faces_of(&out))
}

/// buildBandModel: the Concord's band, hub to rim along +z.
pub fn build_band_model() -> ModelMesh {
    let mut out = Vec::new();
    let f = floor_at(0.0);
    let uv = |face: char, _: f64, _: f64| {
        if face == 't' {
            [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]
        } else {
            [[0.0, 0.0], [0.0, 0.02], [1.0, 0.02], [1.0, 0.0]]
        }
    };
    let o = BoxOpts { uv: Some(&uv), skip: "k", under: false };
    lbox(
        &mut out,
        &f,
        SD_HALL_BAND_RECORD,
        -SD_BAND_HALF_W,
        SD_BAND_HALF_W,
        0.0,
        SD_BAND_Y,
        SD_BAND_R0,
        SD_BAND_R1,
        &o,
    );
    faces_of(&out)
}

/// bandMatrix: the band `k` (0..1) of the way run out, stretched along its length from the hub.
pub fn band_matrix(k: f64) -> [f32; 16] {
    let band_z0 = realm_to_dungeon(0.0, 0.0, SD_ORRERY.z + SD_BAND_R0)[2];
    let q = 1.0 - k.clamp(0.0, 1.0);
    let e = (1.0 - q * q).max(1e-3);
    let mut out = [0f32; 16];
    out[0] = 1.0;
    out[5] = 1.0;
    out[10] = e as f32;
    out[14] = ((1.0 - e) * band_z0) as f32;
    out[15] = 1.0;
    out
}

/// bridgePlateSpan: plate `j`'s near and far z (realm).
pub fn bridge_plate_span(j: usize) -> [f64; 2] {
    let len = (SD_BRIDGE_Z1 - SD_BRIDGE_Z0) / SD_BRIDGE_PLATES_N as f64;
    let jf = j as f64;
    [SD_BRIDGE_Z0 + jf * len + SD_BRIDGE_PLATES_GAP / 2.0, SD_BRIDGE_Z0 + (jf + 1.0) * len - SD_BRIDGE_PLATES_GAP / 2.0]
}

fn bridge_plate(out: &mut Vec<Poly>, j: usize) {
    let (hw, y, t) = (SD_BRIDGE_HALF_W, SD_BRIDGE_Y, SD_BRIDGE_PLATES_T);
    let [za, zb] = bridge_plate_span(j);
    let f = frame_at([SD_BRIDGE_X, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let jf = j as f64;
    let (v0, v1) = ((jf * 16.0 + 0.5) / 192.0, (jf * 16.0 + 15.5) / 192.0);
    let (u0, u1) = (0.5 / 64.0, 63.5 / 64.0);
    let uv = |face: char, _: f64, _: f64| {
        if face == 't' {
            [[u0, v0], [u0, v1], [u1, v1], [u1, v0]]
        } else {
            [[u0, v0], [u0, v0], [u1, v0], [u1, v0]]
        }
    };
    lbox(out, &f, SD_HALL_BRIDGE_RECORD, -hw, hw, y - t, y, za, zb, &BoxOpts { uv: Some(&uv), skip: "", under: false });
}

/// buildBridgeModel: the bridge's twelve plates, laid.
pub fn build_bridge_model() -> ModelMesh {
    let mut out = Vec::new();
    for j in 0..SD_BRIDGE_PLATES_N {
        bridge_plate(&mut out, j);
    }
    faces_of(&out)
}

/// buildBridgePlateModel: plate `j` alone.
pub fn build_bridge_plate_model(j: usize) -> ModelMesh {
    let mut out = Vec::new();
    bridge_plate(&mut out, j);
    faces_of(&out)
}

/// plateMatrix: plate `j` `k` (0..1) of its flip, standing on its near edge's hinge then laid.
pub fn plate_matrix(j: usize, k: f64) -> [f32; 16] {
    let q = 1.0 - k.clamp(0.0, 1.0);
    let e = 1.0 - libm::pow(q, 3.0);
    let th = (1.0 - e) * (PI / 2.0);
    let (c, s) = (cos(th), sin(th));
    let yh = SD_REALM_ORIGIN[1] + SD_BRIDGE_Y;
    let zh = realm_to_dungeon(0.0, 0.0, bridge_plate_span(j)[0])[2];
    let mut out = [0f32; 16];
    out[0] = 1.0;
    out[5] = c as f32;
    out[6] = -s as f32;
    out[9] = s as f32;
    out[10] = c as f32;
    out[15] = 1.0;
    out[13] = (yh - c * yh - s * zh) as f32;
    out[14] = (zh + s * yh - c * zh) as f32;
    out
}

/// hallFloorTris: the bridge's band and the first step's disc, as triangles (dungeon, f32).
pub fn hall_floor_tris() -> Vec<f32> {
    let mut out: Vec<f64> = Vec::new();
    let (x, z0, z1, hw) = (SD_BRIDGE_X, SD_BRIDGE_Z0, SD_BRIDGE_Z1, SD_BRIDGE_HALF_W);
    let a = realm_to_dungeon(x - hw, 0.0, z0);
    let b = realm_to_dungeon(x - hw, 0.0, z1);
    let c = realm_to_dungeon(x + hw, 0.0, z1);
    let e = realm_to_dungeon(x + hw, 0.0, z0);
    for v in [a, b, c, a, c, e] {
        out.extend_from_slice(&v);
    }
    let (cx, cz, r) = SD_FIRST_STEP;
    let sides = SD_ISLAND_SIDES as f64;
    for k in 0..SD_ISLAND_SIDES {
        let kf = k as f64;
        let (a0, a1) = ((kf / sides) * PI * 2.0, ((kf + 1.0) / sides) * PI * 2.0);
        for v in [
            realm_to_dungeon(cx, 0.0, cz),
            realm_to_dungeon(cx + cos(a1) * r, 0.0, cz + sin(a1) * r),
            realm_to_dungeon(cx + cos(a0) * r, 0.0, cz + sin(a0) * r),
        ] {
            out.extend_from_slice(&v);
        }
    }
    out.iter().map(|&v| v as f32).collect()
}
