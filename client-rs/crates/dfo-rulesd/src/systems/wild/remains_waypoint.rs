//! `src/systems/wild/wildRemainsWaypoint.js`: the map's mark on a fallen player's remains and the dungeon "mine" kept
//! across a reload - what is written, what a stored text reads back as, and when the mark is due to go. The storage
//! (`appStorage`) and the map's waypoints (`src/systems/map/mapWaypoints.js`) are the host's: these read and write their texts.

use serde_json::{json, Value};

use crate::js::stringify;

pub const WILD_WP_KEY: &str = "dfjs.wild.remainsWp";
pub const WILD_WP_NAME: &str = "My remains";
pub const WILD_WP_COLOR: &str = "red";
pub const WILD_MINE_KEY: &str = "dfjs.wild.mine";

/// The remains' mark: its waypoint, when it lapses, and the remains it marks.
#[derive(Debug, Clone, PartialEq)]
pub struct RemainsMark {
    pub id: String,
    pub until: f64,
    pub r: Option<String>,
}

fn finite(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite())
}

/// `readMark`: the stored text read back (None where it is not a mark), or the session's own copy when nothing is
/// stored (`held`).
pub fn read_mark(raw: Option<&str>, held: Option<&RemainsMark>) -> Option<RemainsMark> {
    let raw = raw.filter(|s| !s.is_empty());
    let Some(raw) = raw else { return held.cloned() };
    let v: Value = serde_json::from_str(raw).ok()?;
    let id = v.get("id").and_then(Value::as_str)?;
    let until = finite(v.get("until"))?;
    Some(RemainsMark { id: id.into(), until, r: v.get("r").and_then(Value::as_str).map(String::from) })
}

/// `writeMark`'s text.
pub fn mark_text(m: &RemainsMark) -> String {
    stringify(&json!({ "id": m.id, "until": crate::js::number(m.until), "r": m.r }))
}

/// `remainsMarkTick(now)`: whether the mark is due to be cleared - lapsed, or its waypoint gone.
pub fn mark_due(m: &RemainsMark, now: f64, waypoint_exists: bool) -> bool {
    now >= m.until || !waypoint_exists
}

/// `remainsGone(r)`: whether the mark is this remains' (and so to be cleared).
pub fn mark_of(m: Option<&RemainsMark>, r: &str) -> bool {
    m.is_some_and(|m| m.r.as_deref() == Some(r))
}

/// `keepMine(m, who)`'s text: the mine kept for `who`, or None (the key removed).
pub fn mine_text(m: Option<&Value>, who: Option<&str>) -> Option<String> {
    let (m, who) = (m.filter(|m| crate::js::truthy(Some(m)))?, who.filter(|w| !w.is_empty())?);
    let g = |k: &str| m.get(k).cloned();
    let mut o = serde_json::Map::new();
    for (k, v) in [("r", g("r")), ("room", g("room")), ("p", g("p")), ("until", g("until"))] {
        if let Some(v) = v {
            o.insert(k.into(), v);
        }
    }
    o.insert("dungeon".into(), m.get("dungeon").filter(|d| !d.is_null()).cloned().unwrap_or(Value::Null));
    o.insert("who".into(), json!(who));
    Some(stringify(&Value::Object(o)))
}

/// `keptMine(now, who)`: the mine the stored text holds for `who`, while it lasts.
pub fn kept_mine(raw: Option<&str>, now: f64, who: Option<&str>) -> Option<Value> {
    let who = who.filter(|w| !w.is_empty())?;
    let v: Value = serde_json::from_str(raw.unwrap_or("null")).ok()?;
    if v.get("who").and_then(Value::as_str) != Some(who) {
        return None;
    }
    let r = v.get("r").and_then(Value::as_str)?;
    let room = v.get("room").and_then(Value::as_str)?;
    let until = finite(v.get("until")).filter(|u| *u > now)?;
    let p = v.get("p").and_then(Value::as_array).filter(|p| p.len() == 3)?;
    let p: Vec<f64> = p.iter().map(|x| finite(Some(x))).collect::<Option<_>>()?;
    Some(json!({
        "r": r, "room": room, "p": p, "until": crate::js::number(until),
        "dungeon": v.get("dungeon").and_then(Value::as_str),
    }))
}

/// `forgetMine(r)`: whether the stored mine is the remains `r`'s (and so to be removed).
pub fn forget_mine(raw: Option<&str>, r: &Value) -> bool {
    serde_json::from_str::<Value>(raw.unwrap_or("null")).ok().is_some_and(|v| v.get("r") == Some(r))
}
