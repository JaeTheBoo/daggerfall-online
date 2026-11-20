//! The provinces' turns (`src/net/frontLaw.js frontStands`): which lanes stand their events on a game day. Kept here
//! for the raid roll; the cache of cycles the JS keeps is a speed-up only.

use crate::js::is_safe_integer;

const FRONT_PROVINCES: [i64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
const FRONT_PER_DAY: usize = 2;
const FRONT_CYCLE_DAYS: f64 = 4.0;
const FRONT_SALT: u32 = 0x4652_4f4e;

/// A cycle's shuffle as drawn: Fisher-Yates over the provinces on mulberry32 off the cycle's number.
fn drawn_order(c: f64) -> Vec<i64> {
    let mut a = (super::util::imul(c, f64::from(0x9e37_79b1u32)) as u32) ^ FRONT_SALT;
    let mut random = || {
        a = a.wrapping_add(0x6d2b_79f5);
        super::util::mulberry_draw(a)
    };
    let mut out = FRONT_PROVINCES.to_vec();
    for i in (1..out.len()).rev() {
        let j = (random() * (i as f64 + 1.0)).floor() as usize;
        out.swap(i, j);
    }
    out
}

/// A cycle's order: a province that closed the cycle before swapped out of the first day for a middle day's.
fn cycle_order(c: f64) -> Vec<i64> {
    let mut out = drawn_order(c);
    if c <= 0.0 {
        return out;
    }
    let prev = drawn_order(c - 1.0);
    let last = &prev[prev.len() - FRONT_PER_DAY..];
    for p in 0..FRONT_PER_DAY {
        if !last.contains(&out[p]) {
            continue;
        }
        let q =
            (0..out.len()).find(|&i| i >= FRONT_PER_DAY && i < out.len() - FRONT_PER_DAY && !last.contains(&out[i]));
        if let Some(q) = q {
            out.swap(p, q);
        }
    }
    out
}

/// `frontLanes`: the provinces stirred on game day `day`, ascending.
pub fn front_lanes(day: f64) -> Vec<i64> {
    if !is_safe_integer(day) || day < 0.0 {
        return Vec::new();
    }
    let o = cycle_order((day / FRONT_CYCLE_DAYS).floor());
    let i = ((day % FRONT_CYCLE_DAYS) as usize) * FRONT_PER_DAY;
    let mut v = o[i..i + FRONT_PER_DAY].to_vec();
    v.sort_unstable();
    v
}

/// `frontStands`: every lane outside the fronts stands; a province on its turn.
pub fn front_stands(day: f64, lane: f64) -> bool {
    !FRONT_PROVINCES.iter().any(|&p| p as f64 == lane) || front_lanes(day).iter().any(|&p| p as f64 == lane)
}
