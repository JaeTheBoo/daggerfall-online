//! The relay's card table, the client's half (`src/net/holdemTable.js`): its measures, the client's words to the table
//! checked (`validHoldemIn`, the intent frame), and the relay's words checked on arrival (`validHoldemOut`). The table
//! itself (newTable, sit, tick, actAt, stand, tableLook) is the relay's and is not ported.

use serde_json::{json, Map, Value};

use super::js::{as_num, int_of, safe_int_of, truthy};
use super::law::{HOLDEM_SEATS_MAX, HOLDEM_SEATS_MIN};

/// `src/net/holdemTable.js` `HOLDEM_CLOCK_MS`.
pub const HOLDEM_CLOCK_MS: f64 = 30000.0;
/// `src/net/holdemTable.js` `HOLDEM_GAP_MS`.
pub const HOLDEM_GAP_MS: f64 = 4000.0;
/// `src/net/holdemTable.js` `HOLDEM_FIRST_MS`.
pub const HOLDEM_FIRST_MS: f64 = 2500.0;
/// `src/net/holdemTable.js` `HOLDEM_RUNOUT_MS`.
pub const HOLDEM_RUNOUT_MS: f64 = 1400.0;
/// `src/net/holdemTable.js` `HOLDEM_CHIPS_BB`.
pub const HOLDEM_CHIPS_BB: i64 = 100;
/// `src/net/holdemTable.js` `HOLDEM_BBS`.
pub const HOLDEM_BBS: [i64; 3] = [2, 10, 50];
/// `src/net/holdemTable.js` `HOLDEM_TABLES_MAX`.
pub const HOLDEM_TABLES_MAX: i64 = 16;
/// `src/net/holdemTable.js` `HOLDEM_NAME_MAX`.
pub const HOLDEM_NAME_MAX: usize = 40;
/// `src/net/holdemTable.js` `HOLDEM_GOLD_TABLE`.
pub const HOLDEM_GOLD_TABLE: i64 = 1;
/// `src/net/holdemTable.js` `HOLDEM_STAKE_MIN_BB`.
pub const HOLDEM_STAKE_MIN_BB: i64 = 20;
/// `src/net/holdemTable.js` `HOLDEM_STAKE_MAX_BB`.
pub const HOLDEM_STAKE_MAX_BB: i64 = 100;
/// `src/net/holdemTable.js` `HOLDEM_TOPUP_MIN_BB`.
pub const HOLDEM_TOPUP_MIN_BB: i64 = 5;
/// `src/net/holdemTable.js` `HOLDEM_STAKE_MAX`: the longest a stake order may be on the wire.
pub const HOLDEM_STAKE_MAX: usize = 1024;
/// `src/net/holdemTable.js` `STATE_KEYS`: the fields of a table as the room sees it.
pub const STATE_KEYS: [&str; 12] =
    ["chairs", "bb", "sb", "gold", "handNo", "button", "seed", "seats", "handSeats", "hand", "clockAt", "last"];

const HOLDEM_OPS: [&str; 7] = ["sit", "stand", "act", "look", "void", "ack", "topup"];
const ACTION_TYPES: [&str; 4] = ["fold", "check", "call", "raise"];

/// `src/net/holdemTable.js` `holdemGoldTable`: whether the room's table at `index` plays for gold.
pub fn holdem_gold_table(index: i64) -> bool {
    index == HOLDEM_GOLD_TABLE
}

/// A JS string's `length` (UTF-16 units).
pub(crate) fn js_len(s: &str) -> usize {
    s.encode_utf16().count()
}

fn bb_ok(v: Option<&Value>) -> bool {
    as_num(v).is_some_and(|x| HOLDEM_BBS.iter().any(|&b| b as f64 == x))
}

fn chips_ok(v: Option<&Value>) -> bool {
    safe_int_of(v).is_some_and(|x| x >= 0.0)
}

fn stake_word_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|w| !w.is_empty() && js_len(w) <= HOLDEM_STAKE_MAX)
}

fn seat_ok(s: &Value) -> bool {
    s.is_null()
        || s.as_object().is_some_and(|o| {
            o.get("id").is_some_and(Value::is_string)
                && o.get("name").is_some_and(Value::is_string)
                && chips_ok(o.get("stack"))
        })
}

