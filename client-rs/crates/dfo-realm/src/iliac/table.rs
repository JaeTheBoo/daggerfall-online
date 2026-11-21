//! The relay's Iliac table as the client reads it (`src/net/iliac/iliacTable.js`): the room's view of a table, what a
//! player newly come is owed, and why a sit would be refused (asked before the sit is sent). The table's own clock,
//! deal and commits are the relay's and are not ported; its frames' law is dfo-wire's (`validIliacIn` / `validIliacOut`).

use serde_json::{json, Value};

use super::hand::{deck_valid, iliac_view, GameState};
use crate::js::truthy;

/// `src/net/iliac/iliacTable.js ILIAC_TURN_MS`.
pub const ILIAC_TURN_MS: f64 = 45000.0;
/// `src/net/iliac/iliacTable.js ILIAC_FIRST_MS`.
pub const ILIAC_FIRST_MS: f64 = 3000.0;
/// `src/net/iliac/iliacTable.js ILIAC_GAP_MS`.
pub const ILIAC_GAP_MS: f64 = 8000.0;
/// `src/net/iliac/iliacTable.js ILIAC_RESULTS_MAX`.
pub const ILIAC_RESULTS_MAX: usize = 32;
/// `src/net/iliac/iliacTable.js ILIAC_ORDER_MAX`.
pub const ILIAC_ORDER_MAX: usize = 1024;
/// `src/net/iliac/iliacTable.js ILIAC_IDLE_TURNS`.
pub const ILIAC_IDLE_TURNS: u32 = 3;
/// `src/net/iliac/iliacTable.js ILIAC_GONE_MS`.
pub const ILIAC_GONE_MS: f64 = 15000.0;
/// `src/net/iliac/iliacTable.js ILIAC_LATE_MS`.
pub const ILIAC_LATE_MS: f64 = 3000.0;

fn strict_eq(a: Option<&Value>, b: &Value) -> bool {
    match (a, b) {
        (Some(Value::Number(x)), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Some(x), y) => x == y,
        (None, _) => false,
    }
}

fn seats(t: &Value) -> &[Value] {
    t.get("seats").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn game_of(t: &Value) -> Option<GameState> {
    t.get("game")
        .filter(|g| truthy(Some(g)))
        .and_then(|g| serde_json::from_value::<GameState>(g.clone()).ok())
        .filter(GameState::well_formed)
}

fn seat_view(s: &Value) -> Value {
    if !truthy(Some(s)) {
        return Value::Null;
    }
    let mut m = serde_json::Map::new();
    for k in ["id", "name", "chair"] {
        m.insert(k.into(), s.get(k).cloned().unwrap_or(Value::Null));
    }
    if truthy(s.get("sub")) {
        m.insert("ranked".into(), json!(true));
    }
    if truthy(s.get("away")) {
        m.insert("away".into(), json!(true));
    }
    Value::Object(m)
}

/// `src/net/iliac/iliacTable.js iliacPublicView`: the room's view of the table.
pub fn iliac_public_view(t: &Value) -> Value {
    let game = game_of(t);
    json!({
        "chairs": t.get("chairs").cloned().unwrap_or(Value::Null),
        "gameNo": t.get("gameNo").cloned().unwrap_or(Value::Null),
        "seats": seats(t).iter().map(seat_view).collect::<Vec<_>>(),
        "ranked": truthy(t.get("ranked")),
        "game": game.as_ref().map_or(Value::Null, |g| iliac_view(g, -1.0)),
        "clockAt": if game.is_some() { t.get("clockAt").cloned().unwrap_or(Value::Null) } else { json!(0) },
        "last": t.get("last").cloned().unwrap_or(Value::Null),
    })
}

/// `src/net/iliac/iliacTable.js iliacSeatOf`: the seat a player holds (0 or 1), or -1.
pub fn iliac_seat_of(t: &Value, id: &Value) -> i64 {
    seats(t).iter().position(|s| truthy(Some(s)) && strict_eq(s.get("id"), id)).map_or(-1, |i| i as i64)
}

/// `src/net/iliac/iliacTable.js iliacEmpty`: nobody sits at the table.
pub fn iliac_empty(t: &Value) -> bool {
    seats(t).iter().all(|s| !truthy(Some(s)))
}

/// `src/net/iliac/iliacTable.js iliacSitRefusal`: why a sit would be refused (`no such chair`, `seated`, `taken`, `full`, `bad
/// deck`), or `None`.
pub fn iliac_sit_refusal(t: &Value, id: &Value, chair: &Value, deck: &Value) -> Option<&'static str> {
    let chairs = t.get("chairs").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let ok = chair.as_f64().is_some_and(|c| crate::js::is_integer(c) && c >= 0.0 && c < chairs);
    if !ok {
        return Some("no such chair");
    }
    if iliac_seat_of(t, id) >= 0 {
        return Some("seated");
    }
    if seats(t).iter().any(|s| truthy(Some(s)) && strict_eq(s.get("chair"), chair)) {
        return Some("taken");
    }
    if seats(t).iter().all(|s| truthy(Some(s))) {
        return Some("full");
    }
    if !deck.is_array() || deck_valid(deck).is_some() {
        return Some("bad deck");
    }
    None
}

/// `src/net/iliac/iliacTable.js iliacLook`: what a player newly come (or asking) is owed - the room's view, and his own if he sits
/// in the game. Each is `{to, frame}`.
pub fn iliac_look(t: &Value, id: &Value) -> Vec<Value> {
    let mut out = vec![json!({ "to": id, "frame": { "events": [], "state": iliac_public_view(t) } })];
    let p = iliac_seat_of(t, id);
    if let (Some(g), true) = (game_of(t), p >= 0) {
        let seat = &seats(t)[p as usize];
        out.push(json!({
            "to": seat.get("id").cloned().unwrap_or(Value::Null),
            "frame": { "mine": {
                "gameNo": t.get("gameNo").cloned().unwrap_or(Value::Null),
                "seat": p,
                "view": iliac_view(&g, p as f64),
                "clockAt": t.get("clockAt").cloned().unwrap_or(Value::Null),
            } },
        }));
    }
    out
}
