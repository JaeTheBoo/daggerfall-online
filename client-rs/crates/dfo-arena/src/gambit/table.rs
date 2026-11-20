//! The relay's King's Gambit table as the client reads and writes it (`src/net/gambit/gambitTable.js`): its numbers,
//! the client's word checked before it goes (`validGambitIn`), the relay's word checked as it lands (`validGambitOut`,
//! `validGambitState`), and the guest's eye (the board turned about its middle). The table's own operations are the
//! relay's and are not ported here.

use super::js::{self, get, int, int_in, js_len, number, safe_int, seat, string, truthy};
use super::law::{
    kg_roster, GambitState, KG_ACTIONS_PER_TURN, KG_COLS, KG_COMMANDS, KG_HAZARD_KINDS, KG_KING_CLASSES, KG_LAYOUTS,
    KG_MAX_HAZARDS, KG_MAX_UNITS, KG_OPEN_FIELD, KG_POTIONS_MAX, KG_ROWS,
};
use super::receipt::{game_id_ok, GAMBIT_RECEIPT_MAX};
use super::stakes::gambit_stake_ok;
use serde_json::{json, Map, Value};

/// `GAMBIT_TURN_MS`: a turn's clock.
pub const GAMBIT_TURN_MS: f64 = 60000.0;
/// `GAMBIT_TURN_END_MS`: a turn ends this long after its last action.
pub const GAMBIT_TURN_END_MS: f64 = 900.0;
/// `GAMBIT_FIRST_MS`: the deal after both seats are ready.
pub const GAMBIT_FIRST_MS: f64 = 3000.0;
/// `GAMBIT_IDLE_TURNS`.
pub const GAMBIT_IDLE_TURNS: i64 = 3;
/// `GAMBIT_REMOTE_GAP_MS`: an online opponent's actions shown at least this far apart.
pub const GAMBIT_REMOTE_GAP_MS: f64 = 550.0;
/// `GAMBIT_CROWN_COUNT`.
pub const GAMBIT_CROWN_COUNT: f64 = 4.0;
/// `GAMBIT_PIECES_MAX`.
pub const GAMBIT_PIECES_MAX: usize = 2 * (KG_MAX_UNITS + 1);
/// `GAMBIT_QUEUE_MAX`.
pub const GAMBIT_QUEUE_MAX: usize = 16;
/// `GAMBIT_LATE_MS`.
pub const GAMBIT_LATE_MS: f64 = 3000.0;
/// `WORD_MAX`: the longest refusal word on the wire.
const WORD_MAX: usize = 40;

// King's Gambit tables borrow the hold'em table's seats, table count and stake order length.
const HOLDEM_SEATS_MIN: f64 = crate::card::law::HOLDEM_SEATS_MIN as f64;
const HOLDEM_SEATS_MAX: f64 = crate::card::law::HOLDEM_SEATS_MAX as f64;
const HOLDEM_TABLES_MAX: f64 = crate::card::holdem::HOLDEM_TABLES_MAX as f64;
const HOLDEM_STAKE_MAX: usize = crate::card::holdem::HOLDEM_STAKE_MAX;

const GAMBIT_OPS: [&str; 8] = ["sit", "stand", "ready", "unready", "act", "forfeit", "look", "ack"];

fn layout_ok(v: Option<&Value>) -> bool {
    string(v).is_some_and(|k| KG_LAYOUTS.iter().any(|l| l.key == k) || k == KG_OPEN_FIELD.key)
}
fn game_no_ok(v: Option<&Value>) -> bool {
    safe_int(v).is_some_and(|n| n >= 0.0)
}
fn in_list(v: Option<&Value>, list: &[f64]) -> bool {
    js::num(v).is_some_and(|x| list.contains(&x))
}
fn str_in(v: Option<&Value>, list: &[&str]) -> bool {
    string(v).is_some_and(|s| list.contains(&s))
}
fn is_bool(v: Option<&Value>) -> bool {
    matches!(v, Some(Value::Bool(_)))
}

