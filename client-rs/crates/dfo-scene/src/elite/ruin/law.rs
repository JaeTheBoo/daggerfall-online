//! THE HALL'S LAW, AS THE RUIN READS IT (src/world/eliteGates/egRuin.js ruinLaw): its floors, the room it keeps clear and its ways. Nothing here
//! is the law itself: these are the shapes the ruin keeps its pieces out of.

use super::spec::{isle_disc, tube_band, wall_band, wall_foot, Spec};
use super::{clamp, hypot, RUIN, SD_REALM_ORIGIN};

/// How far under a piece that falls the ruin keeps clear (m).
const FALL_DEEP: f64 = 120.0;

/// A floor: a disc ('d'), band ('b'), lane ('l') or ramp ('r'), its plan box `b` [x0, z0, x1, z1] and its top.
#[derive(Clone, Debug, Default)]
pub struct Floor {
    pub t: char,
    pub i: usize,
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub y: f64,
    pub b: [f64; 4],
    pub top: f64,
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub ax: f64,
    pub az: f64,
    pub bx: f64,
    pub bz: f64,
    pub ux: f64,
    pub uz: f64,
    pub len: f64,
    pub hw: f64,
    pub y0: f64,
    pub y1: f64,
}

/// A magma chamber's sea.
#[derive(Clone, Copy, Debug)]
pub struct Magma {
    pub x: f64,
    pub z: f64,
    pub r: f64,
    pub y: f64,
}

/// ruinLaw's answer: `boxes` and `air` [x0, y0, z0, x1, y1, z1]; `rings` [cx, cz, r0, r1, y0, y1]; `ways` [x, z, hw].
#[derive(Clone, Debug, Default)]
pub struct Law {
    pub floors: Vec<Floor>,
    pub boxes: Vec<[f64; 6]>,
    pub air: Vec<[f64; 6]>,
    pub rings: Vec<[f64; 6]>,
    pub ways: Vec<[f64; 3]>,
    pub magma: Option<Magma>,
}

fn mn(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else {
        b
    }
}
fn mx(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else {
        b
    }
}

