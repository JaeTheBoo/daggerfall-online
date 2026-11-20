//! Starfall's law as the page reads it, ported from `src/net/starfall/starfallLaw.js`: the festival window, each
//! night's three stars and their clock, the lanes, the star's rolls and spot, the waves' and the circle's numbers,
//! the light, the phases and the kill tag. With it the few leaves it stands on: the festival's calendar
//! (`net/festivalLaw.js`), the provinces' fronts (`net/frontLaw.js`), the gate's hash and game day (`net/gate/gateLaw.js`)
//! and the shared clock (`net/wire.js sharedClassicMinutes`). The ledger's stepping and folding are the relay's.

use crate::js::{to_int32, JsMath};
use dfo_motor::jsmath::{cos, sin};

/// The Witches' Festival of 2026: `[from, to)` UTC ms.
pub const FESTIVALS: [(f64, f64); 1] = [(1_792_454_400_000.0, 1_794_096_000_000.0)];
/// Is a festival open at `now_ms`? Starfall runs only then.
pub fn starfall_runs(now_ms: f64) -> bool {
    now_ms.is_finite() && FESTIVALS.iter().any(|(a, b)| now_ms >= *a && now_ms < *b)
}

/// The shared clock: the world's classic minute at a relay instant.
pub fn shared_classic_minutes(now_ms: f64) -> f64 {
    523_530.0 + (now_ms - 1_789_344_000_000.0) * (12.0 / 60.0 / 1000.0)
}

/// `gateHash`: FNV-style mixing of each number's `>>> 0`.
pub fn gate_hash(ns: &[f64]) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for &n in ns {
        h ^= crate::js::to_uint32(n);
        h = h.wrapping_mul(0x0100_0193);
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
    }
    h
}
/// The game day a relay instant stands in on lane `lane` (each lane's days run 144 minutes behind the last's).
pub fn game_day_at(now_ms: f64, lane: f64) -> f64 {
    ((shared_classic_minutes(now_ms) - lane * 144.0) / 1440.0).floor()
}
/// A map pixel's side, metres, and how far from its centre a site's spot may stand.
pub const PIXEL_M: f64 = 819.2;
pub const GATE_SPOT_SPREAD_M: f64 = 200.0;
pub const PIXEL_UNITS: f64 = 32768.0;

/// The provinces that take turns, two a game day.
pub const FRONT_PROVINCES: [f64; 8] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
const FRONT_PER_DAY: usize = 2;
const FRONT_CYCLE_DAYS: f64 = 4.0;
const FRONT_SALT: u32 = 0x4652_4f4e;
fn drawn_order(c: f64) -> [f64; 8] {
    let mut a = (to_int32(c) as u32).wrapping_mul(0x9e37_79b1) ^ FRONT_SALT;
    let mut random = move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    };
    let mut out = FRONT_PROVINCES;
    for i in (1..out.len()).rev() {
        let j = (random() * (i as f64 + 1.0)).floor() as usize;
        out.swap(i, j);
    }
    out
}
fn cycle_order(c: f64) -> [f64; 8] {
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
        let q = (FRONT_PER_DAY..out.len() - FRONT_PER_DAY).find(|&i| !last.contains(&out[i]));
        if let Some(q) = q {
            out.swap(p, q);
        }
    }
    out
}
/// The provinces stirred on game day `day`, ascending; none for a day that is no whole day.
pub fn front_lanes(day: f64) -> Vec<f64> {
    if !crate::js::is_safe_integer(day) || day < 0.0 {
        return Vec::new();
    }
    let o = cycle_order((day / FRONT_CYCLE_DAYS).floor());
    let i = ((day % FRONT_CYCLE_DAYS) as usize) * FRONT_PER_DAY;
    let mut l = o[i..i + FRONT_PER_DAY].to_vec();
    l.sort_by(f64::total_cmp);
    l
}
/// Does lane `lane` stand its events on game day `day`?
pub fn front_stands(day: f64, lane: f64) -> bool {
    !FRONT_PROVINCES.contains(&lane) || front_lanes(day).contains(&lane)
}