// shortcut: private copy of src/net/identityToken.js:STAKE_ID_RE (owned by the wire crate), dedupe at merge.
/// `STAKE_ID_RE` = /^[a-z0-9]{16,32}$/.
pub(crate) fn stake_id_ok(s: &str) -> bool {
    (16..=32).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// `src/net/holdemTable.js` `validHoldemIn`: a client's word to the table, checked and normalised, or `None`.
pub fn valid_holdem_in(m: &Value) -> Option<Value> {
    let o = m.as_object()?;
    let op = o.get("op").and_then(Value::as_str).filter(|op| HOLDEM_OPS.contains(op))?;
    let table = int_of(o.get("table")).filter(|t| *t >= 0.0 && *t < HOLDEM_TABLES_MAX as f64)?;
    let table = Value::from(table as i64);
    match op {
        "sit" => {
            let chair = int_of(o.get("chair")).filter(|c| *c >= 0.0 && *c < HOLDEM_SEATS_MAX as f64)?;
            let chairs = int_of(o.get("chairs"))
                .filter(|c| *c >= HOLDEM_SEATS_MIN as f64 && *c <= HOLDEM_SEATS_MAX as f64 && chair < *c)?;
            if !bb_ok(o.get("bb")) {
                return None;
            }
            let stake = o.get("stake");
            if stake.is_some() && !stake_word_ok(stake) {
                return None;
            }
            let mut w =
                json!({"op": "sit", "table": table, "chair": chair as i64, "chairs": chairs as i64, "bb": o["bb"]});
            if let (Some(s), Some(wo)) = (stake, w.as_object_mut()) {
                wo.insert("stake".into(), s.clone());
            }
            Some(w)
        }
        "void" | "topup" => {
            stake_word_ok(o.get("stake")).then(|| json!({"op": op, "table": table, "stake": o["stake"]}))
        }
        "ack" => o
            .get("j")
            .and_then(Value::as_str)
            .filter(|j| stake_id_ok(j))
            .map(|j| json!({"op": "ack", "table": table, "j": j})),
        "act" => {
            let a = o.get("action").and_then(Value::as_object)?;
            let kind = a.get("type").and_then(Value::as_str).filter(|t| ACTION_TYPES.contains(t))?;
            if kind == "raise" {
                if !chips_ok(a.get("to")) {
                    return None;
                }
                return Some(json!({"op": "act", "table": table, "action": {"type": "raise", "to": a["to"]}}));
            }
            Some(json!({"op": "act", "table": table, "action": {"type": kind}}))
        }
        _ => Some(json!({"op": op, "table": table})),
    }
}

fn card_ok(c: &Value) -> bool {
    int_of(Some(c)).is_some_and(|x| (0.0..52.0).contains(&x))
}

/// `src/net/holdemTable.js` `validHoldemOut`: the relay's word from a table, checked on the client.
pub fn valid_holdem_out(m: &Value) -> bool {
    let Some(o) = m.as_object() else { return false };
    if int_of(o.get("table")).is_none_or(|t| t < 0.0 || t >= HOLDEM_TABLES_MAX as f64) {
        return false;
    }
    if let Some(e) = o.get("error").and_then(Value::as_str) {
        return js_len(e) <= 40;
    }
    if o.contains_key("n") && safe_int_of(o.get("n")).is_none_or(|n| n < 0.0) {
        return false;
    }
    if let Some(c) = o.get("cashout") {
        return c.as_str().is_some_and(|s| js_len(s) <= HOLDEM_STAKE_MAX);
    }
    if truthy(o.get("hole")) {
        let h = &o["hole"];
        return int_of(h.get("handNo")).is_some()
            && h.get("cards").and_then(Value::as_array).is_some_and(|c| c.len() == 2 && c.iter().all(card_ok));
    }
    if truthy(o.get("turn")) {
        let t = &o["turn"];
        return int_of(t.get("handNo")).is_some()
            && t.get("legal").is_some_and(|l| truthy(Some(l)) && (l.is_object() || l.is_array()))
            && as_num(t.get("clockAt")).is_some();
    }
    let events_ok = o.get("events").and_then(Value::as_array).is_some_and(|e| {
        e.len() <= 32 && e.iter().all(|x| truthy(Some(x)) && x.get("t").is_some_and(Value::is_string))
    });
    if !events_ok {
        return false;
    }
    if let Some(d) = o.get("delta") {
        let Some(d) = d.as_object() else { return false };
        if o.contains_key("state") || d.keys().any(|k| !STATE_KEYS.contains(&k.as_str())) {
            return false;
        }
        if d.contains_key("chairs")
            && int_of(d.get("chairs")).is_none_or(|c| c < HOLDEM_SEATS_MIN as f64 || c > HOLDEM_SEATS_MAX as f64)
        {
            return false;
        }
        if d.contains_key("bb") && !bb_ok(d.get("bb")) {
            return false;
        }
        return d
            .get("seats")
            .is_none_or(|s| s.as_array().is_some_and(|a| a.len() <= HOLDEM_SEATS_MAX && a.iter().all(seat_ok)));
    }
    let Some(t) = o.get("state").and_then(Value::as_object) else { return false };
    let Some(chairs) = int_of(t.get("chairs")) else { return false };
    chairs >= HOLDEM_SEATS_MIN as f64
        && chairs <= HOLDEM_SEATS_MAX as f64
        && t.get("seats").and_then(Value::as_array).is_some_and(|s| s.len() as f64 == chairs && s.iter().all(seat_ok))
        && bb_ok(t.get("bb"))
        && hand_shape_ok(t, chairs)
}

/// `handShapeOk`: the rest of a table's shape - what the client's catch-up and panel read off it.
fn hand_shape_ok(t: &Map<String, Value>, chairs: f64) -> bool {
    let chair = |x: &Value| int_of(Some(x)).is_some_and(|c| c >= 0.0 && c < chairs);
    if t.contains_key("handNo") && safe_int_of(t.get("handNo")).is_none_or(|n| n < 0.0) {
        return false;
    }
    if let Some(b) = t.get("button") {
        if !(as_num(Some(b)) == Some(-1.0) || chair(b)) {
            return false;
        }
    }
    if t.contains_key("seed") && safe_int_of(t.get("seed")).is_none() {
        return false;
    }
    if t.contains_key("clockAt") && as_num(t.get("clockAt")).is_none() {
        return false;
    }
    if t.get("gold").is_some_and(|g| !g.is_boolean()) {
        return false;
    }
    if let Some(hs) = t.get("handSeats") {
        if !hs.as_array().is_some_and(|a| a.len() as f64 <= chairs && a.iter().all(chair)) {
            return false;
        }
    }
    let h = match t.get("hand") {
        None | Some(Value::Null) => return true,
        Some(h) => h,
    };
    let Some(h) = h.as_object() else { return false };
    let board_ok = h.get("board").and_then(Value::as_array).is_some_and(|b| b.len() <= 5 && b.iter().all(card_ok));
    let hs = t.get("handSeats").and_then(Value::as_array);
    board_ok
        && h.get("seats").and_then(Value::as_array).is_some_and(|s| {
            hs.is_some_and(|hs| hs.len() == s.len()) && s.iter().all(|x| x.is_object() || x.is_array())
        })
}