/// `validGambitState(st)`: whether `st` is a state the law could have minted.
pub fn valid_gambit_state(st: &Value) -> bool {
    if !st.is_object() || !layout_ok(get(st, "layout")) {
        return false;
    }
    let Some(tiles) = get(st, "tiles").and_then(Value::as_array) else { return false };
    if tiles.len() != (KG_COLS * KG_ROWS) as usize || !tiles.iter().all(|x| in_list(Some(x), &[0.0, 1.0, 2.0, 3.0])) {
        return false;
    }
    let Some(hazards) = get(st, "hazards").and_then(Value::as_array) else { return false };
    if hazards.len() > KG_MAX_HAZARDS {
        return false;
    }
    for h in hazards {
        if !h.is_object()
            || !int_in(get(h, "col"), 0.0, (KG_COLS - 1) as f64)
            || !int_in(get(h, "row"), 0.0, (KG_ROWS - 1) as f64)
            || !str_in(get(h, "kind"), &KG_HAZARD_KINDS)
            || !is_bool(get(h, "active"))
        {
            return false;
        }
    }
    let Some(pieces) = get(st, "pieces").and_then(Value::as_array) else { return false };
    if pieces.len() > GAMBIT_PIECES_MAX {
        return false;
    }
    let (mut ids, mut cells) = (Vec::new(), Vec::new());
    for p in pieces {
        if !p.is_object() || !int_in(get(p, "id"), 0.0, 10_000.0) {
            return false;
        }
        let id = int(get(p, "id")).unwrap_or(-1.0);
        if ids.contains(&id) || seat(get(p, "side")).is_none() {
            return false;
        }
        if !is_bool(get(p, "king")) || !is_bool(get(p, "ranged")) {
            return false;
        }
        let unit = js::num(get(p, "unit"));
        let king = truthy(get(p, "king"));
        let unit_ok = if king {
            unit.is_some_and(|u| KG_KING_CLASSES.iter().any(|&k| k as f64 == u))
        } else {
            unit.is_some_and(|u| kg_roster().iter().any(|r| r.id as f64 == u))
        };
        if !unit_ok {
            return false;
        }
        if !int_in(get(p, "col"), 0.0, (KG_COLS - 1) as f64) || !int_in(get(p, "row"), 0.0, (KG_ROWS - 1) as f64) {
            return false;
        }
        let col = int(get(p, "col")).unwrap_or(0.0);
        let row = int(get(p, "row")).unwrap_or(0.0);
        let cell = row * KG_COLS as f64 + col;
        if !in_list(tiles.get(cell as usize), &[0.0]) || cells.contains(&cell) {
            return false;
        }
        let max_hp = int(get(p, "maxHp"));
        if !int_in(get(p, "level"), 1.0, 100.0)
            || !int_in(get(p, "maxHp"), 1.0, 10_000.0)
            || !int_in(get(p, "hp"), 1.0, max_hp.unwrap_or(f64::NAN))
            || !int_in(get(p, "atk"), 0.0, 10_000.0)
        {
            return false;
        }
        ids.push(id);
        cells.push(cell);
    }
    if seat(get(st, "turn")).is_none() {
        return false;
    }
    if !int_in(get(st, "actions"), 0.0, KG_ACTIONS_PER_TURN as f64)
        || !int_in(get(st, "round"), 1.0, 1_000_000.0)
        || !is_bool(get(st, "ending"))
    {
        return false;
    }
    let Some(potions) = get(st, "potions").and_then(Value::as_array) else { return false };
    if potions.len() != 2 || !potions.iter().all(|n| int_in(Some(n), 0.0, KG_POTIONS_MAX as f64)) {
        return false;
    }
    match get(st, "over") {
        Some(Value::Null) => true,
        Some(o) if o.is_object() => seat(get(o, "winner")).is_some() && seat(get(o, "fallen")).is_some(),
        _ => false,
    }
}

