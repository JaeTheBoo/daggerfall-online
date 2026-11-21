//! The serpent's law, ported from `src/net/serpent/serpentLaw.js`: when it rises (a function of the shared clock),
//! its phases, countdowns and rolls, the site's name and ring, the bosses and the chat's lines. With it the hoard's
//! one number (`src/net/serpent/serpentHoardLaw.js SERPENT_EMBERS`).
//!
//! Full paths of the JS this module ports: `src/net/serpent/serpentHoardLaw.js`.

use serde::Serialize;
use serde_json::Value;

use crate::js::{is_safe_integer, num_str, round, JsMath};
use crate::starfall::law::{gate_hash, shared_classic_minutes, PIXEL_M};
use dfo_motor::jsmath::{cos, sin, sqrt};

pub const SERPENT_DAY_MINUTES: f64 = 1440.0;
pub const SERPENT_OMEN_MINUTE: f64 = 2.0 * 60.0;
pub const SERPENT_RISE_MINUTE: f64 = 5.0 * 60.0;
pub const SERPENT_SEAL_MINUTE: f64 = 8.0 * 60.0;
pub const SERPENT_SOUND_MINUTE: f64 = 10.0 * 60.0;
pub const SERPENT_EVERY_DAYS: f64 = 2.0;
pub const SERPENT_DAY_PHASE: f64 = 1.0;
pub const SERPENT_SURFACE_MS: f64 = 12_000.0;
pub const SERPENT_DIVE_MS: f64 = 15_000.0;
pub const SERPENT_SALT: f64 = 24186.0; // 0x5e7a
/// The Deadlands Embers a serpent's receipt pays.
pub const SERPENT_EMBERS: f64 = 1.0;

use crate::gate::clock::wall_ms_for_classic_minutes;

/// The game day a relay instant stands in.
pub fn serpent_day_at(now_ms: f64) -> f64 {
    (shared_classic_minutes(now_ms) / SERPENT_DAY_MINUTES).floor()
}
/// Does game day `day` hold a serpent?
pub fn is_serpent_day(day: f64) -> bool {
    is_safe_integer(day) && day >= 0.0 && day % SERPENT_EVERY_DAYS == SERPENT_DAY_PHASE
}

/// A serpent's instants, relay-clock ms.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SerpentTimes {
    pub day: f64,
    pub omen_at: f64,
    pub rise_at: f64,
    pub seal_at: f64,
    pub sound_at: f64,
}
pub fn serpent_times(day: f64) -> SerpentTimes {
    let base = day * SERPENT_DAY_MINUTES;
    let at = |minute: f64| round(wall_ms_for_classic_minutes(base + minute));
    SerpentTimes {
        day,
        omen_at: at(SERPENT_OMEN_MINUTE),
        rise_at: at(SERPENT_RISE_MINUTE),
        seal_at: at(SERPENT_SEAL_MINUTE),
        sound_at: at(SERPENT_SOUND_MINUTE),
    }
}
/// The serpent the clock is about: today's until it has gone, else the next serpent day's. None for a clock the JS
/// would loop on forever (not finite, or past the safe integers).
pub fn serpent_at(now_ms: f64) -> Option<SerpentTimes> {
    let mut day = serpent_day_at(now_ms);
    if !is_safe_integer(day) {
        return None;
    }
    if is_serpent_day(day) && now_ms < serpent_times(day).sound_at + SERPENT_DIVE_MS {
        return Some(serpent_times(day));
    }
    day += 1.0;
    while !is_serpent_day(day) {
        if !is_safe_integer(day) || day > 9_007_199_254_740_990.0 {
            return None;
        }
        day += 1.0;
    }
    Some(serpent_times(day))
}

