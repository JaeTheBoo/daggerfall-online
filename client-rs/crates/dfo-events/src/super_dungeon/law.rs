//! The Super Dungeon's law as the client reads it, ported from `src/net/superDungeon/sdLaw.js`: a record's phase, the
//! lane a slot is on, the slot's rolls and name, the realm's room keys and the chat's words.
//!
//! The director's moves (`sdFirst`, `sdRise`, `sdFind`, `sdEnter`, `sdFell`, `sdGone`, `sdDue`, `pickSdRegion`,
//! `sdFindBelieved`, `sdNearSite`) and the realm's raise law (`sdDownWord`, `sdMayRaise`) run on the hub and the
//! realm alone; they are not here.

use serde::{Deserialize, Serialize};

use super::front;

/// The hub's record of one Hollow (net/wire.js `SdRecord`): its slot, its phase word, its region, when it rose, when it
/// fades unbeaten, when the next may rise, and what its finding, entering and fall stamped.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SdRecord {
    pub s: f64,
    pub ph: String,
    #[serde(default)]
    pub r: f64,
    #[serde(default)]
    pub at: f64,
    #[serde(default)]
    pub until: f64,
    #[serde(default)]
    pub next: f64,
    #[serde(rename = "foundAt", default, skip_serializing_if = "Option::is_none")]
    pub found_at: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fb: Option<String>,
    #[serde(rename = "inAt", default, skip_serializing_if = "Option::is_none")]
    pub in_at: Option<f64>,
    #[serde(rename = "fellAt", default, skip_serializing_if = "Option::is_none")]
    pub fell_at: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub top: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<f64>,
}

/// net/wire.js `SD_LANE_SPAN`: lane `t`'s slots are `t * SD_LANE_SPAN + 1`, `+ 2` ...
pub const SD_LANE_SPAN: f64 = 10_000_000.0;
/// net/wire.js `SITE_EVENT_LANES`: the lanes that keep a Hollow.
pub const SD_LANES: [f64; 9] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0];
/// The lane slot `s` is on.
pub fn sd_lane_of(s: f64) -> f64 {
    (s / SD_LANE_SPAN).floor()
}
/// Does lane `lane` keep a Hollow?
pub fn sd_lane_open(lane: f64) -> bool {
    SD_LANES.contains(&lane)
}

/// How long a Hollow stands unbeaten before it fades, real ms (two days).
pub const SD_LIFETIME_MS: f64 = 48.0 * 3600.0 * 1000.0;
/// How long the realm and the Hollow stand after the kill, real ms.
pub const SD_COLLAPSE_MS: f64 = 3.0 * 60.0 * 1000.0;
/// The rest between one Hollow's end and the next one's rise, real ms.
pub const SD_COOLDOWN_MS: f64 = 2.0 * 3600.0 * 1000.0;
/// A hub with no record waits this long before the first rise.
pub const SD_FIRST_RISE_MS: f64 = 10.0 * 60.0 * 1000.0;
/// How long past a found Hollow's `until` the hub waits before it says the fade.
pub const SD_FADE_GRACE_MS: f64 = 15_000.0;
/// Distinct verified accounts a region needs for the census to choose it.
pub const SD_CENSUS_MIN: f64 = 2.0;
/// The regions no Hollow can rise in: no city, town or village to rise by. 31 is the sea's.
pub const SD_TOWNLESS_REGIONS: [i32; 19] = [2, 3, 4, 6, 7, 8, 10, 12, 13, 14, 15, 24, 25, 27, 28, 29, 30, 31, 61];
/// The one salt every client and the relay roll a Hollow's choices with.
pub const SD_SALT: u32 = 0x5d01;
/// How near its pixel's centre a finder must stand for the relay to believe the find, metres.
pub const SD_FOUND_RADIUS_M: f64 = 160.0;
/// How near the Hollow's door a player stands to find it, metres, and how often a finder says it again.
pub const SD_FOUND_NEAR_M: f64 = 25.0;
pub const SD_FOUND_RESEND_MS: f64 = 15_000.0;
/// The Hollows that stand past the Bay at once, at most (net/frontLaw.js `FRONT_PER_DAY`).
pub const SD_FRONT_HOLLOWS: usize = front::FRONT_PER_DAY;

