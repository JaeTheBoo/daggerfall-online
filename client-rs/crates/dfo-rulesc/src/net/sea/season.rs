//! The sea's season (`src/net/sea/seaSeasonLaw.js`): the season a game day falls in, and the season board the relay
//! sends.

use serde_json::{json, Value};

use dfo_arena::duel::arena_law::arena_season_of;
use dfo_travel::clock::wall_ms_for_classic_minutes;

use crate::net::v::{is_safe, len16, n};

/// `SEA_DEEPEST_MAX`: the deepest a season's dive may count.
pub const SEA_DEEPEST_MAX: f64 = 1365.0;
/// `SEA_SEASON_ROWS`.
pub const SEA_SEASON_ROWS: usize = 10;
/// `SEA_SEASON_LAST_ROWS`.
pub const SEA_SEASON_LAST_ROWS: usize = 3;

/// `seaSeasonOfDay`: the arena season holding game day `day`'s first minute.
pub fn sea_season_of_day(day: Option<&Value>) -> f64 {
    let d = crate::js::to_number(day);
    let d = if d.is_nan() { 0.0 } else { d };
    arena_season_of((wall_ms_for_classic_minutes(d.floor() * 1440.0) / 1000.0).floor())
}

fn whole(v: Option<&Value>) -> Value {
    if is_safe(v) && n(v).is_some_and(|x| x >= 0.0) {
        v.cloned().unwrap_or(json!(0))
    } else {
        json!(0)
    }
}

fn rows(list: Option<&Value>, max: usize) -> Value {
    let all = list.and_then(Value::as_array).map_or(&[][..], |a| &a[..a.len().min(max)]);
    Value::Array(
        all.iter()
            .filter(|r| r.get("name").and_then(Value::as_str).is_some_and(|s| (1..=64).contains(&len16(s))))
            .map(|r| json!({ "name": r["name"], "n": whole(r.get("n")) }))
            .collect(),
    )
}

fn mine(m: Option<&Value>) -> Value {
    match m {
        Some(m) if is_safe(m.get("rank")) && n(m.get("rank")).is_some_and(|r| r >= 1.0) => {
            json!({ "rank": m["rank"], "n": whole(m.get("n")) })
        }
        _ => Value::Null,
    }
}

/// `readSeaSeasonBoard`: the board as the page shows it, or None.
pub fn read_sea_season_board(v: Option<&Value>) -> Option<Value> {
    let v = v.filter(|v| v.is_object() || v.is_array())?;
    if !is_safe(v.get("season")) || n(v.get("season")).is_some_and(|s| s < 1.0) {
        return None;
    }
    let g = |a: &str, b: &str| v.get(a).and_then(|x| x.get(b));
    Some(json!({
        "season": v["season"],
        "ends": whole(v.get("ends")),
        "deep": rows(v.get("deep"), SEA_SEASON_ROWS),
        "legends": rows(v.get("legends"), SEA_SEASON_ROWS),
        "mine": { "deep": mine(g("mine", "deep")), "legends": mine(g("mine", "legends")) },
        "last": { "deep": rows(g("last", "deep"), SEA_SEASON_LAST_ROWS), "legends": rows(g("last", "legends"), SEA_SEASON_LAST_ROWS) },
    }))
}
