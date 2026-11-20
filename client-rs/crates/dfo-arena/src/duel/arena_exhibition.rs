//! The hour's exhibition as law: the schedule, the draw of the hour's pair and the bout's id, the same on every screen
//! and on the relay. Ported from `src/net/arena/arenaExhibition.js`; the relay's door rules (`exhibitionOpening`,
//! `exhibitionAdmits`) are the relay's.
use serde::{Deserialize, Serialize};

use super::arena_law::{ARENA_BEAST_TIER, ARENA_LADDER_SPEC, ARENA_TIER_BOUTS};
use super::js;

/// `EXHIBITION_START_MINUTES`: the last minute of the hour by which the bout may still begin.
pub const EXHIBITION_START_MINUTES: f64 = 20.0;
/// `EXHIBITION_HOURS`: the hours an exhibition is fought.
pub const EXHIBITION_HOURS: [f64; 14] =
    [8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0];
/// `ARENA_SEED`: the schedule's seed.
pub const ARENA_SEED: u32 = 0x4152_4e32;
/// `EXHIBITION_KEPT_HOURS`: how many hours back an exhibition's room stands.
pub const EXHIBITION_KEPT_HOURS: i64 = 24;

/// `arenaHash`: a 32-bit mix of a number and a salt.
pub fn arena_hash(n: f64, salt: f64) -> u32 {
    let a = (js::to_int32(n) as u32 ^ ARENA_SEED).wrapping_mul(0x9e37_79b1) as i32;
    let b = (js::to_int32(salt).wrapping_add(1) as u32).wrapping_mul(0x85eb_ca6b) as i32;
    let mut s = js::to_uint32(f64::from(a) + f64::from(b));
    if s == 0 {
        s = 1;
    }
    for _ in 0..4 {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
    }
    s
}

/// The game hour an absolute game minute falls in (`hourIndexOf`).
pub fn hour_index_of(game_minutes: f64) -> f64 {
    let m = if game_minutes.is_nan() { 0.0 } else { game_minutes.max(0.0) };
    (m / 60.0).floor()
}

/// mulberry32, the port's one seeded die.
// shortcut: private copy of src/systems/wind/wind.js:seededRng (owned by another crate's port), dedupe at merge.
pub(crate) fn seeded_rng(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b_79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// One fighter of the hour's pair.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExFighter {
    /// Its mobile.
    pub mobile: i64,
    /// Its level (None: a monster's own).
    pub level: Option<i64>,
}

/// The hour's exhibition (`exhibitionFor`'s answer).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Exhibition {
    /// The hour since the epoch.
    pub hour: f64,
    /// Its seed.
    pub seed: u32,
    /// The tier its pair is drawn from.
    pub tier: i64,
    /// The pair.
    pub opponents: [ExFighter; 2],
    /// Its call, game minutes.
    pub starts_at: f64,
    /// It may still begin.
    pub open: bool,
    /// A beast against a beast.
    pub beasts: bool,
}

/// `exhibitionFor`: the exhibition of the hour holding `game_minutes`, or None for an hour the gates are shut.
pub fn exhibition_for(game_minutes: f64) -> Option<Exhibition> {
    let hour = hour_index_of(game_minutes);
    let hod = hour % 24.0;
    if !EXHIBITION_HOURS.contains(&hod) {
        return None;
    }
    let seed = arena_hash(hour, 1.0);
    let mut rng = seeded_rng(seed);
    let tier = (rng() * 8.0).floor() as usize;
    let pool: Vec<ExFighter> = ARENA_LADDER_SPEC[tier][..ARENA_TIER_BOUTS as usize]
        .iter()
        .map(|b| ExFighter { mobile: b[0].0, level: b[0].1 })
        .collect();
    let i = (rng() * pool.len() as f64).floor() as usize;
    let mut j = (rng() * (pool.len() - 1) as f64).floor() as usize;
    if j >= i {
        j += 1;
    }
    let m = if game_minutes.is_nan() { 0.0 } else { game_minutes.max(0.0) };
    let minute = m - hour * 60.0;
    Some(Exhibition {
        hour,
        seed,
        tier: tier as i64,
        opponents: [pool[i].clone(), pool[j].clone()],
        starts_at: hour * 60.0,
        open: minute < EXHIBITION_START_MINUTES,
        beasts: tier as i64 == ARENA_BEAST_TIER,
    })
}

/// `exhibitionBoutId`: the hour's seed and the hour, eight hex each.
pub fn exhibition_bout_id(hour: f64) -> String {
    let h = if hour.is_nan() { 0.0 } else { hour.floor() };
    format!("{:08x}{:08x}", arena_hash(hour, 1.0), js::to_uint32(h))
}
