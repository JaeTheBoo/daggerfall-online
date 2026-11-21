//! The fronts' turn, ported from `src/net/frontLaw.js` (and src/net/wire.js's shared clock) for the Hollows' rise bound
//! alone: which provinces stand their events on a game day.

pub use crate::gate::clock::{
    front_day_of_minute, front_lanes, front_stands, shared_classic_minutes, wall_ms_for_classic_minutes,
    FRONT_DAY_MINUTES, FRONT_PER_DAY, ONLINE_EPOCH_MS,
};

/// The days in which every province stirs once.
const FRONT_CYCLE_DAYS: f64 = 4.0;

/// mulberry32's draw from its advanced state.
pub(crate) fn mulberry(a: u32) -> f64 {
    let mut t = a;
    t = (t ^ (t >> 15)).wrapping_mul(t | 1);
    t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
    f64::from(t ^ (t >> 14)) / 4_294_967_296.0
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
