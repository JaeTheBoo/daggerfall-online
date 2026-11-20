//! `src/net/crewSignLaw.js`: a crew hall's recruit signed once online - the id's reading and the shared day it may
//! name. The account service holds the first sign; this is the page's half of the law both ends read.

use serde_json::Value;

/// src/net/crewSignLaw.js `CREW_SIGN_SLOTS`: the sailors a hall has each day.
pub const CREW_SIGN_SLOTS: f64 = 6.0;
/// src/net/crewSignLaw.js `CREW_SIGN_DAY_SPAN`: the days either side of the shared day a sign may name.
pub const CREW_SIGN_DAY_SPAN: f64 = 1.0;
/// src/net/crewSignLaw.js `CREW_SIGN_DAY_MAX`: the most recruits one account holds signed for one day.
pub const CREW_SIGN_DAY_MAX: u32 = 24;
/// src/net/crewSignLaw.js `CREW_SIGN_KEEP_DAYS`: how long a row is kept past its day.
pub const CREW_SIGN_KEEP_DAYS: u32 = 3;

/// src/net/wire.js `ONLINE_EPOCH_MS`: Date.UTC(2026, 8, 14).
const ONLINE_EPOCH_MS: f64 = 1_789_344_000_000.0;
/// src/net/wire.js `ONLINE_EPOCH_MINUTES`.
const ONLINE_EPOCH_MINUTES: f64 = 523_530.0;
/// src/net/wire.js `ONLINE_MINUTES_PER_MS`: twelve classic minutes a real minute.
const ONLINE_MINUTES_PER_MS: f64 = 12.0 / 60.0 / 1000.0;

/// src/net/wire.js `sharedClassicMinutes`: the shared world's classic minute at wall-clock `now_ms`.
pub fn shared_classic_minutes(now_ms: f64) -> f64 {
    ONLINE_EPOCH_MINUTES + (now_ms - ONLINE_EPOCH_MS) * ONLINE_MINUTES_PER_MS
}

/// src/net/crewSignLaw.js `crewDayAt`: the shared world's day at `now_ms`.
pub fn crew_day_at(now_ms: f64) -> f64 {
    (shared_classic_minutes(now_ms) / 1440.0).floor()
}

/// A recruit's id read (src/net/crewSignLaw.js `crewSignOf`'s answer).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrewSign {
    /// The town's map id.
    pub town: f64,
    /// The shared day.
    pub day: f64,
    /// The hall's slot, 0..6.
    pub slot: f64,
}

/// src/net/crewSignLaw.js `crewSignOf`: `town:day:slot` (1-10, 1-9 and 1 digits), or None.
pub fn crew_sign_of(id: Option<&Value>) -> Option<CrewSign> {
    let s = id?.as_str()?;
    let p: Vec<&str> = s.split(':').collect();
    let digits = |t: &str, lo: usize, hi: usize| (lo..=hi).contains(&t.len()) && t.bytes().all(|b| b.is_ascii_digit());
    if p.len() != 3 || !digits(p[0], 1, 10) || !digits(p[1], 1, 9) || !digits(p[2], 1, 1) {
        return None;
    }
    let n = |t: &str| t.parse::<f64>().unwrap_or(f64::NAN);
    let (town, day, slot) = (n(p[0]), n(p[1]), n(p[2]));
    if town > 4_294_967_295.0 || slot >= CREW_SIGN_SLOTS {
        return None;
    }
    Some(CrewSign { town, day, slot })
}

/// src/net/crewSignLaw.js `crewDayOk`: a sign's day near enough the shared day at `now_ms`.
pub fn crew_day_ok(day: f64, now_ms: f64) -> bool {
    (day - crew_day_at(now_ms)).abs() <= CREW_SIGN_DAY_SPAN
}
