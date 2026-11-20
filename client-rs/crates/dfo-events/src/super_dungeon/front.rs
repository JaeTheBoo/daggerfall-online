//! The fronts' turn, ported from `src/net/frontLaw.js` (and net/wire.js's shared clock) for the Hollows' rise bound
//! alone: which provinces stand their events on a game day.

/// The provinces that take turns (the event lanes less the Bay's).
const FRONT_PROVINCES: [f64; 8] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
/// The provinces stirred a game day.
pub const FRONT_PER_DAY: usize = 2;
/// The days in which every province stirs once.
const FRONT_CYCLE_DAYS: f64 = 4.0;
/// Classic minutes in a game day.
pub const FRONT_DAY_MINUTES: f64 = 1440.0;
const FRONT_SALT: u32 = 0x4652_4f4e;

/// net/wire.js's shared clock: the online epoch and its pace.
pub(crate) const ONLINE_EPOCH_MS: f64 = 1_789_344_000_000.0;
const ONLINE_EPOCH_MINUTES: f64 = 523_530.0;
const ONLINE_MINUTES_PER_MS: f64 = 12.0 / 60.0 / 1000.0;
/// The shared world's classic minute at relay ms `now_ms`.
pub fn shared_classic_minutes(now_ms: f64) -> f64 {
    ONLINE_EPOCH_MINUTES + (now_ms - ONLINE_EPOCH_MS) * ONLINE_MINUTES_PER_MS
}
/// The relay ms at which the shared world reads a classic minute.
pub fn wall_ms_for_classic_minutes(m: f64) -> f64 {
    ONLINE_EPOCH_MS + (m - ONLINE_EPOCH_MINUTES) / ONLINE_MINUTES_PER_MS
}

/// mulberry32 off a cycle's number and the salt.
fn cycle_random(c: f64) -> impl FnMut() -> f64 {
    let mut a = (crate::js::to_int32(c) as u32).wrapping_mul(0x9e37_79b1) ^ FRONT_SALT;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        mulberry(a)
    }
}
/// mulberry32's draw from its advanced state.
pub(crate) fn mulberry(a: u32) -> f64 {
    let mut t = a;
    t = (t ^ (t >> 15)).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    f64::from(t ^ (t >> 14)) / 4_294_967_296.0
}
fn drawn_order(c: f64) -> Vec<f64> {
    let mut out = FRONT_PROVINCES.to_vec();
    let mut random = cycle_random(c);
    for i in (1..out.len()).rev() {
        let j = (random() * (i as f64 + 1.0)).floor() as usize;
        out.swap(i, j);
    }
    out
}
fn cycle_order(c: f64) -> Vec<f64> {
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
/// The provinces stirred on game day `day`, ascending.
fn front_lanes(day: f64) -> Vec<f64> {
    if !crate::js::is_safe_integer(day) || day < 0.0 {
        return Vec::new();
    }
    let o = cycle_order((day / FRONT_CYCLE_DAYS).floor());
    let i = ((day % FRONT_CYCLE_DAYS) as usize) * FRONT_PER_DAY;
    let mut lanes = o[i..i + FRONT_PER_DAY].to_vec();
    lanes.sort_by(f64::total_cmp);
    lanes
}
/// Does lane `lane` stand its events on game day `day`?
fn front_stands(day: f64, lane: f64) -> bool {
    !FRONT_PROVINCES.contains(&lane) || front_lanes(day).contains(&lane)
}
/// The game day a classic minute stands in.
pub fn front_day_of_minute(minute: f64) -> f64 {
    (minute / FRONT_DAY_MINUTES).floor()
}
/// The first game day from `day` on that lane `lane` stands its events.
pub fn front_next_day(day: f64, lane: f64) -> f64 {
    if !crate::js::is_safe_integer(day) || day < 0.0 {
        return day;
    }
    let mut d = day;
    while d < day + 2.0 * FRONT_CYCLE_DAYS {
        if front_stands(d, lane) {
            return d;
        }
        d += 1.0;
    }
    day
}
