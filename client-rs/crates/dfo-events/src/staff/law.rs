//! A staff event as the game reads it (`src/net/staffEvent/staffEventLaw.js`): its id and key, its bounds, the event
//! projected (and why one is refused), the player's word to its place, the relay's frames for the game, and the board.
//! The cell's ledger and the hub's book keeping are the relay's; staff's panel is the account service's.

use serde_json::{json, Map, Value};

use crate::raid::util::{int_in, js_trim, utf16_cut, utf16_len};

pub const STAFF_EVENTS_MAX: usize = 4;
pub const STAFF_EVENT_KINDS_MAX: usize = 12;
pub const STAFF_EVENT_KIND_MAX: f64 = 4095.0;
pub const STAFF_EVENT_KINDS_BARRED: [f64; 2] = [39.0, 146.0];
pub const STAFF_EVENT_TOTAL_MIN: f64 = 1.0;
pub const STAFF_EVENT_TOTAL_MAX: f64 = 500.0;
pub const STAFF_EVENT_METER_MIN: f64 = 1.0;
pub const STAFF_EVENT_METER_MAX: f64 = 500.0;
pub const STAFF_BOSS_SIZE_MIN: f64 = 150.0;
pub const STAFF_BOSS_SIZE_MAX: f64 = 300.0;
pub const STAFF_BOSS_SIZE_DEFAULT: f64 = 200.0;
pub const STAFF_BOSS_HEALTH_MIN: f64 = 1.0;
pub const STAFF_BOSS_HEALTH_MAX: f64 = 100.0;
pub const STAFF_BOSS_HEALTH_DEFAULT: f64 = 10.0;
pub const STAFF_BOSS_HP_MAX: f64 = 1_000_000.0;
pub const STAFF_EVENT_LONGEST_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;
pub const STAFF_EVENT_BY_MAX: usize = 32;
pub const STAFF_EVENT_PLACE_MAX: usize = 48;
pub const STAFF_EVENT_WORD_MS: f64 = 5000.0;
pub const STAFF_EVENT_WORD_KILLS_MAX: f64 = 9999.0;
pub const STAFF_EVENT_PRESENT_MS: f64 = 15000.0;
pub const STAFF_EVENT_EARN_KILLS: f64 = 3.0;
pub const STAFF_EVENT_BOARD_MAX: f64 = 10.0;
pub const STAFF_EVENT_PIXEL_BOUND: f64 = 8192.0;
/// An area's event: the pixel alone, no town.
pub const STAFF_EVENT_AREA: f64 = -1.0;
pub const STAFF_TOWN_INDEX_MIN: f64 = -99_999_999.0;
pub const STAFF_PROVINCE_REGIONS: [f64; 2] = [62.0, 70.0];
pub const STAFF_RECEIPT_WIRE_MAX: usize = 512;
pub const STAFF_EVENT_OUT_KINDS: [&str; 5] = ["ev", "end", "st", "bd", "rc"];
pub const STAFF_EVENT_RELAY_MIN: f64 = 256.0;

/// `STAFF_EVENT_ID_RE`: six to twelve of `[a-z0-9]`.
pub fn staff_event_id_ok(id: &str) -> bool {
    (6..=12).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}
/// `STAFF_EVENT_KEY_RE`: `s.<id>`.
pub fn staff_event_key_ok(key: &str) -> bool {
    key.strip_prefix("s.").is_some_and(staff_event_id_ok)
}
/// `staffEventKey`.
pub fn staff_event_key(id: &str) -> String {
    format!("s.{id}")
}
/// `staffEventIdOf`: a key's id, or None.
pub fn staff_event_id_of(key: &str) -> Option<String> {
    staff_event_key_ok(key).then(|| key[2..].to_string())
}

