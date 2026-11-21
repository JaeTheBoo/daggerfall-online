//! The two clocks a gate's law reads: the online world's shared clock (`src/net/wire.js` `sharedClassicMinutes`,
//! `wallMsForClassicMinutes`, `GATE_LANES_OPEN`) and the provinces' turns (`src/net/frontLaw.js`). Kept here, not taken
//! from dfo-travel or dfo-wire: this crate may not depend on them, and the numbers are few.

use crate::js::{is_safe_integer, to_int32};

/// src/net/wire.js `ONLINE_EPOCH_MS`: 2026-09-14T00:00:00Z.
pub const ONLINE_EPOCH_MS: f64 = 1_789_344_000_000.0;
/// src/net/wire.js `ONLINE_EPOCH_MINUTES`: the classic minute the world read then.
pub const ONLINE_EPOCH_MINUTES: f64 = 523_530.0;
/// src/net/wire.js `ONLINE_MINUTES_PER_MS`: classic minutes a real millisecond (TimeScale 12).
pub const ONLINE_MINUTES_PER_MS: f64 = 12.0 / 60.0 / 1000.0;

/// The shared clock, classic minutes, at a real instant.
pub fn shared_classic_minutes(now_ms: f64) -> f64 {
    ONLINE_EPOCH_MINUTES + (now_ms - ONLINE_EPOCH_MS) * ONLINE_MINUTES_PER_MS
}
/// The real millisecond the shared clock reads a classic minute.
pub fn wall_ms_for_classic_minutes(classic_minutes: f64) -> f64 {
    ONLINE_EPOCH_MS + (classic_minutes - ONLINE_EPOCH_MINUTES) / ONLINE_MINUTES_PER_MS
}

/// src/net/wire.js `GATE_LANES_OPEN`: the lanes whose gates stand (the Bay's and eight provinces; Cyrodiil's never).
pub const GATE_LANES_OPEN: [f64; 9] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
/// src/net/wire.js `gateLaneOpen`.
pub fn gate_lane_open(lane: f64) -> bool {
    GATE_LANES_OPEN.contains(&lane)
}

/// src/net/frontLaw.js `FRONT_PROVINCES`: the lanes that take turns.
pub const FRONT_PROVINCES: [i64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
/// The provinces stirred a game day.
pub const FRONT_PER_DAY: usize = 2;
/// The days in which every province stirs once.
pub const FRONT_CYCLE_DAYS: i64 = 4;
/// Classic minutes in a game day.
pub const FRONT_DAY_MINUTES: f64 = 1440.0;
/// The salt every machine shuffles a cycle with.
pub const FRONT_SALT: u32 = 0x4652_4f4e;

/// mulberry32 off a cycle's number and the salt.
struct CycleRandom(u32);
impl CycleRandom {
    fn new(c: f64) -> Self {
        let a = (to_int32(c).wrapping_mul(0x9e37_79b1_u32 as i32) as u32) ^ FRONT_SALT;
        CycleRandom(a)
    }
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

fn drawn_order(c: f64) -> Vec<i64> {
    let mut out = FRONT_PROVINCES.to_vec();
    let mut r = CycleRandom::new(c);
    for i in (1..out.len()).rev() {
        let j = (r.next() * (i as f64 + 1.0)).floor() as usize;
        out.swap(i, j);
    }
    out
}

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
        // JS findIndex answers -1 for none and the swap then writes index -1; a cycle of eight always finds one.
        if let Some(q) =
            (0..out.len()).find(|&i| i >= FRONT_PER_DAY && i < out.len() - FRONT_PER_DAY && !last.contains(&out[i]))
        {
            out.swap(p, q);
        }
    }
    out
}

/// src/net/frontLaw.js `frontLanes`: the provinces stirred on game day `day`, ascending.
pub fn front_lanes(day: f64) -> Vec<i64> {
    if !is_safe_integer(day) || day < 0.0 {
        return Vec::new();
    }
    let o = cycle_order((day / FRONT_CYCLE_DAYS as f64).floor());
    let i = (day % FRONT_CYCLE_DAYS as f64) as usize * FRONT_PER_DAY;
    let mut v = o[i..i + FRONT_PER_DAY].to_vec();
    v.sort_unstable();
    v
}
/// src/net/frontLaw.js `frontStands`: does lane `lane` stand its events on game day `day`?
pub fn front_stands(day: f64, lane: f64) -> bool {
    let in_front = FRONT_PROVINCES.iter().any(|&p| p as f64 == lane);
    !in_front || front_lanes(day).iter().any(|&p| p as f64 == lane)
}
/// src/net/frontLaw.js `frontDayOfMinute`.
pub fn front_day_of_minute(minute: f64) -> f64 {
    (minute / FRONT_DAY_MINUTES).floor()
}