fn cmd_ok(c: Option<&Value>) -> Option<Value> {
    let c = c?;
    let kind = string(get(c, "type")).filter(|t| KG_COMMANDS.contains(t))?;
    if kind == "end" {
        return Some(json!({ "type": "end" }));
    }
    if !int_in(get(c, "piece"), 0.0, 10_000.0) {
        return None;
    }
    let piece = get(c, "piece").cloned().unwrap_or(Value::Null);
    match kind {
        "move" => (int_in(get(c, "col"), 0.0, (KG_COLS - 1) as f64)
            && int_in(get(c, "row"), 0.0, (KG_ROWS - 1) as f64))
        .then(|| json!({ "type": "move", "piece": piece, "col": get(c, "col"), "row": get(c, "row") })),
        "attack" => int_in(get(c, "target"), 0.0, 10_000.0)
            .then(|| json!({ "type": "attack", "piece": piece, "target": get(c, "target") })),
        _ => Some(json!({ "type": "potion", "piece": piece })),
    }
}

/// `validGambitIn(m)`: a client's word to a table, checked and reshaped, or None.
pub fn valid_gambit_in(m: &Value) -> Option<Value> {
    let op = string(get(m, "op")).filter(|o| GAMBIT_OPS.contains(o))?;
    if !int(get(m, "table")).is_some_and(|t| (0.0..HOLDEM_TABLES_MAX).contains(&t)) {
        return None;
    }
    let table = get(m, "table").cloned().unwrap_or(Value::Null);
    let field = |k: &str| get(m, k).cloned().unwrap_or(Value::Null);
    match op {
        "sit" => {
            let chairs = int(get(m, "chairs")).unwrap_or(f64::NAN);
            if !int_in(get(m, "chairs"), HOLDEM_SEATS_MIN, HOLDEM_SEATS_MAX)
                || !int_in(get(m, "chair"), 0.0, chairs - 1.0)
                || !int_in(get(m, "crown"), 0.0, GAMBIT_CROWN_COUNT - 1.0)
            {
                return None;
            }
            Some(
                json!({ "op": "sit", "table": table, "chair": field("chair"), "chairs": field("chairs"), "crown": field("crown") }),
            )
        }
        "ready" => {
            let army = get(m, "army").and_then(Value::as_array)?;
            if army.len() > KG_MAX_UNITS || !army.iter().all(|x| int_in(Some(x), 0.0, 10_000.0)) {
                return None;
            }
            let crown = get(m, "crown");
            if crown.is_some() && !int_in(crown, 0.0, GAMBIT_CROWN_COUNT - 1.0) {
                return None;
            }
            let stake = get(m, "stake");
            if stake.is_some() && !string(stake).is_some_and(|s| !s.is_empty() && js_len(s) <= HOLDEM_STAKE_MAX) {
                return None;
            }
            let mut out = Map::new();
            out.insert("op".into(), json!("ready"));
            out.insert("table".into(), table);
            out.insert("army".into(), Value::Array(army.clone()));
            if let Some(c) = crown {
                out.insert("crown".into(), c.clone());
            }
            if let Some(s) = stake {
                out.insert("stake".into(), s.clone());
            }
            Some(Value::Object(out))
        }
        "ack" => string(get(m, "j")).filter(|j| game_id_ok(j)).map(|j| json!({ "op": "ack", "table": table, "j": j })),
        "act" => {
            let cmd = cmd_ok(get(m, "cmd"))?;
            game_no_ok(get(m, "gameNo"))
                .then(|| json!({ "op": "act", "table": table, "gameNo": field("gameNo"), "cmd": cmd }))
        }
        "forfeit" | "stand" => {
            let g = get(m, "gameNo");
            if g.is_some() && !game_no_ok(g) {
                return None;
            }
            let mut out = json!({ "op": op, "table": table });
            if let (Some(g), Some(o)) = (g, out.as_object_mut()) {
                o.insert("gameNo".into(), g.clone());
            }
            Some(out)
        }
        _ => Some(json!({ "op": op, "table": table })),
    }
}

