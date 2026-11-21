//! The rules of `src/scenes/livingWorld/*.js` the client shows: which parties on a road pass each other and the script
//! they speak, and where a party and its foes stand in a road fight. The trips themselves are dfo-society's.

use dfo_society::lw_lines::{Pool, ROAD_PASS_SCRIPTS, ROAD_PASS_WARNINGS};
use dfo_society::lw_seed::{lw_seed, text_seed};

use crate::js::jsmath;

/// `PASS_N` / `FIGHT_RING_N` / `FOE_RING_N` (src/scenes/livingWorld/livingRoads.js): native units.
pub const PASS_N: f64 = 1000.0;
pub const FIGHT_RING_N: f64 = 64.0;
pub const FOE_RING_N: f64 = 190.0;

/// A walking party as `passing_pairs` reads it: its trip's id, where it stands, and whether its trouble (`enc`) is met
/// by `t` with foes (`enc.t1 <= t` and foes listed: `warned_at` the `t1`, None without foes).
#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    pub id: String,
    pub x: f64,
    pub z: f64,
    pub warned_at: Option<f64>,
}

/// Two parties passing: indexes into the walkers (`a` speaks first), the script's pool and index, and the warned one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassPair {
    pub a: usize,
    pub b: usize,
    pub warned_pool: bool,
    pub script: usize,
    pub warned: Option<usize>,
}

/// The pool a pair speaks from.
pub fn pass_pool(warned: bool) -> Pool {
    if warned {
        ROAD_PASS_WARNINGS
    } else {
        ROAD_PASS_SCRIPTS
    }
}

/// src/scenes/livingWorld/livingRoads.js `passingPairs`: every two walking parties within `PASS_N`, by trip id, with the script they speak (the
/// warned party's warning first, where one has met its trouble).
pub fn passing_pairs(walking: &[Walker], t: f64) -> Vec<PassPair> {
    let mut order: Vec<usize> = (0..walking.len()).collect();
    // JS string order is UTF-16 order; trip ids are ASCII
    order.sort_by(|&i, &j| walking[i].id.encode_utf16().cmp(walking[j].id.encode_utf16()));
    let mut out = Vec::new();
    for (n, &i) in order.iter().enumerate() {
        for &j in &order[n + 1..] {
            let (a, b) = (&walking[i], &walking[j]);
            if jsmath::hypot2(a.x - b.x, a.z - b.z) > PASS_N {
                continue;
            }
            let seed = lw_seed(&[f64::from(text_seed(&a.id)), f64::from(text_seed(&b.id)), f64::from(0x7061_7373u32)]);
            let warned = [i, j].into_iter().find(|&k| walking[k].warned_at.is_some_and(|t1| t1 <= t));
            let pool = pass_pool(warned.is_some());
            let (first, second) = if warned == Some(j) { (j, i) } else { (i, j) };
            out.push(PassPair {
                a: first,
                b: second,
                warned_pool: warned.is_some(),
                script: seed as usize % pool.len(),
                warned,
            });
        }
    }
    out
}

/// A body's place in a road fight: the member's index (or foe's), where it stands and which way it faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingPlace {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
}

/// src/scenes/livingWorld/livingRoads.js `fightPlaces`: a party's members in a ring about `at` (the unarmed - `armed` false - nearer the
/// middle), facing out, turned by the trip's seed.
pub fn fight_places(trip_id: &str, at: [f64; 2], armed: &[bool]) -> Vec<RingPlace> {
    let n = armed.len() as f64;
    let turn = f64::from(lw_seed(&[f64::from(text_seed(trip_id)), f64::from(0x6669_6768u32)]) % 628) / 100.0;
    armed
        .iter()
        .enumerate()
        .map(|(i, &arm)| {
            let a = (i as f64 / n.max(1.0)) * std::f64::consts::PI * 2.0 + turn;
            let r = if arm { FIGHT_RING_N } else { FIGHT_RING_N * 0.4 };
            let x = at[0] + jsmath::sin(a) * r;
            let z = at[1] + jsmath::cos(a) * r;
            RingPlace { x, z, yaw: jsmath::atan2(x - at[0], z - at[1]) }
        })
        .collect()
}

/// src/scenes/livingWorld/livingRoads.js `foePlaces` (no camp team to keep clear of): the trouble's `foes` foes in a ring about `at`, facing
/// in; each keyed `<enc id>:<i>`.
pub fn foe_places(trip_id: &str, at: [f64; 2], foes: usize) -> Vec<RingPlace> {
    let turn = f64::from(lw_seed(&[f64::from(text_seed(trip_id)), f64::from(0x666f_6573u32)]) % 628) / 100.0;
    (0..foes)
        .map(|i| {
            let a = ((i as f64 + 0.5) / foes as f64) * std::f64::consts::PI * 2.0 + turn;
            let x = at[0] + jsmath::sin(a) * FOE_RING_N;
            let z = at[1] + jsmath::cos(a) * FOE_RING_N;
            RingPlace { x, z, yaw: jsmath::atan2(at[0] - x, at[1] - z) }
        })
        .collect()
}
