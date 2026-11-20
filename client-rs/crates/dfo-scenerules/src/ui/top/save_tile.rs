//! The save tile's cloud words (`src/ui/saveTile.js`): which state a character's backup stands in, how long ago it
//! was made, and the tile's lines. The tile's drawing is the drawing thread's.

use serde_json::{json, Value};

use crate::js::{gt, t, truthy, value_to_string};

/// `newerBackup(card, local)`: the service's card is a later save of this slot than the one here - later by either
/// clock (the devices' `realTime` or the world's `gameTime`). The same save, or an unknown minute, is never newer.
pub fn newer_backup(card: &Value, local: &Value) -> bool {
    let (g, lg) = (card.get("gameTime").and_then(Value::as_f64), local.get("gameTime").and_then(Value::as_f64));
    let (Some(g), Some(lg)) = (g.filter(|x| x.is_finite()), lg.filter(|x| x.is_finite())) else { return false };
    if g == lg {
        return false;
    }
    let zero = json!(0);
    let rt = |v: &Value| match v.get("realTime") {
        None | Some(Value::Null) => zero.clone(),
        Some(x) => x.clone(),
    };
    gt(Some(&rt(card)), Some(&rt(local))) || g > lg
}

/// What `cloudStateOf` reads: the session and the service's card for the character.
#[derive(Debug, Clone, PartialEq)]
pub struct CloudAsk {
    pub signed_in: bool,
    /// The slot's character id (JS truthiness decides).
    pub character_id: Value,
    /// The service's card, or null.
    pub card: Value,
    pub busy: bool,
    /// The refusal's word, or null.
    pub error: Value,
    pub now_s: f64,
    /// false: a card with no save here (`local === false`).
    pub local: bool,
    /// The local slot's times (`{ gameTime, realTime }`), or null.
    pub local_time: Value,
}

/// `cloudStateOf(...)`: `{ state, when, error }`, state one of off, busy, bad, only, wait, newer, saved, none.
pub fn cloud_state_of(a: &CloudAsk) -> Value {
    let out = |state: &str, when: Option<String>, error: Value| json!({ "state": state, "when": when, "error": error });
    if !a.signed_in {
        return out("off", None, Value::Null);
    }
    let updated = a.card.get("updatedAt").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if !a.local {
        if a.busy {
            return out("busy", None, Value::Null);
        }
        if truthy(Some(&a.error)) {
            return out("bad", None, a.error.clone());
        }
        return out("only", Some(ago_text(updated, a.now_s)), Value::Null);
    }
    if !truthy(Some(&a.character_id)) {
        return out("wait", None, json!("no-character"));
    }
    if a.busy {
        return out("busy", None, Value::Null);
    }
    if truthy(Some(&a.error)) {
        return out("bad", None, a.error.clone());
    }
    let bytes = match a.card.get("bytes") {
        None | Some(Value::Null) => json!(0),
        Some(b) => b.clone(),
    };
    if truthy(Some(&a.card)) && gt(Some(&bytes), Some(&json!(0))) {
        let state = if newer_backup(&a.card, &a.local_time) { "newer" } else { "saved" };
        return out(state, Some(ago_text(updated, a.now_s)), Value::Null);
    }
    out("none", None, Value::Null)
}

/// `agoText(thenS, nowS)`: how long ago, floored ("just now" under 90 seconds); '' for an unknown time.
pub fn ago_text(then_s: f64, now_s: f64) -> String {
    if !then_s.is_finite() || !now_s.is_finite() {
        return String::new();
    }
    let d = (now_s - then_s).floor().max(0.0);
    if d < 90.0 {
        return t("menu.save.agoNow", "just now", &json!({}));
    }
    let m = (d / 60.0).floor();
    if m < 60.0 {
        return t("menu.save.agoMinutes", "{n, plural, one {# minute ago} other {# minutes ago}}", &json!({ "n": m }));
    }
    let h = (d / 3600.0).floor();
    if h < 24.0 {
        return t("menu.save.agoHours", "{n, plural, one {# hour ago} other {# hours ago}}", &json!({ "n": h }));
    }
    let days = (d / 86400.0).floor();
    t("menu.save.agoDays", "{n, plural, one {# day ago} other {# days ago}}", &json!({ "n": days }))
}

/// `tileLine(save)`: race · career · level N, empty parts dropped.
pub fn tile_line(save: &Value) -> String {
    let level = save.get("level");
    let parts = [
        save.get("race").filter(|v| truthy(Some(v))).map(value_to_string),
        save.get("career").filter(|v| truthy(Some(v))).map(value_to_string),
        truthy(level).then(|| t("menu.save.level", "level {level}", &json!({ "level": level }))),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

/// `tileWhen(save)`: the save's date and hour, empty parts dropped.
pub fn tile_when(save: &Value) -> String {
    ["when", "hour"]
        .iter()
        .filter_map(|k| save.get(*k).filter(|v| truthy(Some(v))).map(value_to_string))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// `saveFromCard(card, dateFrom, dateText)`'s record: `date` is `dateFrom(card.gameTime)` as `(hour, minute)`, and
/// `when` its `dateText`, both found by the host's calendar (None when the card's minute is unknown).
pub fn save_from_card(card: &Value, date: Option<(f64, f64)>, when: Option<String>) -> Value {
    let name = card.get("characterName").filter(|v| truthy(Some(v))).cloned();
    let two = |x: f64| format!("{:0>2}", crate::js::number_to_string(x));
    json!({
        "characterId": card.get("characterId").filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null),
        "saveName": card.get("saveName").filter(|v| !v.is_null()).cloned().unwrap_or(json!("")),
        "name": name.unwrap_or_else(|| json!(t("menu.save.unnamed", "Unnamed", &json!({})))),
        "when": date.and(when),
        "hour": date.map(|(h, m)| format!("{}:{}", two(h), two(m))),
    })
}