/// ruinLaw: hall `spec`'s floors, boxes, air, rings, ways and magma. `niches` the niche boxes (src/world/eliteGates/egHall.js egNicheBoxes'
/// `b`, the dungeon's frame).
pub fn ruin_law(spec: &Spec, niches: &[[f64; 6]]) -> Law {
    let mut l = Law::default();
    for (i, d) in spec.discs.iter().enumerate() {
        let y = d.y.unwrap_or(0.0);
        l.floors.push(Floor {
            t: 'd',
            i,
            x: d.x,
            z: d.z,
            r: d.r,
            y,
            b: [d.x - d.r, d.z - d.r, d.x + d.r, d.z + d.r],
            top: y,
            ..Floor::default()
        });
    }
    for bd in &spec.bands {
        let y = bd.y.unwrap_or(0.0);
        l.floors.push(Floor {
            t: 'b',
            x0: bd.x - bd.half_w,
            x1: bd.x + bd.half_w,
            z0: bd.z0,
            z1: bd.z1,
            y,
            b: [bd.x - bd.half_w, bd.z0, bd.x + bd.half_w, bd.z1],
            top: y,
            ..Floor::default()
        });
    }
    for ln in &spec.lanes {
        let (dx, dz) = (ln.bx - ln.ax, ln.bz - ln.az);
        let len = or1(hypot(&[dx, dz]));
        let y = ln.y.unwrap_or(0.0);
        l.floors.push(Floor {
            t: 'l',
            ax: ln.ax,
            az: ln.az,
            bx: ln.bx,
            bz: ln.bz,
            ux: dx / len,
            uz: dz / len,
            len,
            hw: ln.hw,
            y,
            b: [mn(ln.ax, ln.bx) - ln.hw, mn(ln.az, ln.bz) - ln.hw, mx(ln.ax, ln.bx) + ln.hw, mx(ln.az, ln.bz) + ln.hw],
            top: y,
            ..Floor::default()
        });
    }
    for q in &spec.ramps {
        let (dx, dz) = (q.bx - q.ax, q.bz - q.az);
        let len = or1(hypot(&[dx, dz]));
        l.floors.push(Floor {
            t: 'r',
            ax: q.ax,
            az: q.az,
            ux: dx / len,
            uz: dz / len,
            len,
            hw: q.hw,
            y0: q.y0,
            y1: q.y1,
            b: [mn(q.ax, q.bx) - q.hw, mn(q.az, q.bz) - q.hw, mx(q.ax, q.bx) + q.hw, mx(q.az, q.bz) + q.hw],
            top: mn(q.y0, q.y1),
            ..Floor::default()
        });
    }
    for q in &spec.caves {
        let yb = q.y_b.unwrap_or(q.y);
        let (y_lo, y_hi) = (mn(q.y, yb), mx(q.y, yb));
        let open = super::spec::truthy(&q.open);
        let out = if open { 1.4 } else { 0.6 };
        l.boxes.push([
            q.x - q.half_w - out,
            if open { y_lo - 0.9 } else { y_lo - wall_foot(q) },
            q.z0,
            q.x + q.half_w + out,
            y_hi + q.height + if q.kit.as_deref() == Some("gloam") { 10.0 } else { 1.2 },
            q.z1,
        ]);
        l.ways.push([q.x, q.z0, q.half_w + 0.6]);
        l.ways.push([q.x, q.z1, q.half_w + 0.6]);
    }
    let (ox, oz) = (SD_REALM_ORIGIN[0] + spec.x0, SD_REALM_ORIGIN[2]);
    for b in niches {
        l.boxes.push([b[0] - ox - 0.1, b[1] - 0.1, b[2] - oz - 0.1, b[3] - ox + 0.1, b[4] + 0.3, b[5] - oz + 0.1]);
    }
    for q in &spec.heroes {
        let b = &q.bx;
        l.boxes.push([b[0] - 0.5, b[1] - 0.5, b[2] - 0.5, b[3] + 0.5, b[4] + 0.5, b[5] + 0.5]);
    }
    for s in &spec.steps {
        let hw = s.w / 2.0 + s.amp.unwrap_or(0.0);
        l.boxes.push([
            s.x - hw - 0.3,
            s.y - 1.5,
            s.z - s.d / 2.0 - 0.3,
            s.x + hw + 0.3,
            s.y + 3.0,
            s.z + s.d / 2.0 + 0.3,
        ]);
        let (g, a) = (s.gap.unwrap_or(0.0), s.after.unwrap_or(0.0));
        let hd = s.hd.unwrap_or(0.0);
        if hd == 1.0 || hd == 3.0 {
            let (lo, hi) = if hd == 1.0 { (g, a) } else { (a, g) };
            l.air.push([
                s.x - s.w / 2.0 - lo - 0.3,
                s.y - 4.0,
                s.z - s.d / 2.0 - 0.3,
                s.x + s.w / 2.0 + hi + 0.3,
                s.y + 4.0,
                s.z + s.d / 2.0 + 0.3,
            ]);
        } else {
            l.air.push([
                s.x - hw - 0.3,
                s.y - 4.0,
                s.z - s.d / 2.0 - (if hd == 2.0 { a } else { g }) - 0.3,
                s.x + hw + 0.3,
                s.y + 4.0,
                s.z + s.d / 2.0 + (if hd == 2.0 { g } else { a }) + 0.3,
            ]);
        }
        l.ways.push([s.x, s.z - s.d / 2.0, hw]);
        l.ways.push([s.x, s.z + s.d / 2.0, hw]);
        // `s.after > 0` is false for a step without one, and `!s.hd` true for none
        if s.road.unwrap_or(0.0) == 0.0 && s.after.is_some_and(|v| v > 0.0) && (hd == 0.0 || hd.is_nan()) {
            l.ways.push([s.x, s.z + s.d / 2.0 + a, s.w / 2.0]);
        }
    }
    for v in &spec.vents {
        l.boxes.push([v.x - v.half_w, 0.05, v.z - v.d / 2.0, v.x + v.half_w, 8.0, v.z + v.d / 2.0]);
    }
    for ln in &spec.lanes {
        l.ways.push([ln.ax, ln.az, ln.hw]);
        l.ways.push([ln.bx, ln.bz, ln.hw]);
    }
    for bd in &spec.bands {
        l.ways.push([bd.x, bd.z0, bd.half_w]);
        l.ways.push([bd.x, bd.z1, bd.half_w]);
    }
    for q in &spec.ramps {
        l.ways.push([q.ax, q.az, q.hw]);
        l.ways.push([q.bx, q.bz, q.hw]);
    }
    for d in &spec.deco {
        let y = d.y.unwrap_or(0.0);
        match d.t.as_str() {
            "wall" => {
                l.rings.push([d.x, d.z, d.r - 0.4, d.r + 1.3, y - 0.6, y + d.h + 2.0]);
                l.ways.push([d.x, d.z - d.r, 0.2 * d.r]);
                l.ways.push([d.x, d.z + d.r, 0.2 * d.r]);
            }
            "tiers" => {
                l.rings.push([d.x, d.z, d.r - 0.4, d.r + 3.9, y - 0.6, y + d.h * 0.5 + 1.0]);
                l.ways.push([d.x, d.z - d.r, 0.2 * d.r]);
                l.ways.push([d.x, d.z + d.r, 0.2 * d.r]);
            }
            "hall" => {
                for sg in [-1.0, 1.0] {
                    l.boxes.push([
                        d.x + sg * d.hw - if sg > 0.0 { 0.4 } else { 1.3 },
                        y - 0.6,
                        d.z0,
                        d.x + sg * d.hw + if sg > 0.0 { 1.3 } else { 0.4 },
                        y + d.h + 2.0,
                        d.z1,
                    ]);
                }
                l.ways.push([d.x, d.z0, d.hw]);
                l.ways.push([d.x, d.z1, d.hw]);
            }
            "arch" => l.boxes.push([d.x - d.r - 1.5, y + 0.05, d.z - 0.8, d.x + d.r + 1.5, y + d.h + 0.5, d.z + 0.8]),
            "magma" => l.magma = Some(Magma { x: d.x, z: d.z, r: d.r, y }),
            _ => {}
        }
    }
    if let Some(g) = &spec.gate {
        l.boxes.push([g.x - g.half_w - 0.3, 0.05, g.z - 0.5, g.x + g.half_w + 0.3, 5.0, g.z + 0.5]);
    }
    for d in &spec.discs {
        if isle_disc(spec, d) {
            let y = d.y.unwrap_or(0.0);
            l.rings.push([d.x, d.z, 0.0, d.r + 0.05, y - FALL_DEEP, y + 0.05]);
        }
    }
    for bd in &spec.bands {
        if wall_band(spec, bd) || tube_band(bd) {
            let y = bd.y.unwrap_or(0.0);
            l.boxes.push([bd.x - bd.half_w - 0.05, y - FALL_DEEP, bd.z0, bd.x + bd.half_w + 0.05, y + 0.05, bd.z1]);
        }
    }
    l
}

