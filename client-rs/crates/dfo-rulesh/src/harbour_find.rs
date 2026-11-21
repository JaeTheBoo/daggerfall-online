//! A port town's harbour off the terrain (src/systems/naval/shipLife.js `findHarbour`, `offsetHarbour`): the berths
//! along its shore nearest the town first, each lying where her footprint floats and (where the host names a keep or the
//! ground) where she stands, her approach astern, the mouth out to open water, and only the berths the water grid
//! carries to it. A berth's geometry (`footprintClear`, `berthStands`, `quayBox`, `boxesMeet`, `berthSize`) is dfo-sysb
//! `naval::ship_life`'s; the water grid is `water_grid` here.

use dfo_motor::jsmath::{atan2, cos, hypot2, max, sin};
use dfo_rulesd::systems::naval::harbour_book::Rect;
use dfo_sysb::naval::ship_life::{
    berth_size, berth_stands, boxes_meet, deepest_berther, footprint_clear, quay_box, BerthLand, APPROACH_LENGTHS,
    APPROACH_OUT, BERTH_HULL, BERTH_MARGIN, BERTH_SPACING, HARBOUR_BERTHS, HARBOUR_REACH, MOUTH_CLEAR, MOUTH_REACH,
    SHORE_STEP,
};

use crate::water_grid::WaterGrid;

/// The berths' normals must agree this much (the mean's length over their count) for the mouth to lie along their mean.
pub const MOUTH_AGREE: f64 = 0.35;

const PI: f64 = std::f64::consts::PI;
const TAU: f64 = PI * 2.0;

/// An angle into -PI..PI, the JS's `wrap`.
fn wrap(a: f64) -> f64 {
    let mut a = a % TAU;
    if a > PI {
        a -= TAU;
    } else if a < -PI {
        a += TAU;
    }
    a
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    hypot2(a[0] - b[0], a[1] - b[1])
}

/// One berth: where she lies, her heading, the shore's normal out to the water and her approach astern.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Berth {
    pub pos: [f64; 2],
    pub yaw: f64,
    pub normal: [f64; 2],
    pub approach: [f64; 2],
}

/// A harbour: its berths nearest the town first, its mouth, and the hull it was sounded for.
#[derive(Debug, Clone, PartialEq)]
pub struct Harbour {
    pub berths: Vec<Berth>,
    pub mouth: [f64; 2],
    pub hull: i64,
}

/// `findHarbour`'s arguments: `is_water(x, z, hull)` the host's water; `keep` the town's keep and `ground` the ground's
/// height over the sea's top (either none asks nothing); `square` reads `reach` off the rect along each axis.
pub struct HarbourAsk<'a> {
    pub rect: Rect,
    pub is_water: &'a dyn Fn(f64, f64, i64) -> bool,
    pub hull: i64,
    pub deep: i64,
    pub max: f64,
    pub reach: f64,
    pub keep: Option<&'a dyn Fn(f64, f64) -> bool>,
    pub ground: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub square: bool,
}

impl<'a> HarbourAsk<'a> {
    /// The JS's defaults: the berths' hull, the deepest keel that berths, HARBOUR_BERTHS, HARBOUR_REACH, round.
    pub fn new(rect: Rect, is_water: &'a dyn Fn(f64, f64, i64) -> bool) -> Self {
        HarbourAsk {
            rect,
            is_water,
            hull: BERTH_HULL,
            deep: deepest_berther(),
            max: HARBOUR_BERTHS,
            reach: HARBOUR_REACH,
            keep: None,
            ground: None,
            square: false,
        }
    }
}

struct Cand {
    pos: [f64; 2],
    normal: [f64; 2],
    d: f64,
}