fn world_px(v: Option<&Value>) -> bool {
    int_in(v, 1.0 - STAFF_EVENT_PIXEL_BOUND, STAFF_EVENT_PIXEL_BOUND - 1.0)
}
fn loc_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_f64) == Some(STAFF_EVENT_AREA)
        || int_in(v, 0.0, 9999.0)
        || int_in(v, STAFF_TOWN_INDEX_MIN, STAFF_EVENT_AREA - 1.0)
}
/// `staffTownPixelOk(px, py, loc, rg)`: a Bay town (`loc >= 0`) on the Bay's map; a town past the Bay off it, in a
/// province's region.
pub fn staff_town_pixel_ok(px: Option<&Value>, py: Option<&Value>, loc: f64, rg: Option<&Value>) -> bool {
    if loc >= 0.0 {
        int_in(px, 0.0, 999.0) && int_in(py, 0.0, 499.0)
    } else {
        world_px(px)
            && world_px(py)
            && !(int_in(px, 0.0, 999.0) && int_in(py, 0.0, 499.0))
            && int_in(rg, STAFF_PROVINCE_REGIONS[0], STAFF_PROVINCE_REGIONS[1])
    }
}
fn bit(v: Option<&Value>) -> Value {
    json!(if v.and_then(Value::as_f64) == Some(1.0) { 1 } else { 0 })
}
/// `clean`: control characters and angle brackets out, trimmed, cut to `max` (UTF-16 units); '' for a non-text.
pub fn clean(v: Option<&Value>, max: usize) -> String {
    let Some(s) = v.and_then(Value::as_str) else { return String::new() };
    let kept: String = s.chars().filter(|&c| !(c <= '\u{1f}' || c == '\u{7f}' || c == '<' || c == '>')).collect();
    utf16_cut(js_trim(&kept), max)
}
/// `staffEventKindOk`.
pub fn staff_event_kind_ok(t: Option<&Value>) -> bool {
    int_in(t, 0.0, STAFF_EVENT_KIND_MAX)
        && !STAFF_EVENT_KINDS_BARRED.contains(&t.and_then(Value::as_f64).unwrap_or(-1.0))
}
/// `isAreaEvent`.
pub fn is_area_event(e: &Value) -> bool {
    e.get("loc").and_then(Value::as_f64) == Some(STAFF_EVENT_AREA)
}
/// `v ?? d`.
fn or_default<'a>(v: Option<&'a Value>, d: &'a Value) -> &'a Value {
    match v {
        None | Some(Value::Null) => d,
        Some(x) => x,
    }
}

/// `staffEventFault`: the first field an event is refused for, by name, or None.
pub fn staff_event_fault(e: &Value) -> Option<&'static str> {
    if !e.is_object() {
        return Some("event");
    }
    let g = |k: &str| e.get(k);
    if !g("id").and_then(Value::as_str).is_some_and(staff_event_id_ok) {
        return Some("id");
    }
    if !int_in(g("rg"), 0.0, 255.0) {
        return Some("region");
    }
    if !loc_ok(g("loc")) {
        return Some("place");
    }
    if !world_px(g("px")) || !world_px(g("py")) {
        return Some("pixel");
    }
    let loc = g("loc").and_then(Value::as_f64).unwrap_or(0.0);
    if !is_area_event(e) && !staff_town_pixel_ok(g("px"), g("py"), loc, g("rg")) {
        return Some("town");
    }
    let mt_ok = g("mt").and_then(Value::as_array).is_some_and(|mt| {
        !mt.is_empty() && mt.len() <= STAFF_EVENT_KINDS_MAX && mt.iter().all(|t| staff_event_kind_ok(Some(t)))
    });
    if !mt_ok {
        return Some("monsters");
    }
    if !int_in(g("n"), STAFF_EVENT_TOTAL_MIN, STAFF_EVENT_TOTAL_MAX) {
        return Some("total");
    }
    let n = g("n").and_then(Value::as_f64).unwrap_or(0.0);
    if !int_in(g("m"), STAFF_EVENT_METER_MIN, STAFF_EVENT_METER_MAX.min(n)) {
        return Some("meter");
    }
    if !staff_event_kind_ok(g("b")) {
        return Some("boss");
    }
    if !int_in(g("bs"), STAFF_BOSS_SIZE_MIN, STAFF_BOSS_SIZE_MAX) {
        return Some("size");
    }
    let (bh_d, zero) = (json!(STAFF_BOSS_HEALTH_DEFAULT), json!(0));
    if !int_in(Some(or_default(g("bh"), &bh_d)), STAFF_BOSS_HEALTH_MIN, STAFF_BOSS_HEALTH_MAX)
        || !int_in(Some(or_default(g("hp"), &zero)), 0.0, STAFF_BOSS_HP_MAX)
    {
        return Some("health");
    }
    let at = g("at").and_then(Value::as_f64).filter(|x| crate::js::is_safe_integer(*x) && *x > 0.0);
    let Some(at) = at else { return Some("start") };
    let ue = g("ue").and_then(Value::as_f64);
    let runs = ue == Some(0.0)
        || ue.is_some_and(|u| crate::js::is_safe_integer(u) && u > at && u - at <= STAFF_EVENT_LONGEST_MS);
    if !runs {
        return Some("runs");
    }
    if !int_in(Some(or_default(g("fb"), &zero)), 0.0, 99.0) {
        return Some("calls");
    }
    None
}