fn event_ok(e: &Value) -> bool {
    let Some(t) = string(get(e, "t")) else { return false };
    let s = |k: &str| seat(get(e, k)).is_some();
    let i = |k: &str| int(get(e, k)).is_some();
    let arr = |k: &str| get(e, k).is_some_and(Value::is_array);
    match t {
        "sit" => {
            s("seat")
                && i("chair")
                && string(get(e, "name")).is_some()
                && int_in(get(e, "crown"), 0.0, GAMBIT_CROWN_COUNT - 1.0)
        }
        "leave" => s("seat") && matches!(get(e, "name"), None | Some(Value::Null) | Some(Value::String(_))),
        "ready" | "unready" | "timeout" | "forfeit" => s("seat"),
        "game" => {
            game_no_ok(get(e, "gameNo"))
                && layout_ok(get(e, "layout"))
                && get(e, "crowns")
                    .and_then(Value::as_array)
                    .is_some_and(|c| c.len() == 2 && c.iter().all(|x| int_in(Some(x), 0.0, GAMBIT_CROWN_COUNT - 1.0)))
        }
        "result" => {
            (s("winner") || matches!(get(e, "winner"), Some(Value::Null)))
                && string(get(e, "how")).is_some_and(|h| js_len(h) <= WORD_MAX)
        }
        "end" => s("side"),
        "move" => s("side") && i("piece") && arr("from") && arr("to"),
        "attack" => s("side") && i("piece") && i("target") && i("damage"),
        "potion" => s("side") && i("piece") && i("healed"),
        "hazard" => s("side") && i("piece") && str_in(get(e, "kind"), &KG_HAZARD_KINDS) && i("damage"),
        _ => true,
    }
}

/// `validGambitOut(m)`: the relay's word from a table, checked on the client.
pub fn valid_gambit_out(m: &Value) -> bool {
    if !m.is_object() || !int(get(m, "table")).is_some_and(|t| (0.0..HOLDEM_TABLES_MAX).contains(&t)) {
        return false;
    }
    if let Some(e) = string(get(m, "error")) {
        return js_len(e) <= WORD_MAX;
    }
    if let Some(r) = get(m, "receipt") {
        return string(Some(r)).is_some_and(|r| js_len(r) <= GAMBIT_RECEIPT_MAX);
    }
    let Some(events) = get(m, "events").and_then(Value::as_array) else { return false };
    if events.len() > 64 || !events.iter().all(event_ok) {
        return false;
    }
    let Some(s) = get(m, "state").filter(|s| s.is_object()) else { return false };
    if !int_in(get(s, "chairs"), HOLDEM_SEATS_MIN, HOLDEM_SEATS_MAX) {
        return false;
    }
    let chairs = int(get(s, "chairs")).unwrap_or(0.0);
    let Some(seats) = get(s, "seats").and_then(Value::as_array) else { return false };
    let seat_ok = |x: &Value| {
        x.is_null()
            || (x.is_object()
                && string(get(x, "id")).is_some()
                && string(get(x, "name")).is_some()
                && int_in(get(x, "chair"), 0.0, chairs - 1.0)
                && int_in(get(x, "crown"), 0.0, GAMBIT_CROWN_COUNT - 1.0)
                && get(x, "stake").is_none_or(gambit_stake_ok))
    };
    if seats.len() != 2 || !seats.iter().all(seat_ok) {
        return false;
    }
    if get(s, "pot").is_some_and(|p| !safe_int(Some(p)).is_some_and(|n| n > 0.0)) {
        return false;
    }
    if !game_no_ok(get(s, "gameNo"))
        || !js::finite(get(s, "clockAt"))
        || get(s, "endAt").is_some_and(|e| !js::finite(Some(e)))
    {
        return false;
    }
    if let Some(last) = get(s, "last").filter(|l| !l.is_null()) {
        let ok = last.is_object()
            && (seat(get(last, "winner")).is_some() || matches!(get(last, "winner"), Some(Value::Null)))
            && string(get(last, "how")).is_some()
            && get(last, "game").is_none_or(|g| g.is_null() || valid_gambit_state(g));
        if !ok {
            return false;
        }
    }
    match get(s, "game") {
        Some(Value::Null) => true,
        Some(g) => valid_gambit_state(g) && seats.iter().all(|x| truthy(Some(x))),
        None => false,
    }
}