/// `findHarbour(ask)`: the harbour, or none where the town has no shore to berth at or no way out to sea.
pub fn find_harbour(ask: &HarbourAsk) -> Option<Harbour> {
    let HarbourAsk { rect, is_water: own, hull, deep, max: most, reach, keep, ground, square } = *ask;
    let size = berth_size(hull);
    let (length, half_width) = (size.length, size.half_width);
    let is_water = |x: f64, z: f64, h: i64| own(x, z, h) && (h == deep || own(x, z, deep));
    let water = |x: f64, z: f64| is_water(x, z, hull);
    let stands =
        if keep.is_some() || ground.is_some() { Some(BerthLand { keep, ground, water: &water }) } else { None };
    let cx = (rect.min_x + rect.max_x) / 2.0;
    let cz = (rect.min_z + rect.max_z) / 2.0;
    let (x0, x1, z0, z1) = (rect.min_x - reach, rect.max_x + reach, rect.min_z - reach, rect.max_z + reach);
    let mut cands = Vec::new();
    let mut x = x0;
    while x <= x1 {
        let mut z = z0;
        while z <= z1 {
            let here = (x, z);
            z += SHORE_STEP;
            let (x, z) = here;
            if !water(x, z) {
                continue;
            }
            if water(x + SHORE_STEP, z)
                && water(x - SHORE_STEP, z)
                && water(x, z + SHORE_STEP)
                && water(x, z - SHORE_STEP)
            {
                continue;
            }
            let (mut nx, mut nz) = (0.0, 0.0);
            for k in 0..16 {
                let a = (f64::from(k) / 16.0) * TAU;
                let (dx, dz) = (sin(a), cos(a));
                if water(x + dx * SHORE_STEP * 2.0, z + dz * SHORE_STEP * 2.0) {
                    nx += dx;
                    nz += dz;
                }
            }
            let n = hypot2(nx, nz);
            if n < 1.5 {
                continue;
            }
            nx /= n;
            nz /= n;
            let off = half_width + BERTH_MARGIN;
            let pos = [x + nx * off, z + nz * off];
            let dx = max(max(rect.min_x - pos[0], 0.0), pos[0] - rect.max_x);
            let dz = max(max(rect.min_z - pos[1], 0.0), pos[1] - rect.max_z);
            if (if square { max(dx, dz) } else { hypot2(dx, dz) }) > reach {
                continue;
            }
            cands.push(Cand { pos, normal: [nx, nz], d: hypot2(pos[0] - cx, pos[1] - cz) });
        }
        x += SHORE_STEP;
    }
    // JS sort: stable, by the comparator's sign
    let sign = |v: f64| v.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal);
    cands.sort_by(|a, b| {
        sign(a.d - b.d).then_with(|| sign(a.pos[0] - b.pos[0])).then_with(|| sign(a.pos[1] - b.pos[1]))
    });

    let pick = |from: &[&Cand]| -> Vec<Berth> {
        let mut berths: Vec<Berth> = Vec::new();
        let mut boxes = Vec::new();
        for c in from {
            if berths.len() as f64 >= most {
                break;
            }
            if berths.iter().any(|b| dist2(b.pos, c.pos) < length * BERTH_SPACING) {
                continue;
            }
            let along = atan2(c.normal[0], c.normal[1]) + PI / 2.0;
            for yaw in [wrap(along), wrap(along + PI)] {
                if !footprint_clear(c.pos, yaw, hull, &is_water) {
                    continue;
                }
                if let Some(s) = &stands {
                    if !berth_stands(c.pos, yaw, c.normal, hull, s, true) {
                        continue;
                    }
                }
                let back = length * APPROACH_LENGTHS;
                let approach = [
                    c.pos[0] - sin(yaw) * back + c.normal[0] * APPROACH_OUT,
                    c.pos[1] - cos(yaw) * back + c.normal[1] * APPROACH_OUT,
                ];
                if !footprint_clear(approach, yaw, hull, &is_water) {
                    continue;
                }
                if let Some(s) = &stands {
                    if !berth_stands(approach, yaw, c.normal, hull, s, false) {
                        continue;
                    }
                }
                let bx = quay_box(c.pos, yaw, c.normal, hull);
                if boxes.iter().any(|o| boxes_meet(o, &bx)) {
                    continue;
                }
                boxes.push(bx);
                berths.push(Berth { pos: c.pos, yaw, normal: c.normal, approach });
                break;
            }
        }
        berths
    };
    // open water all round, out from (px, pz) along (mx, mz); `wet`, only while the line stays on the water
    let open_out = |px: f64, pz: f64, mx: f64, mz: f64, wet: bool| -> Option<[f64; 2]> {
        let mut d = 0.0;
        while d <= MOUTH_REACH {
            let p = [px + mx * d, pz + mz * d];
            d += SHORE_STEP;
            if !water(p[0], p[1]) {
                if wet {
                    return None;
                }
                continue;
            }
            let mut open = true;
            let mut k = 0;
            while k < 12 && open {
                let a = (f64::from(k) / 12.0) * TAU;
                open = water(p[0] + sin(a) * MOUTH_CLEAR, p[1] + cos(a) * MOUTH_CLEAR);
                k += 1;
            }
            if open {
                return Some(p);
            }
        }
        None
    };
    let mouth_of = |berths: &[Berth]| {
        let (mut mx, mut mz, mut px, mut pz) = (0.0, 0.0, 0.0, 0.0);
        for b in berths {
            mx += b.normal[0];
            mz += b.normal[1];
            px += b.pos[0];
            pz += b.pos[1];
        }
        let mut m = hypot2(mx, mz);
        if m < berths.len() as f64 * MOUTH_AGREE {
            [mx, mz] = berths[0].normal;
            [px, pz] = berths[0].pos;
            m = 1.0;
        } else {
            px /= berths.len() as f64;
            pz /= berths.len() as f64;
        }
        open_out(px, pz, mx / m, mz / m, false)
    };
    let all: Vec<&Cand> = cands.iter().collect();
    let mut berths = pick(&all);
    if berths.is_empty() {
        return None;
    }
    let mut mouth = mouth_of(&berths);
    if mouth.is_none() {
        let out: Vec<&Cand> =
            cands.iter().filter(|c| open_out(c.pos[0], c.pos[1], c.normal[0], c.normal[1], true).is_some()).collect();
        berths = pick(&out);
        if berths.is_empty() {
            return None;
        }
        mouth = mouth_of(&berths);
    }
    let mouth = mouth?;
    let grid_water = |x: f64, z: f64, h: i64| Some(is_water(x, z, h));
    let mut grid = WaterGrid::new(&grid_water, None, hull);
    let reached: Vec<Berth> = berths
        .into_iter()
        .filter(|b| grid.clear(b.approach, mouth) || grid.path(b.approach, mouth).is_some())
        .collect();
    if reached.is_empty() {
        None
    } else {
        Some(Harbour { berths: reached, mouth, hull })
    }
}

/// `offsetHarbour(h, o)`: a harbour moved with the world (`o` the origin's shift, x and z of it).
pub fn offset_harbour(h: Option<&mut Harbour>, o: [f64; 3]) {
    let Some(h) = h else { return };
    let mv = |p: &mut [f64; 2]| {
        p[0] += o[0];
        p[1] += o[2];
    };
    mv(&mut h.mouth);
    for b in &mut h.berths {
        mv(&mut b.pos);
        mv(&mut b.approach);
    }
}