/// `validStaffEvent`: an event projected - its fields bounded, its kinds each once - or None.
pub fn valid_staff_event(e: &Value) -> Option<Value> {
    if staff_event_fault(e).is_some() {
        return None;
    }
    let g = |k: &str| e.get(k).cloned().unwrap_or(Value::Null);
    let mut mt: Vec<Value> = Vec::new();
    for t in e["mt"].as_array().into_iter().flatten() {
        if !mt.iter().any(|x| x.as_f64() == t.as_f64()) {
            mt.push(t.clone());
        }
    }
    let (bh_d, zero) = (json!(STAFF_BOSS_HEALTH_DEFAULT), json!(0));
    let mut out = Map::new();
    for k in ["id", "rg", "loc", "px", "py"] {
        out.insert(k.into(), g(k));
    }
    out.insert("nm".into(), json!(clean(e.get("nm"), STAFF_EVENT_PLACE_MAX)));
    out.insert("ct".into(), if is_area_event(e) { json!(0) } else { bit(e.get("ct")) });
    out.insert("mt".into(), Value::Array(mt));
    for k in ["n", "m", "b", "bs"] {
        out.insert(k.into(), g(k));
    }
    out.insert("bh".into(), or_default(e.get("bh"), &bh_d).clone());
    out.insert("hp".into(), or_default(e.get("hp"), &zero).clone());
    out.insert("at".into(), g("at"));
    out.insert("ue".into(), g("ue"));
    out.insert("eb".into(), bit(e.get("eb")));
    out.insert("fb".into(), or_default(e.get("fb"), &zero).clone());
    out.insert("by".into(), json!(clean(e.get("by"), STAFF_EVENT_BY_MAX)));
    Some(Value::Object(out))
}

/// `staffEventLapsed`: over by its own clock at `now_ms`.
pub fn staff_event_lapsed(ue: f64, now_ms: f64) -> bool {
    ue > 0.0 && now_ms >= ue
}

/// `validStaffEventIn`: a player's word to its place's cell, projected, or None.
pub fn valid_staff_event_in(m: &Value) -> Option<Value> {
    if !m.is_object() || m.get("k").and_then(Value::as_str) != Some("w") {
        return None;
    }
    let id = m.get("id").and_then(Value::as_str).filter(|id| staff_event_id_ok(id))?;
    let zero = json!(0);
    let g = |k: &str| m.get(k);
    if !world_px(g("px"))
        || !world_px(g("py"))
        || !int_in(g("n"), 0.0, STAFF_EVENT_WORD_KILLS_MAX)
        || !int_in(Some(or_default(g("fb"), &zero)), 0.0, 99.0)
        || !int_in(Some(or_default(g("h"), &zero)), 0.0, STAFF_EVENT_WORD_KILLS_MAX)
    {
        return None;
    }
    for k in ["s", "bu", "bk"] {
        if let Some(v) = g(k) {
            if v.as_f64() != Some(0.0) && v.as_f64() != Some(1.0) {
                return None;
            }
        }
    }
    Some(json!({
        "k": "w", "id": id, "px": g("px"), "py": g("py"), "n": g("n"),
        "s": bit(g("s")), "bu": bit(g("bu")), "bk": bit(g("bk")),
        "fb": or_default(g("fb"), &zero), "h": or_default(g("h"), &zero),
    }))
}

