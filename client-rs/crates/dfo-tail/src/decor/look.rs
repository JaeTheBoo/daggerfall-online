//! `src/systems/decor/decorLook.js`: what the decoration look offers for the thing under the crosshair, the access
//! words, and the hover plaque's rows. Words are the English the JS falls back to.

use serde_json::{json, Map, Value};

use super::val::{get, is_str, js_to_string, spread, truthy};

/// `DECOR_USE_MODES`: who may use a chest or a station, in the door's order.
pub const DECOR_USE_MODES: [&str; 4] = ["private", "friends", "party", "guild"];
/// `DECOR_USE_WORDS[mode]`.
pub fn decor_use_word(mode: &str) -> Option<&'static str> {
    match mode {
        "private" => Some("Me"),
        "friends" => Some("Friends"),
        "party" => Some("Party"),
        "guild" => Some("Guild"),
        _ => None,
    }
}
/// `decorUseLabel(mode)`: "Who may use: Me".
pub fn decor_use_label(mode: Option<&str>) -> String {
    format!("Who may use: {}", mode.and_then(decor_use_word).unwrap_or("Me"))
}
/// `decorRestLabel(mode)`: "Who may rest: Friends".
pub fn decor_rest_label(mode: Option<&str>) -> String {
    format!("Who may rest: {}", mode.and_then(decor_use_word).unwrap_or("Me"))
}
/// `decorUseNext(mode)`: the next mode a press moves to (an unknown one moves to the second).
pub fn decor_use_next(mode: Option<&str>) -> &'static str {
    let i = mode.and_then(|m| DECOR_USE_MODES.iter().position(|x| *x == m)).unwrap_or(0);
    DECOR_USE_MODES[(i + 1) % DECOR_USE_MODES.len()]
}
/// `HALL_USE_RANKS`: the lowest rank that may open a hall chest, in the press's order.
pub const HALL_USE_RANKS: [f64; 4] = [3.0, 2.0, 1.0, 0.0];
/// `HALL_USE_WORDS[rank]` by the property's spelling ("3" or 3).
pub fn hall_use_word(rank: &Value) -> Option<&'static str> {
    match js_to_string(rank).as_str() {
        "3" => Some("Everyone"),
        "2" => Some("Members"),
        "1" => Some("Officers"),
        "0" => Some("Guildmaster"),
        _ => None,
    }
}
/// `decorHallRankNext(rank)`.
pub fn decor_hall_rank_next(rank: Option<&Value>) -> f64 {
    let i = rank.and_then(Value::as_f64).and_then(|r| HALL_USE_RANKS.iter().position(|x| *x == r)).unwrap_or(0);
    HALL_USE_RANKS[(i + 1) % HALL_USE_RANKS.len()]
}
/// `decorHallUseLabel(rank)`.
pub fn decor_hall_use_label(rank: Option<&Value>) -> String {
    format!("Who may use: {}", rank.and_then(hall_use_word).unwrap_or("Everyone"))
}
/// `decorUseCircle(social)`: the handles a press on Friends or Party sends - `friends` the friend records (the Map's
/// values), `party` the party's members, `mine` the player's own name (left out of the party).
pub fn decor_use_circle(friends: &[Value], party: &[Value], mine: Option<&Value>) -> (Vec<String>, Vec<String>) {
    let name = |r: &Value| get(Some(r), "name").and_then(Value::as_str).filter(|n| !n.is_empty()).map(str::to_string);
    let f = friends.iter().filter_map(name).collect();
    let mine = mine.and_then(Value::as_str);
    let p = party.iter().filter_map(name).filter(|n| Some(n.as_str()) != mine).collect();
    (f, p)
}

/// `decorAimKind(key, piece)`: decor, container, station, door, roomdoor, base, structural, or None.
pub fn decor_aim_kind(key: Option<&Value>, piece: Option<&Value>) -> Option<&'static str> {
    if truthy(get(piece, "roomDoor")) {
        return Some("roomdoor");
    }
    if truthy(piece) {
        return Some(if truthy(get(piece, "door")) {
            "door"
        } else if truthy(get(piece, "station")) {
            "station"
        } else if truthy(get(piece, "storage")) {
            "container"
        } else {
            "decor"
        });
    }
    let k = key?.as_str()?;
    if k.starts_with("intdoor:") {
        Some("roomdoor")
    } else if k.starts_with("base:") {
        Some("base")
    } else if k.starts_with("container:") || k.starts_with("shelf:") {
        Some("container")
    } else if k.starts_with("exit:") || k.starts_with("act:") || k.starts_with("ladder:") {
        Some("structural")
    } else {
        None
    }
}

