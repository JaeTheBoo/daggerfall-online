//! `src/net/lostLaw.js`: the Lost and Found's law - the kill a floor's day names, a piece's batch, and a send's
//! pieces checked for their shape (the item law is the service's).

use serde_json::{json, Value};

use super::util::{js_json, js_len};
use crate::js::is_safe_integer;
use dfo_events::elite::spire::eg_spoils_of;
use dfo_events::super_dungeon::spoils::sd_spoils_slot;

/// src/net/lostLaw.js `LOST_BATCH`: every Lost and Found batch begins so.
pub const LOST_BATCH: &str = "lost-";
/// src/net/lostLaw.js `LOST_INDEX_MAX`: a piece's place in its spoils is under this.
pub const LOST_INDEX_MAX: f64 = 32.0;
/// src/net/lostLaw.js `LOST_ITEM_BYTES`: an item's record as JSON is no longer than this.
pub const LOST_ITEM_BYTES: usize = 4096;
/// src/net/lostLaw.js `LOST_BODY_MAX`: a send's whole body.
pub const LOST_BODY_MAX: usize = 32 * 1024;
/// src/net/lostLaw.js `LOST_WINDOW_S`: a kill's leftovers are taken this long after the service recorded it.
pub const LOST_WINDOW_S: f64 = 8.0 * 24.0 * 3600.0;
/// src/net/lostLaw.js `LOST_WAITING_MAX`: the most pieces an account may have waiting.
pub const LOST_WAITING_MAX: usize = 150;
/// src/net/lostLaw.js `LOST_OWED_MAX_MS`: the device gives up asking after this long.
pub const LOST_OWED_MAX_MS: f64 = LOST_WINDOW_S * 1000.0;
/// src/net/lostLaw.js `LOST_FINAL`: refusals that will never become a yes.
pub const LOST_FINAL: [&str; 9] = [
    "post-needs-account",
    "lost-pieces",
    "lost-item",
    "lost-spent",
    "lost-full",
    "lost-home",
    "body",
    "not-found",
    "method",
];

/// src/net/lostLaw.js `lostKillOf`: the kill a floor's day names - a gate's day, an Hour's slot or a breach's Redoubt - with
/// its `key` (its part of a batch), as the JS's record; None for any other.
pub fn lost_kill_of(day: Option<&Value>) -> Option<Value> {
    if let Some(d) = day.and_then(Value::as_f64).filter(|d| is_safe_integer(*d)) {
        return (d >= 1.0).then(|| json!({ "kind": "gate", "day": d, "key": format!("gate-{}", d as i64) }));
    }
    let s = day?.as_str()?;
    if let Some(slot) = sd_spoils_slot(s) {
        return Some(json!({ "kind": "sd", "slot": slot, "key": format!("sd-{}", slot as i64) }));
    }
    let (b, w) = eg_spoils_of(s)?;
    Some(json!({ "kind": "eg", "b": b, "w": w, "key": format!("eg-{b}-{}", w as i64) }))
}

/// src/net/lostLaw.js `lostBatchOf`: a piece's batch, its kill's key and its place.
pub fn lost_batch_of(kill_key: &str, i: f64) -> String {
    format!("{LOST_BATCH}{kill_key}-{}", crate::js::num_str(i))
}

/// src/net/lostLaw.js `isLostBatch`.
pub fn is_lost_batch(batch: Option<&Value>) -> bool {
    batch.and_then(Value::as_str).is_some_and(|b| b.starts_with(LOST_BATCH))
}

/// src/net/postLaw.js `postItemHead`'s test: a record with a name of 1 to 80 characters.
fn post_item_named(rec: &Value) -> bool {
    rec.get("name").and_then(Value::as_str).is_some_and(|n| (1..=80).contains(&js_len(n)))
}

/// src/net/lostLaw.js `lostPiecesOf`: `{ pieces: [{ i, item }] }` - one to LOST_INDEX_MAX places, none twice, each item a
/// nameable record within LOST_ITEM_BYTES with no `provenance` (its `uid` dropped) - or `{ error: 'lost-pieces' }`.
pub fn lost_pieces_of(pieces: Option<&Value>) -> Value {
    let err = || json!({ "error": "lost-pieces" });
    let Some(list) = pieces.and_then(Value::as_array).filter(|l| !l.is_empty() && l.len() as f64 <= LOST_INDEX_MAX)
    else {
        return err();
    };
    let mut seen: Vec<f64> = Vec::new();
    let mut out = Vec::new();
    for p in list {
        let i = p.get("i").and_then(Value::as_f64);
        let Some(i) = i.filter(|i| is_safe_integer(*i) && *i >= 0.0 && *i < LOST_INDEX_MAX && !seen.contains(i)) else {
            return err();
        };
        let Some(item) = p.get("item").filter(|it| it.is_object()) else { return err() };
        if item.get("provenance").is_some_and(|v| !v.is_null()) || !post_item_named(item) {
            return err();
        }
        let mut kept = item.clone();
        if let Some(m) = kept.as_object_mut() {
            m.remove("uid");
        }
        if js_json(&kept).len() > LOST_ITEM_BYTES {
            return err();
        }
        seen.push(i);
        out.push(json!({ "i": i, "item": kept }));
    }
    json!({ "pieces": out })
}
