//! The sea's ships at their errands (src/systems/naval/shipLife.js): the geometry of a hull at a berth - her size,
//! her draft, where she lies alongside, her footprint and her waterplane, a berth's quay, whether a berth stands - and
//! her errand's stream. The harbour's finding (`findHarbour`), the water grid's paths (`createWaterGrid`, `courseVia`)
//! and the errand's step (`errandFor`, `stepErrand`) are not ported here.

use dfo_motor::jsmath::{cos, hypot2, sin};
use dfo_sea::gunnery::hull_build;
use dfo_society::lw_seed::hash32;

use crate::js::{mulberry32, to_int32, to_uint32};

pub const HARBOUR_REACH: f64 = 420.0;
pub const SHORE_STEP: f64 = 12.0;
pub const BERTH_MARGIN: f64 = 4.0;
pub const BERTH_SPACING: f64 = 1.25;
pub const HARBOUR_BERTHS: f64 = 6.0;
pub const MOUTH_CLEAR: f64 = 60.0;
pub const MOUTH_REACH: f64 = 900.0;
/// The Carrack: the hull a harbour's berths are sounded for.
pub const BERTH_HULL: i64 = 4;
pub const BERTH_HULLS: [i64; 4] = [0, 1, 2, 4];
pub const DRAFT_SPARE: f64 = 0.06;
pub const WATER_CELL: f64 = 20.0;
pub const WATER_CLEAR: f64 = 0.6;
pub const PATH_NODES: f64 = 6000.0;
pub const GRID_MARGIN: f64 = 4.0;
pub const REACH_M: f64 = 35.0;
pub const APPROACH_LENGTHS: f64 = 1.2;
pub const APPROACH_OUT: f64 = 70.0;
pub const BERTH_QUAY_IN: f64 = 5.3;
pub const BERTH_QUAY_ENDS: f64 = 3.0;
pub const KEEP_STEP: f64 = 2.0;
pub const BERTH_JETTY_WALK: f64 = 2.0 * SHORE_STEP;
pub const BERTH_DRY_M: f64 = 0.1;
pub const BOW_TAPER: f64 = 0.3;
pub const STERN_TAPER: f64 = 0.12;
pub const ERRAND_SALT: f64 = 23327.0;
pub const DWELL_S: [f64; 2] = [180.0, 540.0];
pub const ERRANDS: [&str; 6] = ["moored", "depart", "voyage", "arrive", "patrol", "lurk"];

/// The keels of the port's own builds (src/systems/naval/navalShips.js HULL_BUILDS' `keel`), Rowboat to Carrack.
const KEELS: [f64; 5] = [-0.23, -0.62, -4.64, -2.46, -4.59];
/// A berth's template (src/systems/naval/navalShips.js `MOD_CARRACK_BUILD`): bowZ, aftZ, halfWidth.
pub const BERTH_TEMPLATE: (f64, f64, f64) = (23.71, -28.24, 8.43);

/// A hull's length and half width, bow to stern (`hullSize`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HullSize {
    pub length: f64,
    pub half_width: f64,
    pub bow_z: f64,
    pub aft_z: f64,
}

/// `hullSize(hull)`, off the build that stands (the port's own).
pub fn hull_size(hull: i64) -> HullSize {
    let b = hull_build(hull);
    HullSize { length: b.bow_z - b.aft_z, half_width: b.half_width, bow_z: b.bow_z, aft_z: b.aft_z }
}

/// The size a berth is sounded for (`berthSize`): the template's for the berths' hull, else the hull's own.
pub fn berth_size(hull: i64) -> HullSize {
    if hull != BERTH_HULL {
        return hull_size(hull);
    }
    let (bow_z, aft_z, half_width) = BERTH_TEMPLATE;
    HullSize { length: bow_z - aft_z, half_width, bow_z, aft_z }
}

/// A hull's draft under the sea's top (`draftOf`): her keel's, DRAFT_SPARE under it, or the table's.
pub fn draft_of(hull: f64) -> f64 {
    let h = to_int32(hull).clamp(0, 4) as usize;
    match h {
        0 => 0.8,
        1 => 1.4,
        3 => 2.8,
        _ => DRAFT_SPARE - KEELS[h],
    }
}