/// `flipCell([c, r])`: a cell turned about the board's middle.
pub fn flip_cell([c, r]: [i64; 2]) -> [i64; 2] {
    [KG_COLS - 1 - c, KG_ROWS - 1 - r]
}
fn flip_cell_value(v: &Value) -> Value {
    let at = |i: usize| v.as_array().and_then(|a| a.get(i)).and_then(Value::as_f64);
    let n = |x: Option<f64>, top: i64| x.map_or(Value::Null, |x| number(top as f64 - x));
    Value::Array(vec![n(at(0), KG_COLS - 1), n(at(1), KG_ROWS - 1)])
}

/// `flipGambitState(st)`: the state as the guest reads it - turned about the middle, the sides swapped.
pub fn flip_gambit_state(st: &GambitState) -> GambitState {
    let mut out = st.clone();
    let cells = (KG_COLS * KG_ROWS) as usize;
    out.tiles = (0..cells).map(|i| st.tiles.get(cells - 1 - i).copied().unwrap_or(0)).collect();
    for h in &mut out.hazards {
        [h.col, h.row] = flip_cell([h.col, h.row]);
    }
    for p in &mut out.pieces {
        [p.col, p.row] = flip_cell([p.col, p.row]);
        p.side = 1 - p.side;
    }
    out.turn = 1 - st.turn;
    out.potions = [st.potions[1], st.potions[0]];
    out.over = st.over.map(|o| super::law::GambitOver { winner: 1 - o.winner, fallen: 1 - o.fallen });
    out
}

const ROOM_EVENTS: [&str; 8] = ["sit", "leave", "ready", "unready", "timeout", "forfeit", "result", "game"];

/// `flipGambitEvent(e)`: an event as the guest reads it; the room's own stay as they are, a deal's crowns turn.
pub fn flip_gambit_event(e: &Value) -> Value {
    let mut out = e.clone();
    let Some(o) = out.as_object_mut() else { return out };
    if str_in(get(e, "t"), &ROOM_EVENTS) {
        if string(get(e, "t")) == Some("game") {
            let c = |i: usize| get(e, "crowns").and_then(|c| c.get(i)).cloned().unwrap_or(Value::Null);
            o.insert("crowns".into(), Value::Array(vec![c(1), c(0)]));
        }
        return out;
    }
    for k in ["side", "winner", "fallen"] {
        if let Some(s) = seat(get(e, k)) {
            o.insert(k.into(), Value::from(1 - s));
        }
    }
    for k in ["from", "to"] {
        if let Some(v) = get(e, k).filter(|v| v.is_array()) {
            o.insert(k.into(), flip_cell_value(v));
        }
    }
    if let Some(cells) = get(e, "cells").and_then(Value::as_array) {
        o.insert("cells".into(), Value::Array(cells.iter().map(flip_cell_value).collect()));
    }
    out
}

/// `unflipCommand(cmd)`: a command the guest gives, its cell turned back.
pub fn unflip_command(cmd: &Value) -> Value {
    if string(get(cmd, "type")) != Some("move") {
        return cmd.clone();
    }
    let mut out = cmd.clone();
    let n = |k: &str, top: i64| js::num(get(cmd, k)).map_or(Value::Null, |x| number(top as f64 - x));
    if let Some(o) = out.as_object_mut() {
        o.insert("col".into(), n("col", KG_COLS - 1));
        o.insert("row".into(), n("row", KG_ROWS - 1));
    }
    out
}