pub const SERPENT_PHASES: [&str; 8] = ["quiet", "omen", "rising", "hunt", "late", "slain", "sounding", "gone"];
/// Where a serpent stands in its life at `now_ms`; `fell_at` (the relay's word of the kill) ends it early.
pub fn serpent_phase(t: Option<&SerpentTimes>, now_ms: f64, fell_at: Option<f64>) -> &'static str {
    let Some(t) = t else { return "quiet" };
    if !now_ms.is_finite() {
        return "quiet";
    }
    let fell = fell_at.filter(|f| f.is_finite() && *f >= t.rise_at && *f < t.sound_at);
    let end = fell.unwrap_or(t.sound_at);
    if now_ms >= end + SERPENT_DIVE_MS {
        "gone"
    } else if now_ms >= end {
        if fell.is_some() {
            "slain"
        } else {
            "sounding"
        }
    } else if now_ms >= t.seal_at {
        "late"
    } else if now_ms >= t.rise_at + SERPENT_SURFACE_MS {
        "hunt"
    } else if now_ms >= t.rise_at {
        "rising"
    } else if now_ms >= t.omen_at {
        "omen"
    } else {
        "quiet"
    }
}
pub fn serpent_swims(phase: &str) -> bool {
    matches!(phase, "rising" | "hunt" | "late" | "slain" | "sounding")
}
pub fn serpent_marked(phase: &str) -> bool {
    phase != "quiet" && phase != "gone"
}
/// May a player join the fight now: from the rising until it dives.
pub fn serpent_admits(day: f64, now_ms: f64) -> bool {
    let t = serpent_times(day);
    is_serpent_day(day) && now_ms >= t.rise_at && now_ms < t.sound_at
}
/// May a fighter already in it be in it now: from the rising until it has gone.
pub fn serpent_holds(day: f64, now_ms: f64) -> bool {
    let t = serpent_times(day);
    is_serpent_day(day) && now_ms >= t.rise_at && now_ms < t.sound_at + SERPENT_DIVE_MS
}

/// A countdown: to its rising (`rise`) or its dive (`sound`), ms.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Countdown {
    pub to: &'static str,
    pub ms: f64,
}
pub fn serpent_countdown(t: Option<&SerpentTimes>, now_ms: f64, phase: Option<&str>) -> Option<Countdown> {
    let t = t?;
    let phase = phase.unwrap_or_else(|| serpent_phase(Some(t), now_ms, None));
    match phase {
        "omen" => Some(Countdown { to: "rise", ms: (t.rise_at - now_ms).js_max(0.0) }),
        "rising" | "hunt" | "late" => Some(Countdown { to: "sound", ms: (t.sound_at - now_ms).js_max(0.0) }),
        _ => None,
    }
}
/// "4m 07s", "9s": the seconds rounded up.
pub fn serpent_clock(ms: f64) -> String {
    let s = ((if ms.is_finite() { ms } else { 0.0 }) / 1000.0).ceil().js_max(0.0);
    if s < 60.0 {
        format!("{}s", num_str(s))
    } else {
        format!("{}m {:0>2}s", num_str((s / 60.0).floor()), num_str(s % 60.0))
    }
}
/// "rises in 4m 07s", "dives in 6m 12s".
pub fn serpent_countdown_words(cd: Option<&Countdown>) -> Option<String> {
    cd.map(|cd| format!("{} in {}", if cd.to == "rise" { "rises" } else { "dives" }, serpent_clock(cd.ms)))
}

/// Roll `k` of a serpent's day, in [0, 2^32).
pub fn serpent_roll(day: f64, k: f64) -> u32 {
    gate_hash(&[SERPENT_SALT, day, k])
}
fn unit(day: f64, k: f64) -> f64 {
    f64::from(serpent_roll(day, k)) / 4_294_967_296.0
}
pub const SERPENT_LANE_TRIES: usize = 24;
pub const SERPENT_SITE_LAW: f64 = 2.0;
/// A lane's score on a day, off its two ends' world keys (rendezvous hashing).
pub fn serpent_lane_score(day: f64, ka: f64, kb: f64) -> u32 {
    gate_hash(&[SERPENT_SALT, day, 100.0, ka, kb])
}
pub const SERPENT_ALONG: [f64; 2] = [0.3, 0.7];
pub fn serpent_along_at(day: f64, ka: f64, kb: f64) -> f64 {
    SERPENT_ALONG[0]
        + (f64::from(gate_hash(&[SERPENT_SALT, day, 200.0, ka, kb])) / 4_294_967_296.0)
            * (SERPENT_ALONG[1] - SERPENT_ALONG[0])
}
/// The way it first swims as it rises, radians about y.
pub fn serpent_rise_yaw(day: f64) -> f64 {
    unit(day, 7.0) * 2.0 * std::f64::consts::PI
}