/// The deepest keel of BERTH_HULLS (`deepestBerther`).
pub fn deepest_berther() -> i64 {
    BERTH_HULLS.iter().copied().reduce(|a, h| if draft_of(h as f64) > draft_of(a as f64) { h } else { a }).unwrap_or(0)
}

/// The clearance a hull's water grid asks round a cell's centre (`gridClearOf`).
pub fn grid_clear_of(hull: i64, cell: f64) -> f64 {
    (cell * WATER_CLEAR).max(hull_build(hull).half_width + GRID_MARGIN)
}

/// How near a hull reaches a point (`reachOf`).
pub fn reach_of(hull: i64) -> f64 {
    let b = hull_build(hull);
    REACH_M.max((b.bow_z - b.aft_z) / 2.0)
}

/// Where a hull lies alongside a berth's quay (`alongside`): `[x, z]`.
pub fn alongside(pos: [f64; 2], normal: [f64; 2], hull: i64, harbour_hull: i64) -> [f64; 2] {
    let off = hull_size(hull).half_width - berth_size(harbour_hull).half_width;
    [pos[0] + normal[0] * off, pos[1] + normal[1] * off]
}

/// Whether her whole footprint at `pos` heading `yaw` floats (`footprintClear`).
pub fn footprint_clear(pos: [f64; 2], yaw: f64, hull: i64, is_water: &dyn Fn(f64, f64, i64) -> bool) -> bool {
    let s = berth_size(hull);
    let (fx, fz) = (sin(yaw), cos(yaw));
    let (sx, sz) = (fz, -fx);
    let step = 4f64.max((s.bow_z - s.aft_z) / 8.0);
    let mut z = s.aft_z;
    while z <= s.bow_z + 1e-6 {
        for w in [-s.half_width, 0.0, s.half_width] {
            if !is_water(pos[0] + fx * z + sx * w, pos[1] + fz * z + sz * w, hull) {
                return false;
            }
        }
        z += step;
    }
    true
}

/// A berth's ship and her quay in the scene (`quayBox`): four corners `[x, z]`.
pub fn quay_box(pos: [f64; 2], yaw: f64, normal: [f64; 2], hull: i64) -> [[f64; 2]; 4] {
    let s = berth_size(hull);
    let (fx, fz) = (sin(yaw), cos(yaw));
    let (lx, lz) = (-normal[0], -normal[1]);
    let at = |z: f64, x: f64| [pos[0] + fx * z + lx * x, pos[1] + fz * z + lz * x];
    [
        at(s.aft_z - BERTH_QUAY_ENDS, -s.half_width),
        at(s.bow_z + BERTH_QUAY_ENDS, -s.half_width),
        at(s.bow_z + BERTH_QUAY_ENDS, s.half_width + BERTH_QUAY_IN),
        at(s.aft_z - BERTH_QUAY_ENDS, s.half_width + BERTH_QUAY_IN),
    ]
}

/// Her waterplane's half beam `z` along her (`waterplaneHalf`).
pub fn waterplane_half(z: f64, hull: i64) -> f64 {
    let s = berth_size(hull);
    let l = s.bow_z - s.aft_z;
    use dfo_motor::jsmath::{max, min};
    s.half_width * max(0.0, min(min(1.0, (s.bow_z - z) / (BOW_TAPER * l)), (z - s.aft_z) / (STERN_TAPER * l)))
}

/// What a berth is asked of: her town's keep and the ground's height over the sea's top (either none asks nothing),
/// and the water.
#[derive(Clone, Copy)]
pub struct BerthLand<'a> {
    pub keep: Option<&'a dyn Fn(f64, f64) -> bool>,
    pub ground: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub water: &'a dyn Fn(f64, f64) -> bool,
}