/// `x || 1`.
fn or1(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() {
        1.0
    } else {
        v
    }
}

/// Is (x, z) on floor `f` (plan, inclusive)?
pub fn on_floor(f: &Floor, x: f64, z: f64) -> bool {
    if x < f.b[0] || x > f.b[2] || z < f.b[1] || z > f.b[3] {
        return false;
    }
    match f.t {
        'd' => {
            let (dx, dz) = (x - f.x, z - f.z);
            dx * dx + dz * dz <= f.r * f.r
        }
        'b' => true,
        _ => {
            let (px, pz) = (x - f.ax, z - f.az);
            let s = px * f.ux + pz * f.uz;
            let t = -px * f.uz + pz * f.ux;
            if f.t == 'r' {
                return s >= 0.0 && s <= f.len && t.abs() <= f.hw;
            }
            let sc = clamp(s, 0.0, f.len);
            hypot(&[px - f.ux * sc, pz - f.uz * sc]) <= f.hw
        }
    }
}

/// Floor `f`'s top at (x, z) - a ramp's sloping.
pub fn top_of(f: &Floor, x: f64, z: f64) -> f64 {
    if f.t != 'r' {
        return f.y;
    }
    f.y0 + (f.y1 - f.y0) * clamp(((x - f.ax) * f.ux + (z - f.az) * f.uz) / f.len, 0.0, 1.0)
}

/// (x, z)'s distance outside floor `f` in plan (negative inside).
pub fn floor_dist(f: &Floor, x: f64, z: f64) -> f64 {
    if f.t == 'd' {
        return hypot(&[x - f.x, z - f.z]) - f.r;
    }
    if f.t == 'b' {
        let dx = mx(f.x0 - x, x - f.x1);
        let dz = mx(f.z0 - z, z - f.z1);
        return if dx > 0.0 || dz > 0.0 { hypot(&[mx(dx, 0.0), mx(dz, 0.0)]) } else { mx(dx, dz) };
    }
    let (px, pz) = (x - f.ax, z - f.az);
    let s = px * f.ux + pz * f.uz;
    let t = -px * f.uz + pz * f.ux;
    if f.t == 'l' {
        let sc = clamp(s, 0.0, f.len);
        return hypot(&[px - f.ux * sc, pz - f.uz * sc]) - f.hw;
    }
    let ds = mx(-s, s - f.len);
    let dt = t.abs() - f.hw;
    if ds > 0.0 || dt > 0.0 {
        hypot(&[mx(ds, 0.0), mx(dt, 0.0)])
    } else {
        mx(ds, dt)
    }
}

/// clearTall: may a tall piece of radius `rad` stand at (x, z)?
pub fn clear_tall(l: &Law, x: f64, z: f64, rad: f64, floor_pad: f64, ring_pad: f64) -> bool {
    for &[wx, wz, hw] in &l.ways {
        if hypot(&[x - wx, z - wz]) - hw < RUIN.way_pad + rad {
            return false;
        }
    }
    for f in &l.floors {
        if floor_dist(f, x, z) < floor_pad + rad {
            return false;
        }
    }
    for b in &l.boxes {
        let pad = rad + 0.5;
        if x > b[0] - pad && x < b[3] + pad && z > b[2] - pad && z < b[5] + pad {
            return false;
        }
    }
    for b in &l.air {
        let pad = rad + RUIN.step_pad;
        if x > b[0] - pad && x < b[3] + pad && z > b[2] - pad && z < b[5] + pad {
            return false;
        }
    }
    for &[cx, cz, r0, r1, _, _] in &l.rings {
        let d = hypot(&[x - cx, z - cz]);
        if d > r0 - rad - ring_pad && d < r1 + rad + ring_pad {
            return false;
        }
    }
    true
}

/// clearTall at its default pads.
pub fn clear(l: &Law, x: f64, z: f64, rad: f64) -> bool {
    clear_tall(l, x, z, rad, RUIN.floor_pad, 0.3)
}
