//! The clocks the Timers window reads beside the world events': the seat week (`src/net/townSeatLaw.js` seatWeekOf,
//! seatPhaseOf, seasonOf, seatSeasonName, battleLengthMs, guildWords) and the arena's season (`src/net/arena/arenaLaw.js`
//! arenaSeasonOf, arenaSeasonEndsS). Only the parts eventTimerRows reads.

use dfo_motor::jsmath::max;
use serde_json::Value;

use crate::js::is_safe_integer;

/// `ONLINE_EPOCH_MS` (`net/wire.js`): 2026-09-14 00:00 UTC.
const ONLINE_EPOCH_MS: f64 = 1_789_344_000_000.0;
const H: f64 = 3_600_000.0;
/// `SEAT_WEEK_MS`.
pub const SEAT_WEEK_MS: f64 = 7.0 * 24.0 * H;
/// `SEAT_WEEK0_MS`: the first Turning, Sunday 18:00 UTC.
pub const SEAT_WEEK0_MS: f64 = ONLINE_EPOCH_MS + 6.0 * 24.0 * H + 18.0 * H;
/// `SEAT_RECKONING_MS`: the last 48 hours of a seat week.
pub const SEAT_RECKONING_MS: f64 = 2.0 * 24.0 * H;
/// `SIGN_CLOSES_MS`: rosters close this long before a battle.
pub const SIGN_CLOSES_MS: f64 = 10.0 * 60_000.0;
const SEASON_ZERO_WEEKS: f64 = 4.0;
const SEASON_WEEKS: f64 = 8.0;
const SEASON_MONTHS: [&str; 12] = [
    "Morning Star",
    "Sun's Dawn",
    "First Seed",
    "Rain's Hand",
    "Second Seed",
    "Midyear",
    "Sun's Height",
    "Last Seed",
    "Hearthfire",
    "Frostfall",
    "Sun's Dusk",
    "Evening Star",
];
/// `ARENA_SEASON_EPOCH_S`.
const ARENA_SEASON_EPOCH_S: f64 = 1_790_553_600.0;
/// `ARENA_SEASON_S`: eight weeks.
const ARENA_SEASON_S: f64 = 8.0 * 7.0 * 24.0 * 3600.0;

/// `seatWeekOf`.
pub fn seat_week_of(ms: f64) -> f64 {
    ((ms - SEAT_WEEK0_MS) / SEAT_WEEK_MS).floor()
}

/// `seatWeekStartMs`.
pub fn seat_week_start_ms(n: f64) -> f64 {
    SEAT_WEEK0_MS + n * SEAT_WEEK_MS
}

/// `seatPhaseOf(ms) === 'muster'`.
pub fn seat_muster(ms: f64) -> bool {
    !(ms - seat_week_start_ms(seat_week_of(ms)) >= SEAT_WEEK_MS - SEAT_RECKONING_MS)
}

/// `seasonOf(week, zero)`: the Season's number and its end week, or none.
pub fn season_of(week: f64, zero: Option<f64>) -> Option<(f64, f64)> {
    let zero = zero?;
    if !is_safe_integer(week) || week < zero {
        return None;
    }
    if week < zero + SEASON_ZERO_WEEKS {
        return Some((0.0, zero + SEASON_ZERO_WEEKS));
    }
    let n = 1.0 + ((week - zero - SEASON_ZERO_WEEKS) / SEASON_WEEKS).floor();
    let start = zero + SEASON_ZERO_WEEKS + (n - 1.0) * SEASON_WEEKS;
    Some((n, start + SEASON_WEEKS))
}

fn roman(mut k: f64) -> String {
    const ROMAN: [(f64, &str); 13] = [
        (1000.0, "M"),
        (900.0, "CM"),
        (500.0, "D"),
        (400.0, "CD"),
        (100.0, "C"),
        (90.0, "XC"),
        (50.0, "L"),
        (40.0, "XL"),
        (10.0, "X"),
        (9.0, "IX"),
        (5.0, "V"),
        (4.0, "IV"),
        (1.0, "I"),
    ];
    let mut out = String::new();
    for (v, s) in ROMAN {
        while k >= v {
            out.push_str(s);
            k -= v;
        }
    }
    out
}

/// `seatSeasonName(n)`.
pub fn seat_season_name(n: f64) -> Option<String> {
    if !is_safe_integer(n) || n < 0.0 {
        return None;
    }
    if n == 0.0 {
        return Some("Season 0".into());
    }
    let len = SEASON_MONTHS.len() as f64;
    let round = ((n - 1.0) / len).floor() + 1.0;
    let month = SEASON_MONTHS[((n - 1.0) % len) as usize];
    Some(format!("the Season of {month}{}", if round > 1.0 { format!(" {}", roman(round)) } else { String::new() }))
}

/// `battleLengthMs({ kind, tier })`.
pub fn battle_length_ms(kind: Option<&str>, tier: Option<&str>) -> f64 {
    let of = |k: &str| match k {
        "palace" => Some(30.0 * 60_000.0),
        "crown" => Some(45.0 * 60_000.0),
        "tourney" => Some(20.0 * 60_000.0),
        "revolt" => Some(2.0 * H),
        _ => None,
    };
    match kind {
        Some(k @ ("tourney" | "revolt")) => of(k).unwrap_or(0.0),
        _ => tier.and_then(of).unwrap_or(30.0 * 60_000.0),
    }
}

/// `guildWords(g)`: "the Iron Hand <IRN>" - a leading "the " kept lower case.
pub fn guild_words(g: &Value) -> String {
    let name = crate::board::timers::js_str(g.get("name"));
    let tag = crate::board::timers::js_str(g.get("tag"));
    let shown = match name.get(..4) {
        Some(p) if p.eq_ignore_ascii_case("the ") => format!("the {}", &name[4..]),
        _ => name,
    };
    format!("{shown} <{tag}>")
}

/// `arenaSeasonOf(nowS)`.
pub fn arena_season_of(now_s: f64) -> f64 {
    let s = if now_s.is_nan() { 0.0 } else { now_s.floor() };
    (((s - ARENA_SEASON_EPOCH_S) / ARENA_SEASON_S).floor() + 1.0).max(1.0)
}

/// `arenaSeasonEndsS(season)`.
pub fn arena_season_ends_s(season: f64) -> f64 {
    ARENA_SEASON_EPOCH_S + max(1.0, season.floor()) * ARENA_SEASON_S
}