pub const STAR_HOUR_MS: f64 = 3_600_000.0;
/// Each star's landing, ms from its night's midnight.
pub const STAR_FALLS_MS: [f64; 3] = [-900_000.0, -450_000.0, 0.0];
pub const STAR_PER_NIGHT: f64 = 3.0;
pub const STAR_OMEN_MS: f64 = 90_000.0;
pub const STAR_STREAK_MS: f64 = 8_000.0;
pub const STAR_LIFE_MS: f64 = 900_000.0;
pub const STAR_GRACE_MS: f64 = 2_000.0;
pub const STAR_AFTER_MS: f64 = 120_000.0;
/// The night an instant stands in.
pub fn star_night_at(now_ms: f64) -> f64 {
    ((now_ms - STAR_LIFE_MS - STAR_FALLS_MS[2]) / STAR_HOUR_MS).ceil()
}
/// The theatres a night falls stars in.
pub const STAR_LANES: f64 = 10.0;
/// A star's lane, its place in its night, and the star of place `j` on `lane`.
pub fn star_lane_of(k: f64) -> f64 {
    (k / STAR_PER_NIGHT).floor()
}
pub fn star_index_of(k: f64) -> f64 {
    k - star_lane_of(k) * STAR_PER_NIGHT
}
pub fn star_of_lane(lane: f64, j: f64) -> f64 {
    lane * STAR_PER_NIGHT + j
}
/// Does a site-bound event stand on lane `lane` (every lane but Cyrodiil's 9)?
pub fn site_event_lane_open(lane: f64) -> bool {
    (0.0..=8.0).contains(&lane) && lane.trunc() == lane
}
/// Do night `n` and star `k` name a star the law can fall?
pub fn star_ok(n: f64, k: f64) -> bool {
    crate::js::is_safe_integer(n)
        && n > 0.0
        && crate::js::is_integer(k)
        && k >= 0.0
        && k < STAR_PER_NIGHT * STAR_LANES
        && site_event_lane_open(star_lane_of(k))
}

/// A star's clock: omen, streak, landing, deadline, gone (relay ms).
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct StarTimes {
    #[serde(rename = "omenAt")]
    pub omen_at: f64,
    #[serde(rename = "streakAt")]
    pub streak_at: f64,
    #[serde(rename = "fallAt")]
    pub fall_at: f64,
    #[serde(rename = "endAt")]
    pub end_at: f64,
    #[serde(rename = "goneAt")]
    pub gone_at: f64,
}
/// Star `(n, k)`'s clock. A place outside 0..2 lands at NaN, as the JS's `undefined` offset does.
pub fn star_times(n: f64, k: f64) -> StarTimes {
    let i = star_index_of(k);
    let off = if (0.0..3.0).contains(&i) && i.trunc() == i { STAR_FALLS_MS[i as usize] } else { f64::NAN };
    let fall_at = n * STAR_HOUR_MS + off;
    StarTimes {
        omen_at: fall_at - STAR_OMEN_MS,
        streak_at: fall_at - STAR_STREAK_MS,
        fall_at,
        end_at: fall_at + STAR_LIFE_MS,
        gone_at: fall_at + STAR_LIFE_MS + STAR_AFTER_MS,
    }
}
/// The front's game day a star lands on.
pub fn star_front_day(n: f64, k: f64) -> f64 {
    (shared_classic_minutes(star_times(n, k).fall_at) / 1440.0).floor()
}
/// Does star `(n, k)` fall inside the festival, on its province's turn?
pub fn star_in_window(n: f64, k: f64) -> bool {
    star_ok(n, k) && starfall_runs(star_times(n, k).fall_at) && front_stands(star_front_day(n, k), star_lane_of(k))
}
/// When an unheld star is lost: its deadline and the grace.
pub fn star_lost_at(n: f64, k: f64) -> f64 {
    star_times(n, k).end_at + STAR_GRACE_MS
}

pub const STAR_SALT: f64 = 22337.0;
/// Roll `j` of star `(n, k)`, a whole number in [0, 2^32).
pub fn star_roll(n: f64, k: f64, j: f64) -> u32 {
    gate_hash(&[STAR_SALT, n, k, j])
}
fn unit(n: f64, k: f64, j: f64) -> f64 {
    f64::from(star_roll(n, k, j)) / 4_294_967_296.0
}
/// The star's spot inside its pixel, metres from its south-west corner: `[east, north]`.
pub fn star_spot_local(n: f64, k: f64) -> [f64; 2] {
    let a = unit(n, k, 1.0) * 2.0 * std::f64::consts::PI;
    let r = unit(n, k, 2.0).sqrt() * GATE_SPOT_SPREAD_M;
    [PIXEL_M / 2.0 + cos(a) * r, PIXEL_M / 2.0 + sin(a) * r]
}
pub const STAR_UNITS_PER_M: f64 = PIXEL_UNITS / PIXEL_M;
pub const STAR_REACH_M: f64 = 60.0;
/// The bearing the streak falls along (radians from north toward east).
pub fn star_streak_bearing(n: f64, k: f64) -> f64 {
    unit(n, k, 3.0) * 2.0 * std::f64::consts::PI
}