/// `validStaffBoard`: the board's rows `[name, kills, killer]`, at most STAFF_EVENT_BOARD_MAX, or None.
pub fn valid_staff_board(top: Option<&Value>) -> Option<Value> {
    let top = top?.as_array()?;
    if top.len() as f64 > STAFF_EVENT_BOARD_MAX {
        return None;
    }
    let mut out = Vec::new();
    for r in top {
        let r = r.as_array().filter(|r| r.len() == 3)?;
        if !r[0].is_string() || !int_in(Some(&r[1]), 0.0, STAFF_EVENT_WORD_KILLS_MAX) {
            return None;
        }
        out.push(json!([clean(Some(&r[0]), 32), r[1], bit(Some(&r[2]))]));
    }
    Some(Value::Array(out))
}

/// `validStaffEventOut`: a relay's staff event frame for the game - the book, an end, a ledger, the board or my
/// receipt - or None.
pub fn valid_staff_event_out(m: &Value) -> Option<Value> {
    if !m.is_object() {
        return None;
    }
    let k = m.get("k").and_then(Value::as_str).filter(|k| STAFF_EVENT_OUT_KINDS.contains(k))?;
    if k == "ev" {
        let list = m.get("l")?.as_array()?;
        let mut l: Vec<Value> = Vec::new();
        for e in list {
            if l.len() >= STAFF_EVENTS_MAX {
                break;
            }
            if let Some(v) = valid_staff_event(e) {
                if !l.iter().any(|x| x["id"] == v["id"]) {
                    l.push(v);
                }
            }
        }
        return Some(json!({ "k": "ev", "l": l }));
    }
    let id = m.get("id").and_then(Value::as_str).filter(|id| staff_event_id_ok(id))?;
    match k {
        "end" => {
            let why = m.get("why").and_then(Value::as_str).filter(|w| ["staff", "boss", "time", "done"].contains(w));
            Some(json!({ "k": "end", "id": id, "why": why.unwrap_or("staff") }))
        }
        "bd" => valid_staff_board(m.get("top")).map(|top| json!({ "k": "bd", "id": id, "top": top })),
        "rc" => {
            let r = m.get("r").and_then(Value::as_str)?;
            (utf16_len(r) <= STAFF_RECEIPT_WIRE_MAX).then(|| json!({ "k": "rc", "id": id, "r": r }))
        }
        _ => {
            let zero = json!(0);
            if !int_in(m.get("n"), 0.0, STAFF_EVENT_TOTAL_MAX)
                || !int_in(Some(or_default(m.get("fc"), &zero)), 0.0, 99.0)
            {
                return None;
            }
            Some(json!({
                "k": "st", "id": id, "n": m["n"], "bd": bit(m.get("bd")), "bu": bit(m.get("bu")),
                "bk": bit(m.get("bk")), "fc": or_default(m.get("fc"), &zero),
            }))
        }
    }
}

/// `relaySupportsStaffEvents`: a relay `world<N>` at STAFF_EVENT_RELAY_MIN or past it.
pub fn relay_supports_staff_events(v: &str) -> bool {
    relay_at_least(v, STAFF_EVENT_RELAY_MIN)
}

/// `/^world(\d+)$/` read and held to a floor.
pub fn relay_at_least(v: &str, min: f64) -> bool {
    v.strip_prefix("world")
        .filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
        .is_some_and(|d| d.parse::<f64>().is_ok_and(|n| n >= min))
}
