//! src/systems/travel/regionChase.js: the chase words a traveller's mark carries to its region (the bands' `bd`, the raiders'
//! `sr`), which of a region's words are mine to hear, and a far chaser's word withdrawn.
//!
//! Full paths of the JS this module ports: `src/systems/travel/regionChase.js`.

use std::collections::{BTreeSet, HashMap};

use serde_json::{json, Value};

use super::bands::{BANDS_WIRE_MAX, BAND_CELL_PX, BAND_REACH_PX};

/// A chase heard from the region stands this long (two refreshes and a half; src/net/wire.js TRAV_SEND_MIN_MS is one).
pub const TRAV_BAND_HOLD_MS: f64 = 2.5 * 10_000.0;
/// The farthest a sender of band words may stand (map pixels) to be heard.
pub const REGION_BANDS_NEAR_PX: f64 = BAND_REACH_PX + BAND_CELL_PX + 1.0;
/// The farthest a sender of raider words may stand (src/systems/seaRaiders.js RAIDER_REACH_PX 12 and RAIDER_CELL_PX 6).
pub const REGION_RAIDERS_NEAR_PX: f64 = 12.0 + 6.0 + 1.0;

/// The life an id names (`Number` of its last dot's tail).
fn life_of(id: &Value) -> f64 {
    let s = crate::js::value_to_string(id);
    crate::js::string_to_number(s.rsplit('.').next().unwrap_or(""))
}

/// One word for the region: the chases first, then the spent of this life and the last, at most BANDS_WIRE_MAX.
fn region_word(word: &[Value], life: f64) -> Vec<Value> {
    let flag1 = |e: &Value| e.get(3).and_then(Value::as_f64) == Some(1.0);
    word.iter()
        .filter(|e| flag1(e))
        .chain(word.iter().filter(|e| !flag1(e) && life_of(e.get(0).unwrap_or(&Value::Null)) >= life - 1.0))
        .take(BANDS_WIRE_MAX)
        .cloned()
        .collect()
}

/// `regionChaseWords(bandWord, raidWord, bandLife, raidLife)`: `{ bd, sr }`.
pub fn region_chase_words(band_word: &[Value], raid_word: &[Value], band_life: f64, raid_life: f64) -> Value {
    json!({ "bd": region_word(band_word, band_life), "sr": region_word(raid_word, raid_life) })
}

/// `regionChaseHeard(f, me)`: the words of a region's frame from a sender near enough (`{ bd, sr }`, empty where
/// none), or `None` for a frame with no mark.
pub fn region_chase_heard(frame: &Value, me: Option<(f64, f64)>) -> Option<Value> {
    let p = frame.get("p").filter(|p| crate::js::truthy(Some(p)))?;
    let me = me?;
    let n = |k: &str| crate::js::to_number(p.get(k));
    let d = crate::js::max((n("px") - me.0).abs(), (n("py") - me.1).abs());
    let list = |k: &str, near: f64| match frame.get(k) {
        Some(Value::Array(a)) if d <= near => Value::Array(a.clone()),
        _ => json!([]),
    };
    Some(json!({ "bd": list("bd", REGION_BANDS_NEAR_PX), "sr": list("sr", REGION_RAIDERS_NEAR_PX) }))
}

/// A peer book's entry: who said it and how long it is held.
#[derive(Clone, Debug, PartialEq)]
pub struct PeerChase {
    pub from: String,
    pub hold: f64,
}

/// `regionChaseWithdraw(peers, from, keep)`: every entry the region heard from `from` that `keep` no longer names.
pub fn region_chase_withdraw(peers: &mut HashMap<String, PeerChase>, from: &str, keep: Option<&BTreeSet<String>>) {
    peers.retain(|id, p| !(p.from == from && p.hold == TRAV_BAND_HOLD_MS && !keep.is_some_and(|k| k.contains(id))));
}
