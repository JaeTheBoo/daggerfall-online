//! A harbour's fishing boats (src/systems/naval/fishingBoats.js): the day's fleet, the water each keeps, her errand
//! and her catch. `stepFishing` (her day stepped by the ship AI) is not ported here.

use dfo_motor::jsmath::{atan2, cos, floor, hypot2, max, min, sin};
use dfo_society::lw_seed::hash32;

use super::quays::key_hash;
use super::ship_life::{berth_size, footprint_clear};
use crate::js::{mulberry32, to_uint32};

pub const FISH_ROLL: [f64; 2] = [2.0, 4.0];
pub const FISH_SALT: f64 = 0xf15b as f64;
pub const FISH_SMACK_SHARE: f64 = 0.45;
pub const FISH_ROADS_IN: [f64; 4] = [0.75, 0.5, 1.0, 0.25];
pub const FISH_SPACING: f64 = 30.0;
pub const FISH_BERTH_CLEAR: f64 = 25.0;
pub const FISH_GROUND_M: [f64; 2] = [450.0, 900.0];
pub const FISH_GROUND_SPREAD: f64 = std::f64::consts::PI * 0.4;
pub const FISH_TRIES: usize = 10;
pub const FISH_RING: f64 = 45.0;
pub const FISH_STROKE: f64 = 0.4;
pub const FISH_ANCHOR_M: f64 = 20.0;
pub const FISH_KINDS: [&str; 3] = ["anchor", "fish", "home"];

/// `FISH_CATCH`: a class's catch range; any other class takes the skiff's.
pub fn fish_catch_range(class_id: &str) -> [f64; 2] {
    if class_id == "fishingSmack" {
        [5.0, 12.0]
    } else {
        [2.0, 6.0]
    }
}

/// A berth as the fishers see it.
#[derive(Clone, Debug, PartialEq)]
pub struct FishBerth {
    pub pos: [f64; 2],
    pub yaw: f64,
    pub normal: [f64; 2],
    pub approach: [f64; 2],
}

/// A harbour as the fishers see it: `hull` its berths' template hull (4 when unset).
#[derive(Clone, Debug, PartialEq)]
pub struct FishHarbour {
    pub mouth: Option<[f64; 2]>,
    pub berths: Vec<FishBerth>,
    pub hull: Option<i64>,
}

fn off_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dz * dz;
    let t = if l2 > 0.0 { max(0.0, min(1.0, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / l2)) } else { 0.0 };
    hypot2(p[0] - a[0] - dx * t, p[1] - a[1] - dz * t)
}

fn ends(b: &FishBerth, length: f64) -> [[f64; 2]; 2] {
    let (fx, fz) = (sin(b.yaw) * length / 2.0, cos(b.yaw) * length / 2.0);
    [[b.pos[0] - fx, b.pos[1] - fz], [b.pos[0] + fx, b.pos[1] + fz]]
}

/// `clearOfBerths`: whether a point lies FISH_BERTH_CLEAR off every berth's ship and her way in.
pub fn clear_of_berths(p: [f64; 2], harbour: &FishHarbour, length: f64) -> bool {
    harbour.berths.iter().all(|b| {
        let [a, z] = ends(b, length);
        off_segment(p, a, z) >= FISH_BERTH_CLEAR && off_segment(p, b.approach, b.pos) >= FISH_BERTH_CLEAR
    })
}

fn fish_rng(seed: f64) -> impl FnMut() -> f64 {
    mulberry32(hash32(&[f64::from(to_uint32(seed)), FISH_SALT]))
}

/// One boat of the day's fleet.
#[derive(Clone, Debug, PartialEq)]
pub struct Fisher {
    pub i: usize,
    pub seed: u32,
    pub class_id: &'static str,
}

/// `fishersOf`: the day's fleet of a harbour, the same for every player in it.
pub fn fishers_of(key: &str, day: f64) -> Vec<Fisher> {
    let (k, d) = (f64::from(key_hash(key)), f64::from(to_uint32(day)));
    let mut r = mulberry32(hash32(&[k, d, FISH_SALT]));
    let n = FISH_ROLL[0] + floor(r() * (FISH_ROLL[1] - FISH_ROLL[0] + 1.0));
    (0..n as usize)
        .map(|i| {
            let seed = hash32(&[k, d, i as f64, FISH_SALT]);
            let smack = fish_rng(f64::from(seed))() < FISH_SMACK_SHARE;
            Fisher { i, seed, class_id: if smack { "fishingSmack" } else { "fishingSkiff" } }
        })
        .collect()
}

/// `harbourOutwardOf`: the harbour's outward bearing at its mouth, else its first berth's normal. `None` where the
/// JS would throw (no berths or no mouth).
pub fn harbour_outward_of(harbour: &FishHarbour) -> Option<[f64; 2]> {
    let m = harbour.mouth?;
    let first = harbour.berths.first()?;
    let n = harbour.berths.len() as f64;
    let x = harbour.berths.iter().fold(0.0, |s, b| s + b.pos[0]) / n;
    let z = harbour.berths.iter().fold(0.0, |s, b| s + b.pos[1]) / n;
    let (dx, dz) = (m[0] - x, m[1] - z);
    let d = hypot2(dx, dz);
    Some(if d > 1.0 { [dx / d, dz / d] } else { first.normal })
}