/// WHETHER A BERTH STANDS (`berthStands`): her waterplane over no ground, nothing of her town's keep under her, her
/// quay or her jetty's way. `quay` false: her hull alone.
pub fn berth_stands(pos: [f64; 2], yaw: f64, normal: [f64; 2], hull: i64, land: &BerthLand, quay: bool) -> bool {
    let BerthLand { keep, ground, water } = *land;
    let s = berth_size(hull);
    let (fx, fz) = (sin(yaw), cos(yaw));
    let (lx, lz) = (-normal[0], -normal[1]);
    let at = |z: f64, x: f64| [pos[0] + fx * z + lx * x, pos[1] + fz * z + lz * x];
    if let Some(ground) = ground {
        let n = ((s.bow_z - s.aft_z) / KEEP_STEP).ceil();
        for i in 0..=(n as i64) {
            let z = s.aft_z + ((s.bow_z - s.aft_z) * i as f64) / n;
            let w = waterplane_half(z, hull);
            let m = ((2.0 * w) / KEEP_STEP).ceil();
            for j in 0..=(m as i64) {
                let p = at(z, -w + if m != 0.0 { (2.0 * w * j as f64) / m } else { 0.0 });
                if ground(p[0], p[1]) > BERTH_DRY_M {
                    return false;
                }
            }
        }
    }
    let Some(keep) = keep else { return true };
    let ends = if quay { BERTH_QUAY_ENDS } else { 0.0 };
    let inn = s.half_width + if quay { BERTH_QUAY_IN } else { 0.0 };
    let (z0, z1) = (s.aft_z - ends, s.bow_z + ends);
    let nz = ((z1 - z0) / KEEP_STEP).ceil();
    let nx = ((inn + s.half_width) / KEEP_STEP).ceil();
    for i in 0..=(nz as i64) {
        for j in 0..=(nx as i64) {
            let p = at(z0 + ((z1 - z0) * i as f64) / nz, -s.half_width + ((inn + s.half_width) * j as f64) / nx);
            if keep(p[0], p[1]) {
                return false;
            }
        }
    }
    if !quay {
        return true;
    }
    let mut t = KEEP_STEP;
    while t <= BERTH_JETTY_WALK {
        let p = at((s.aft_z + s.bow_z) / 2.0, inn + t);
        if keep(p[0], p[1]) {
            return false;
        }
        if !water(p[0], p[1]) {
            break;
        }
        t += KEEP_STEP;
    }
    true
}

/// Whether two convex quads overlap, touching apart (`boxesMeet`).
pub fn boxes_meet(a: &[[f64; 2]; 4], b: &[[f64; 2]; 4]) -> bool {
    for bx in [a, b] {
        for i in 0..4 {
            let (p, q) = (bx[i], bx[(i + 1) % 4]);
            let (ax, az) = (p[1] - q[1], q[0] - p[0]);
            let span = |r: &[[f64; 2]; 4]| {
                let v: Vec<f64> = r.iter().map(|c| c[0] * ax + c[1] * az).collect();
                let hi = v.iter().copied().fold(f64::NEG_INFINITY, dfo_motor::jsmath::max);
                let lo = v.iter().copied().fold(f64::INFINITY, dfo_motor::jsmath::min);
                (lo, hi)
            };
            let (sa, sb) = (span(a), span(b));
            if sa.1 <= sb.0 || sb.1 <= sa.0 {
                return false;
            }
        }
    }
    true
}

/// A ring of points sailed round (`ringOver`): a chord the water does not carry her along goes by the hub.
pub fn ring_over(ring: &[[f64; 2]], hub: [f64; 2], clear: &dyn Fn([f64; 2], [f64; 2]) -> bool) -> Vec<[f64; 2]> {
    if ring.is_empty() {
        return vec![hub];
    }
    let mut out: Vec<[f64; 2]> = Vec::new();
    for q in ring {
        if let Some(last) = out.last() {
            if !clear(*last, *q) {
                out.push(hub);
            }
        }
        out.push(*q);
    }
    if out.len() > 1 && !clear(out[out.len() - 1], out[0]) {
        out.push(hub);
    }
    out
}

/// Her errand's own stream, off her seed (`errandRng`).
pub fn errand_rng(seed: f64) -> impl FnMut() -> f64 {
    mulberry32(hash32(&[f64::from(to_uint32(seed)), ERRAND_SALT]))
}

/// A moored ship's dwell (s), her stream's draw (`dwellOf`).
pub fn dwell_of(r: &mut dyn FnMut() -> f64) -> f64 {
    DWELL_S[0] + r() * (DWELL_S[1] - DWELL_S[0])
}

/// A flat distance, `[x, z]`.
pub fn flat_dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    hypot2(a[0] - b[0], a[1] - b[1])
}
