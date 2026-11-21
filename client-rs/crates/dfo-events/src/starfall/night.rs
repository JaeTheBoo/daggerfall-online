//! The Witches' Night and its Heart-Star, ported from `src/systems/starfall/starfallNight.js`: the sky's day of the
//! year at a night's dusk (`src/net/skyLaw.js skyClassicMinutes`, `src/systems/gameDate.js dayOfYearFromMinutes`).

use super::law::{shared_classic_minutes, star_index_of, STAR_FALLS_MS, STAR_HOUR_MS, STAR_PER_NIGHT};

/// The festival's day of the year (13 Frostfall).
pub const WITCHES_FESTIVAL_DAY: f64 = 283.0;
/// The star that is the Heart-Star on the Witches' Night: the night's last.
pub const HEART_STAR: f64 = STAR_PER_NIGHT - 1.0;

/// The sky's one segment: from this instant it runs 24 classic minutes a real minute.
const SKY_FROM_MS: f64 = 1_791_047_250_000.0;
const SKY_MINUTES_PER_MS: f64 = 24.0 / 60.0 / 1000.0;
/// The sky's clock, classic minutes, at a relay instant.
pub fn sky_classic_minutes(now_ms: f64) -> f64 {
    if now_ms >= SKY_FROM_MS {
        shared_classic_minutes(SKY_FROM_MS) + (now_ms - SKY_FROM_MS) * SKY_MINUTES_PER_MS
    } else {
        shared_classic_minutes(now_ms)
    }
}
/// `dayOfYearFromMinutes`: 1-based, a year of 360 days.
pub fn day_of_year_from_minutes(m: f64) -> f64 {
    ((m % (360.0 * 1440.0)) / 1440.0).floor() + 1.0
}
/// The sky's day of the year at night `n`'s dusk (its first star's landing).
pub fn night_day_of_year(n: f64) -> f64 {
    day_of_year_from_minutes(sky_classic_minutes(n * STAR_HOUR_MS + STAR_FALLS_MS[0]).floor())
}
/// Is night `n` the Witches' Night?
pub fn witches_night(n: f64) -> bool {
    night_day_of_year(n) == WITCHES_FESTIVAL_DAY
}
/// Is star `(n, k)` the Heart-Star: its night's last on the Witches' Night?
pub fn heart_star(n: f64, k: f64) -> bool {
    star_index_of(k) == HEART_STAR && witches_night(n)
}