pub const SERPENT_NATIVE_PER_M: f64 = 40.0;
/// A site's name: its native point to the whole unit.
pub fn serpent_site_key(sx: f64, sz: f64) -> String {
    format!("{},{}", num_str(round(sx)), num_str(round(sz)))
}
/// Do two sites (their native points) name one fight?
pub fn same_serpent_site(a: Option<(f64, f64)>, b: Option<(f64, f64)>) -> bool {
    match (a, b) {
        (Some((ax, az)), Some((bx, bz))) => {
            [ax, az, bx, bz].iter().all(|v| v.is_finite()) && serpent_site_key(ax, az) == serpent_site_key(bx, bz)
        }
        _ => false,
    }
}

pub const SERPENT_RING_PIXELS: f64 = 3.0;
pub const SERPENT_RING_SHIFT_PIXELS: f64 = 1.2;
/// The omen's ring in map pixels (y south), its centre pulled off the site's pixel `(gx, gy)`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Ring {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub gx: f64,
    pub gy: f64,
}
pub fn serpent_ring(day: f64, sx: f64, sz: f64) -> Ring {
    let gx = sx / (PIXEL_M * SERPENT_NATIVE_PER_M);
    // BAY-OWN: the serpent sails the Bay's own map, its y flipped about the Bay's 500 rows.
    let gy = 500.0 - sz / (PIXEL_M * SERPENT_NATIVE_PER_M);
    let a = unit(day, 8.0) * 2.0 * std::f64::consts::PI;
    let r = sqrt(unit(day, 9.0)) * SERPENT_RING_SHIFT_PIXELS;
    Ring { cx: gx + cos(a) * r, cy: gy + sin(a) * r, r: SERPENT_RING_PIXELS, gx, gy }
}

/// A serpent that may rise.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Boss {
    pub id: &'static str,
    pub name: &'static str,
    pub title: &'static str,
    pub nick: &'static str,
}
pub const SERPENT_BOSSES: [Boss; 1] =
    [Boss { id: "sethrakul", name: "Sethrakul", title: "the Shed-Skin of Satakal", nick: "the Old Coil" }];
pub fn serpent_boss_of(day: f64) -> &'static Boss {
    &SERPENT_BOSSES[serpent_roll(day, 5.0) as usize % SERPENT_BOSSES.len()]
}
/// A boss by its id, or the first.
pub fn serpent_boss_by_id(id: &str) -> &'static Boss {
    SERPENT_BOSSES.iter().find(|b| b.id == id).unwrap_or(&SERPENT_BOSSES[0])
}

pub fn sighting_line(near: &str, at: &str, boss: &str) -> String {
    format!("Bells ring in the harbors: a great serpent is sighted off {near}. {boss} rises at {at} your time.")
}
pub fn rising_line(near: &str, boss: &str, left: &str) -> String {
    format!("{boss} rises off {near}. It dives in {left}. Sail out and join the fight.")
}
pub fn seal_line(near: &str, boss: &str, at: &str) -> String {
    format!(
        "A storm breaks over {boss}'s waters off {near}, but every ship may still join the fight. It dives at {at} your time."
    )
}
pub fn sound_line(near: &str, boss: &str) -> String {
    format!("{boss} dives off {near} and is gone into the deep.")
}
/// The kill as the whole world hears it; `top` the names (non-empty strings kept).
pub fn slain_line(near: &str, boss: &str, top: &Value) -> String {
    let names: Vec<&str> = top
        .as_array()
        .map(|a| a.iter().filter_map(Value::as_str).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    let by = match names.len() {
        0 => String::new(),
        1 => names[0].to_string(),
        n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
    };
    let off = if near.is_empty() { String::new() } else { format!(" off {near}") };
    let by = if by.is_empty() { by } else { format!(" by {by}") };
    format!("{boss} is slain{off}{by}. Its hoard goes to the ships that fought it.")
}

pub const SERPENT_BRAIN_V: f64 = 3.0;
pub const SERPENT_BRAIN_MIN: f64 = 3.0;