pub const STAR_WAVES: f64 = 4.0;
pub const STAR_GATHER_MS: f64 = 10_000.0;
pub const STAR_WAVE_MAX_MS: f64 = 100_000.0;
pub const STAR_KILL_MIN_MS: f64 = 2_500.0;
/// The floor a wave's clearing passes: its `wz` foes shared among `nd` defenders, each a kill's least time.
pub fn star_clear_floor_ms(wz: f64, nd: f64) -> f64 {
    (wz.js_max(0.0) / 1f64.max(f64::from(to_int32(nd)))).ceil() * STAR_KILL_MIN_MS
}
pub const STAR_BREATH_MS: f64 = 5_000.0;
pub const STAR_MASTER_MIN_MS: f64 = 45_000.0;
pub const STAR_WAVE_MIN: f64 = 4.0;
pub const STAR_WAVE_MAX: f64 = 24.0;
pub const STAR_FOE_HEALTH: f64 = 2.0;
/// The master's circle for `n` defenders, twice on the Heart-Star.
pub fn star_circle_size(n: f64, heart: bool) -> f64 {
    let n = f64::from(to_int32(n)).max(0.0);
    (1.0 + (n / 2.0).ceil()).clamp(2.0, 5.0) * if heart { 2.0 } else { 1.0 }
}
pub const STAR_CIRCLE_AT: [f64; 2] = [2.0 / 3.0, 1.0 / 3.0];
pub const STAR_CIRCLE_SHARE: f64 = 0.25;
pub const STAR_LIGHT: f64 = 100.0;
pub const STAR_BLOW_LIGHT: f64 = 1.0;
pub const STAR_BREATH_LIGHT: f64 = 15.0;
pub const STAR_LOW_LIGHT: f64 = 25.0;
pub const STAR_BLOWS_HZ: f64 = 9.0;
pub const STAR_BLOWS_BURST: f64 = 6.0;
pub const STAR_BAND_TOPS: [f64; 2] = [8.0, 15.0];
pub const STAR_WORD_MS: f64 = 2_000.0;
pub const STAR_PRESENT_MS: f64 = 15_000.0;
pub const STAR_ORPHAN_MS: f64 = 10_000.0;
pub const STAR_ACCOUNTS_MAX: f64 = 64.0;
pub const STAR_TOP_MAX: f64 = 3.0;
pub const STAR_KILLS_WIRE_MAX: f64 = 99.0;
pub const STAR_BLOWS_WIRE_MAX: f64 = 9999.0;
pub const STAR_LEVEL_MAX: f64 = 60.0;
pub const STAR_PHASES: [&str; 7] = ["fallen", "gather", "wave", "breath", "master", "held", "lost"];
pub const P_FALLEN: f64 = 0.0;
pub const P_GATHER: f64 = 1.0;
pub const P_WAVE: f64 = 2.0;
pub const P_BREATH: f64 = 3.0;
pub const P_MASTER: f64 = 4.0;
pub const P_HELD: f64 = 5.0;
pub const P_LOST: f64 = 6.0;
pub const STAR_LOST_DARK: f64 = 1.0;
pub const STAR_LOST_DAWN: f64 = 2.0;

/// The tag of a foe of star site `(n, k, px, py)` stood for wave `w`.
pub fn star_kill_tag(n: f64, k: f64, px: f64, py: f64, w: f64) -> String {
    use crate::js::num_str;
    let w = f64::from(to_int32(w)).max(0.0);
    format!("st.{}.{}.{}.{}.{}", num_str(n), num_str(k), num_str(px), num_str(py), num_str(w))
}
/// `STAR_KILL_TAG_RE`'s parts of a kill's tag `(n, k, px, py, w)`, or None.
pub fn star_of_kill_tag(tag: &str) -> Option<[f64; 5]> {
    let parts: Vec<&str> = tag.strip_prefix("st.")?.split('.').collect();
    let widths = [6, 3, 4, 4, 3];
    if parts.len() != 5 {
        return None;
    }
    let mut out = [0.0; 5];
    for (i, p) in parts.iter().enumerate() {
        if p.is_empty() || p.len() > widths[i] || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        out[i] = p.parse().ok()?;
    }
    Some(out)
}