/// Where a record's Hollow stands in its life at `now`: its own phase word until its time runs out, then `gone`.
pub fn sd_phase(rec: Option<&SdRecord>, now: f64) -> &str {
    let Some(rec) = rec else { return "gone" };
    if rec.s == 0.0 || rec.s.is_nan() || rec.ph == "gone" {
        return "gone";
    }
    if let Some(fell) = rec.fell_at {
        return if now < fell + SD_COLLAPSE_MS { "fell" } else { "gone" };
    }
    if now < rec.until {
        &rec.ph
    } else {
        "gone"
    }
}
/// Does the Hollow stand in the world in this phase?
pub fn sd_stands(phase: &str) -> bool {
    matches!(phase, "risen" | "found" | "fell")
}
/// Is it on the map for everyone (found, and not yet gone)?
pub fn sd_marked(phase: &str) -> bool {
    matches!(phase, "found" | "fell")
}

/// The first instant from `now` on at which lane `lane` may raise a Hollow (net/frontLaw.js's turn).
pub fn sd_front_from(now: f64, lane: f64) -> f64 {
    let day = front::front_day_of_minute(front::shared_classic_minutes(now));
    let next = front::front_next_day(day, lane);
    if next == day {
        now
    } else {
        front::wall_ms_for_classic_minutes(next * front::FRONT_DAY_MINUTES).ceil() + 1.0
    }
}
fn standing_past(recs: &[Option<SdRecord>], now: f64, lane: f64) -> Vec<&SdRecord> {
    recs.iter()
        .flatten()
        .filter(|r| sd_lane_of(r.s) > 0.0 && sd_lane_of(r.s) != lane && sd_stands(sd_phase(Some(r), now)))
        .collect()
}
/// The earliest a record's lane may raise its next Hollow, from `now` on: its rest, its province's turn and a free
/// place past the Bay among `recs` (every lane's record). A bound, never a promise.
pub fn sd_rise_not_before(rec: &SdRecord, now: f64, recs: &[Option<SdRecord>]) -> f64 {
    use crate::js::JsMath;
    let lane = sd_lane_of(rec.s);
    let mut t = rec.next.js_max(now);
    let mut step = 0;
    while lane > 0.0 && step < 16 {
        t = sd_front_from(t, lane);
        let standing = standing_past(recs, t, lane);
        if standing.len() < SD_FRONT_HOLLOWS {
            return t;
        }
        t = standing
            .iter()
            .map(|r| r.fell_at.map_or(r.until, |f| f + SD_COLLAPSE_MS))
            .fold(f64::INFINITY, |m, x| m.js_min(x));
        step += 1;
    }
    t
}

/// The gate's one mix (net/gate/gateLaw.js `gateHash`), each number taken `>>> 0`.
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
/// Roll `k` of slot `s`, a whole number in [0, 2^32).
pub fn sd_roll(s: f64, k: f64) -> u32 {
    gate_hash(&[f64::from(SD_SALT), s, k])
}

/// What a Hollow is called, by its slot's roll; `{city}` is the city it stands by.
pub const SD_NAMES: [&str; 8] = [
    "The Brass Hollow",
    "The Stopped Bell",
    "The Unwound Halls",
    "The Clockless Deep",
    "The Hour's Wound",
    "The Splintered Keep",
    "The Last Bell of {city}",
    "The Hollow Under {city}",
];
/// A slot's name, with its city (or none: a name that needs a city falls back to the first bare one).
pub fn sd_name_of(s: f64, city: &str) -> String {
    let name = SD_NAMES[(sd_roll(s, 2.0) % SD_NAMES.len() as u32) as usize];
    if !name.contains("{city}") {
        return name.to_string();
    }
    if city.is_empty() {
        SD_NAMES[0].to_string()
    } else {
        name.replacen("{city}", city, 1)
    }
}

/// A shared Hour's seats, and how many shared Hours a slot opens at most.
pub const SD_PUB_SEATS: f64 = 40.0;
pub const SD_PUB_MAX: f64 = 64.0;

