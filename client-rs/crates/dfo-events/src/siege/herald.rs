//! The herald's marks, ported from `src/net/siege/siegeHerald.js`: when the Turning, the day, the hour and the five
//! minutes before a battle fall, and which is due.
//!
//! The herald itself (`createSiegeHerald`: the seats' list, the standings' read, the chat) is the host's wiring, and
//! `fightAnnouncement` reads src/net/townSeatLaw.js's words; they are not here.

use crate::super_dungeon::front::ONLINE_EPOCH_MS;

const H: f64 = 3_600_000.0;
/// src/net/townSeatLaw.js `SEAT_WEEK_MS`.
pub const SEAT_WEEK_MS: f64 = 7.0 * 24.0 * H;
/// src/net/townSeatLaw.js `SEAT_WEEK0_MS`: the first Turning.
pub const SEAT_WEEK0_MS: f64 = ONLINE_EPOCH_MS + 6.0 * 24.0 * H + 18.0 * H;
/// src/net/townSeatLaw.js `seatWeekStartMs`: when seat week `n` begins.
pub fn seat_week_start_ms(n: f64) -> f64 {
    SEAT_WEEK0_MS + n * SEAT_WEEK_MS
}
/// How long before battle is joined each mark falls, ms: the day, the hour, the five minutes.
pub const SIEGE_HERALD_BEFORE_MS: (f64, f64, f64) = (24.0 * H, H, 5.0 * 60_000.0);
/// The marks, in order.
pub const SIEGE_HERALD_MARKS: [&str; 4] = ["turning", "day", "hour", "five"];
/// How often the timer looks, ms.
pub const SIEGE_HERALD_TICK_MS: f64 = 1000.0;

/// When each mark falls for a battle of seat week `week` joined at `start_ms`, in the marks' order.
pub fn herald_marks(week: f64, start_ms: f64) -> [(&'static str, f64); 4] {
    let b = SIEGE_HERALD_BEFORE_MS;
    [("turning", seat_week_start_ms(week)), ("day", start_ms - b.0), ("hour", start_ms - b.1), ("five", start_ms - b.2)]
}
/// The latest mark passed at `now_ms` (its index), or -1: none passed yet, or battle joined.
pub fn herald_due(week: f64, start_ms: f64, now_ms: f64) -> i64 {
    if now_ms.is_nan() || start_ms.is_nan() || now_ms >= start_ms {
        return -1;
    }
    let (mut due, mut due_at) = (-1, f64::NEG_INFINITY);
    for (i, (_, at)) in herald_marks(week, start_ms).into_iter().enumerate() {
        if at <= now_ms && at >= due_at {
            due = i as i64;
            due_at = at;
        }
    }
    due
}