fn none_offers() -> Value {
    json!({ "move": false, "duplicate": false, "remove": false, "out": false })
}
/// The aim's kind: its own `kind` where it says one (any value), else [`decor_aim_kind`]'s.
fn kind_of(aim: Option<&Value>) -> Option<Value> {
    match get(aim, "kind") {
        None | Some(Value::Null) => decor_aim_kind(get(aim, "key"), get(aim, "piece")).map(Value::from),
        Some(k) => Some(k.clone()),
    }
}
/// `decorLookOffers(aim)`: `{ move, duplicate, remove, out, rename?, access? }`.
pub fn decor_look_offers(aim: Option<&Value>) -> Value {
    if !truthy(aim) || get(aim, "mayEdit") == Some(&Value::Bool(false)) {
        return none_offers();
    }
    let kind = kind_of(aim);
    let k = kind.as_ref();
    if is_str(k, "roomdoor") {
        return json!({ "move": false, "duplicate": false, "remove": true, "out": false });
    }
    if is_str(k, "base") {
        return json!({ "move": false, "duplicate": false, "remove": false, "out": true });
    }
    let piece = get(aim, "piece");
    if !truthy(piece) {
        return none_offers();
    }
    if !["decor", "container", "station", "door"].iter().any(|s| is_str(k, s)) {
        return none_offers();
    }
    let mut row = Map::new();
    row.insert("move".into(), Value::Bool(true));
    row.insert("duplicate".into(), Value::Bool(!truthy(get(piece, "item"))));
    row.insert("remove".into(), Value::Bool(!truthy(get(aim, "holds"))));
    row.insert("out".into(), Value::Bool(false));
    row.insert("rename".into(), Value::Bool(true));
    if is_str(k, "container") || is_str(k, "station") {
        row.insert("access".into(), Value::Bool(true));
    }
    Value::Object(row)
}

/// `decorPlaque(named, aim)`: the hover plaque's title and its wheel list, or `named` as it was where no row is offered.
pub fn decor_plaque(named: Option<&Value>, aim: Option<&Value>) -> Value {
    let aim_k = aim.filter(|a| truthy(Some(a))).map(|a| {
        let mut m = spread(Some(a));
        m.insert("kind".into(), kind_of(Some(a)).unwrap_or(Value::Null));
        Value::Object(m)
    });
    let offers = decor_look_offers(aim_k.as_ref());
    let on = |k: &str| truthy(offers.get(k));
    let mut actions = Vec::new();
    for (id, label) in [("move", "Move"), ("duplicate", "Duplicate"), ("remove", "Remove"), ("rename", "Rename")] {
        if on(id) {
            actions.push(json!({ "id": id, "label": label }));
        }
    }
    if on("access") {
        let label = match get(aim, "use") {
            u if truthy(u) => u.cloned().unwrap_or(Value::Null),
            _ => Value::String(super::look::decor_use_label(Some("private"))),
        };
        actions.push(json!({ "id": "access", "label": label }));
    }
    if on("out") {
        actions.push(if truthy(get(aim, "holds")) {
            json!({ "id": "out", "label": "Take out", "disabled": true, "why": "it holds something" })
        } else {
            json!({ "id": "out", "label": "Take out" })
        });
    }
    if actions.is_empty() {
        return named.cloned().unwrap_or(Value::Null);
    }
    let mut out = if matches!(named, Some(Value::Object(_) | Value::Array(_))) { spread(named) } else { Map::new() };
    let title = [get(named, "title"), get(aim, "name")]
        .into_iter()
        .find(|v| truthy(*v))
        .flatten()
        .cloned()
        .unwrap_or(Value::from("Piece"));
    out.insert("title".into(), title);
    out.insert("actions".into(), Value::Array(actions));
    Value::Object(out)
}

/// `decorBuiltInPlaque(title, entry, editing)`: a built-in piece's name, and Take out alone while decorating.
pub fn decor_built_in_plaque(title: Option<&Value>, entry: Option<&Value>, editing: bool) -> Value {
    let name = title.filter(|t| truthy(Some(t))).cloned().unwrap_or(Value::from("Piece"));
    let base = get(entry, "baseKey");
    if !editing || !truthy(base) {
        return if truthy(title) { json!({ "title": title }) } else { Value::Null };
    }
    let holds = get(entry, "items").and_then(Value::as_array).is_some_and(|a| !a.is_empty());
    let aim = json!({ "key": base, "kind": "base", "mayEdit": true, "name": name, "holds": holds });
    decor_plaque(Some(&json!({ "title": name })), Some(&aim))
}

const DECOR_VERB_KEYS: [&str; 8] = ["decor:", "base:", "container:", "shelf:", "chair:", "bed:", "door:", "act:decor:"];
/// `decorVerbKey(key)`: a key the decorator writes its verbs on while it browses.
pub fn decor_verb_key(key: Option<&Value>) -> bool {
    key.and_then(Value::as_str).is_some_and(|k| DECOR_VERB_KEYS.iter().any(|p| k.starts_with(p)))
}
/// `decorPressFrame(frame)`: where no plaque is drawn, the decorator's frame with its first verb alone, or None.
pub fn decor_press_frame(frame: Option<&Value>) -> Option<Value> {
    let rows = get(frame, "rows");
    let len = match rows {
        Some(Value::Array(a)) => a.len(),
        Some(Value::String(s)) => crate::js::js_len(s),
        _ => 0,
    };
    if !is_str(get(frame, "kind"), "actions") || !decor_verb_key(get(frame, "key")) || len == 0 {
        return None;
    }
    if truthy(get(frame, "startUnlit")) {
        return None;
    }
    let first = match rows? {
        Value::Array(a) => Value::Array(a[..1].to_vec()),
        Value::String(s) => Value::String(String::from_utf16_lossy(&s.encode_utf16().take(1).collect::<Vec<_>>())),
        _ => return None,
    };
    let mut m = spread(frame);
    m.insert("rows".into(), first);
    Some(Value::Object(m))
}