/// `p(?:0|[1-9]\d?)`: a shared Hour's owner's shape.
fn pub_shape(o: &str) -> bool {
    let Some(d) = o.strip_prefix('p') else { return false };
    let b = d.as_bytes();
    match b.len() {
        1 => b[0].is_ascii_digit(),
        2 => (b'1'..=b'9').contains(&b[0]) && b[1].is_ascii_digit(),
        _ => false,
    }
}
/// A party's owner digest: sixteen lowercase hex digits.
fn digest_shape(o: &str) -> bool {
    o.len() == 16 && o.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
/// The shared Hour `n`'s owner, or None.
pub fn sd_pub_owner(n: f64) -> Option<String> {
    (crate::js::is_safe_integer(n) && (0.0..SD_PUB_MAX).contains(&n)).then(|| format!("p{}", n as i64))
}
/// Is `o` a shared Hour's owner?
pub fn is_sd_pub_owner(o: &str) -> bool {
    pub_shape(o) && o[1..].parse::<f64>().is_ok_and(|n| n < SD_PUB_MAX)
}
/// A realm room's key for slot `s` and its owner, or None.
pub fn sd_room_key(s: f64, owner: &str) -> Option<String> {
    let ok = crate::js::is_safe_integer(s)
        && s > 0.0
        && (digest_shape(owner) || pub_shape(owner))
        && (!owner.starts_with('p') || is_sd_pub_owner(owner));
    ok.then(|| format!("sd:{}.{owner}", s as i64))
}
/// `sd:<slot>.<owner>` parsed: the slot's digits and the owner.
fn room_parts(key: &str) -> Option<(&str, &str)> {
    let rest = key.strip_prefix("sd:")?;
    let (slot, owner) = rest.split_once('.')?;
    let sb = slot.as_bytes();
    let slot_ok =
        !sb.is_empty() && sb.len() <= 9 && (b'1'..=b'9').contains(&sb[0]) && sb.iter().all(u8::is_ascii_digit);
    (slot_ok && (digest_shape(owner) || pub_shape(owner))).then_some((slot, owner))
}
/// Is `key` a realm room's?
pub fn is_sd_room(key: &str) -> bool {
    room_parts(key).is_some_and(|(_, o)| !o.starts_with('p') || is_sd_pub_owner(o))
}
/// The slot a realm room is for, or None.
pub fn sd_slot_of_room(key: &str) -> Option<f64> {
    room_parts(key).and_then(|(s, _)| s.parse().ok())
}
/// The owner a realm room is for, or None.
pub fn sd_owner_of_room(key: &str) -> Option<&str> {
    room_parts(key).map(|(_, o)| o)
}

/// The Bay's own name in a line.
pub const SD_BAY_NAME: &str = "the Iliac Bay";
/// Where an Abyss Dungeon stands, in a line: near its city, else in its region, else its province, else the Bay.
pub fn sd_where(near: &str, region: &str, province: &str) -> String {
    if !near.is_empty() {
        format!("near {near}")
    } else if !region.is_empty() {
        format!("in the {region} region")
    } else if !province.is_empty() {
        format!("in {province}")
    } else {
        format!("near {SD_BAY_NAME}")
    }
}
/// The chat's word of a find.
pub fn sd_found_line(who: &str, near: &str, region: &str, province: &str) -> String {
    format!("{who} has found an Abyss Dungeon {}!", sd_where(near, region, province))
}
/// A Hollow's name inside a sentence: its article small.
pub fn sd_name_in(name: &str) -> String {
    match name.strip_prefix("The ") {
        Some(rest) => format!("the {rest}"),
        None => name.to_string(),
    }
}
/// The chat's word of a kill: the top fighter and how many others.
pub fn sd_fell_line(top: &str, n: f64, name: &str) -> String {
    if n > 1.0 {
        let others = if n == 2.0 { "other" } else { "others" };
        format!(
            "{top} and {} {others} broke the Hour in {}. It collapses.",
            crate::js::num_str(n - 1.0),
            sd_name_in(name)
        )
    } else {
        format!("{top} broke the Hour in {}. It collapses.", sd_name_in(name))
    }
}
/// The chat's word of a fade unbeaten.
pub fn sd_fade_line(name: &str) -> String {
    format!("The Hour closes over {}, unbroken.", sd_name_in(name))
}
pub const SD_CAST_OUT_LINE: &str = "The Hour closes, and the Abyss Dungeon folds in on itself behind you.";
/// The Rift's refusals.
pub const SD_NO_RIFT: &str = "The Rift will not take you yet.";
pub const SD_NO_CLOSED: &str = "The Hour has closed.";
pub const SD_NO_FULL: &str = "The Hour is full.";
pub const SD_NO_FALLEN: &str = "The Hour will not take you back.";
/// The realm's window for a friend's Resurrect, ms, and how near the body the raiser stands, metres.
pub const SD_REZ_MS: f64 = 70_000.0;
pub const SD_REZ_REACH_M: f64 = 10.0;