/// `berthSpan`: the berths' reach along the shore from the mouth, as `(lo, hi, depth)`.
pub fn berth_span(harbour: &FishHarbour, n: [f64; 2], u: [f64; 2], length: f64) -> (f64, f64, f64) {
    let m = harbour.mouth.unwrap_or([f64::NAN, f64::NAN]);
    let on = |p: [f64; 2], w: [f64; 2]| (p[0] - m[0]) * w[0] + (p[1] - m[1]) * w[1];
    let (mut lo, mut hi, mut depth) = (f64::INFINITY, f64::NEG_INFINITY, 0.0);
    for b in &harbour.berths {
        let [a, z] = ends(b, length);
        for p in [a, z, b.approach] {
            let w = on(p, u);
            lo = min(lo, w);
            hi = max(hi, w);
        }
        depth -= on(b.pos, n);
    }
    (lo, hi, depth / harbour.berths.len() as f64)
}

/// The water a boat keeps: her anchorage, her yaw there and her fishing ground.
#[derive(Clone, Debug, PartialEq)]
pub struct FishWaters {
    pub anchor: [f64; 2],
    pub yaw: f64,
    pub ground: [f64; 2],
}

/// The harbour's water as `fishingWaters` asks it: `path` whether a way reaches `b` from `a`, `clear` whether open
/// water runs between them.
pub struct FishGrid<'a> {
    pub clear: &'a dyn Fn([f64; 2], [f64; 2]) -> bool,
    pub path: &'a dyn Fn([f64; 2], [f64; 2]) -> bool,
}

/// `fishingWaters`: slot `i`'s anchorage past the berths' ends and her ground off the mouth, or `None`.
pub fn fishing_waters(
    harbour: &FishHarbour,
    i: usize,
    seed: f64,
    hull: i64,
    is_water: &dyn Fn(f64, f64, i64) -> bool,
    grid: &FishGrid,
) -> Option<FishWaters> {
    let m = harbour.mouth?;
    let n = harbour_outward_of(harbour)?;
    let u = [n[1], -n[0]];
    let k = (i / 2) as f64;
    let along = atan2(u[0], u[1]);
    let length = {
        let b = berth_size(harbour.hull.unwrap_or(4));
        b.bow_z - b.aft_z
    };
    let (lo, hi, depth) = berth_span(harbour, n, u, length);
    let a = if i.is_multiple_of(2) {
        hi + FISH_BERTH_CLEAR + k * FISH_SPACING
    } else {
        lo - FISH_BERTH_CLEAR - k * FISH_SPACING
    };
    let anchor = FISH_ROADS_IN.iter().find_map(|share| {
        let d = depth * share;
        let p = [m[0] - n[0] * d + u[0] * a, m[1] - n[1] * d + u[1] * a];
        (footprint_clear(p, along, hull, is_water) && clear_of_berths(p, harbour, length) && (grid.path)(m, p))
            .then_some(p)
    })?;
    let mut r = fish_rng(seed);
    r(); // the class's draw (fishersOf)
    for _ in 0..FISH_TRIES {
        let a = atan2(n[0], n[1]) + (r() * 2.0 - 1.0) * FISH_GROUND_SPREAD;
        let d = FISH_GROUND_M[0] + r() * (FISH_GROUND_M[1] - FISH_GROUND_M[0]);
        let q = [m[0] + sin(a) * d, m[1] + cos(a) * d];
        if is_water(q[0], q[1], hull) && (grid.clear)(m, q) {
            return Some(FishWaters { anchor, yaw: along, ground: q });
        }
    }
    None
}

/// `fishingErrand`: her errand's kind, and where and how she stands to begin it.
pub fn fishing_errand(waters: &FishWaters, lights: bool) -> (&'static str, [f64; 2], f64) {
    if lights {
        ("anchor", waters.anchor, waters.yaw)
    } else {
        ("fish", waters.ground, waters.yaw + std::f64::consts::PI)
    }
}

/// `fisherCatch`: the fish in her hold.
pub fn fisher_catch(class_id: &str, seed: f64) -> f64 {
    let range = fish_catch_range(class_id);
    let mut r = fish_rng(f64::from(crate::js::to_int32(seed) ^ 0xca7c));
    range[0] + floor(r() * (range[1] - range[0] + 1.0))
}

/// `fisherPlace`: `(key, i, class, day)` of a seed among `keys`' fleets of `days`.
pub fn fisher_place<'a>(seed: f64, keys: &[&'a str], days: &[f64]) -> Option<(&'a str, usize, &'static str, f64)> {
    let want = to_uint32(seed);
    days.iter().find_map(|&day| {
        keys.iter().find_map(|&key| {
            fishers_of(key, day).into_iter().find(|f| f.seed == want).map(|f| (key, f.i, f.class_id, day))
        })
    })
}
