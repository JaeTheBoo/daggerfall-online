//! The yard's and the exchange's acts where the server holds the fleet: the record's readers (`src/systems/yardActs.js`)
//! and the intents the page sends (`src/scenes/yardHeld.js`). The judge's rules (`YARD_RULES`) price and pay on the
//! server's copy of the character; the page shows the record and sends the act.

use serde_json::{json, Map, Value};

use super::shipyard::hull_build_crew;
use crate::decor::val::{fin, get, js_number, js_to_string, safe_int, spread, strict_eq, truthy};
use crate::js::{num, round};

/// `src/net/fortLaw.js` SEA_RING and `src/net/wire.js` WORLD_CELL.
pub const SEA_RING: f64 = 2.0;
pub const WORLD_CELL: f64 = 16.0;

/// `yardShipsOf(entity)`: the character's record of ships (`yardShips`), a fresh list.
pub fn yard_ships_of(entity: Option<&Value>) -> Vec<Value> {
    let copy = |s: &Value| {
        let mut m = spread(Some(s));
        if truthy(s.get("r")) {
            m.insert("r".into(), Value::Object(spread(s.get("r"))));
        }
        Value::Object(m)
    };
    get(entity, "yardShips").and_then(Value::as_array).map_or_else(Vec::new, |a| a.iter().map(copy).collect())
}
/// `yardCargoOf(entity)`: the character's record of goods (`yardCargo`), a fresh copy.
pub fn yard_cargo_of(entity: Option<&Value>) -> Map<String, Value> {
    get(entity, "yardCargo").and_then(Value::as_object).cloned().unwrap_or_default()
}
/// `yardShipOf(entity, uid)`: a ship of the record by her number.
pub fn yard_ship_of(entity: Option<&Value>, uid: Option<&Value>) -> Option<Value> {
    yard_ships_of(entity).into_iter().find(|s| strict_eq(get(Some(s), "u"), uid))
}
/// `hullCrew(h)`: a hull's whole crew (an unknown hull reads the Rowboat's).
pub fn hull_crew(h: Option<&Value>) -> f64 {
    let key = h.map_or_else(|| "undefined".to_string(), js_to_string);
    let hull = key.parse::<i64>().ok().filter(|i| i.to_string() == key).unwrap_or(-1);
    0f64.max(hull_build_crew(hull).floor())
}
/// `yardCrewOf(s)`: the men the record holds aboard (`c`), her whole where no crew act has run on her.
pub fn yard_crew_of(s: Option<&Value>) -> f64 {
    match safe_int(get(s, "c")) {
        Some(c) => c,
        None => hull_crew(Some(get(s, "h").filter(|h| !h.is_null()).unwrap_or(&Value::from(0)))),
    }
}
/// `yardRecOf(s)`: a record's ship as the counter's law reads her (`{ hull, value, upgrades }`).
pub fn yard_rec_of(s: &Value) -> Value {
    let mut up = Map::new();
    for k in ["hold", "rigging", "hull", "guns"] {
        up.insert(k.into(), Value::from(0));
    }
    for (k, v) in spread(s.get("r")) {
        up.insert(k, v);
    }
    let mut out = Map::new();
    if let Some(h) = s.get("h") {
        out.insert("hull".into(), h.clone());
    }
    if let Some(v) = s.get("v") {
        out.insert("value".into(), v.clone());
    }
    out.insert("upgrades".into(), Value::Object(up));
    Value::Object(out)
}

/// `keyPixel(k)`: a port's key (`"x,y"`, its town's map pixel) read back.
pub fn key_pixel(k: Option<&Value>) -> Option<(f64, f64)> {
    let s = k?.as_str()?;
    let (x, y) = s.split_once(',')?;
    let ok = |p: &str| {
        let d = p.strip_prefix('-').unwrap_or(p);
        (1..=5).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())
    };
    (ok(x) && ok(y)).then(|| (js_number(Some(&Value::from(x))), js_number(Some(&Value::from(y)))))
}
/// `cellOfRoom(key)`: a world cell room's `[cx, cy]` (`world:x,y`).
pub fn cell_of_room(key: Option<&Value>) -> Option<(f64, f64)> {
    let s = match key {
        None | Some(Value::Null) => String::new(),
        Some(v) => js_to_string(v),
    };
    let rest = s.strip_prefix("world:")?;
    let (x, y) = rest.split_once(',')?;
    let ok = |p: &str| {
        let d = p.strip_prefix('-').unwrap_or(p);
        (1..=3).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())
    };
    (ok(x) && ok(y)).then(|| (x.parse::<f64>().unwrap_or(f64::NAN), y.parse::<f64>().unwrap_or(f64::NAN)))
}
/// `portNear(place, p)`: whether port pixel `p` lies within the sea's ring of where `place` stands - the town's pixel
/// (`mapPixel`), or any pixel of the road's cell (`room`).
pub fn port_near(place: Option<&Value>, p: (f64, f64)) -> bool {
    let at = get(place, "mapPixel");
    if let (Some(x), Some(y)) = (fin(get(at, "x")), fin(get(at, "y"))) {
        return (x - p.0).abs().max((y - p.1).abs()) <= SEA_RING;
    }
    let Some((cx, cy)) = cell_of_room(get(place, "room")) else { return false };
    let near = |v: f64, c: f64| v >= c * WORLD_CELL - SEA_RING && v < (c + 1.0) * WORLD_CELL + SEA_RING;
    near(p.0, cx) && near(p.1, cy)
}

/// `yardBuy(hull)`'s act: `shipyardBuy { h }`.
pub fn shipyard_buy_args(hull: f64) -> Value {
    json!({ "h": num(hull) })
}
/// `yardSell(uid, share)`'s act: `shipyardSell { u, s }`, `s` her hull's share in thousandths.
pub fn shipyard_sell_args(uid: f64, share: f64) -> Value {
    let sh = if share.is_finite() { share } else { 1.0 };
    let s = round(1000.0 * dfo_motor::jsmath::max(0.0, dfo_motor::jsmath::min(1.0, sh)));
    json!({ "u": num(uid), "s": num(s) })
}
/// `yardRefit(uid, line)`'s act: `shipRefit { u, l }`.
pub fn ship_refit_args(uid: f64, line: &str) -> Value {
    json!({ "u": num(uid), "l": line })
}
/// The port's key as the acts carry it: `String(port?.key ?? '')`.
fn port_key(port: Option<&Value>) -> String {
    match get(port, "key") {
        None | Some(Value::Null) => String::new(),
        Some(k) => js_to_string(k),
    }
}
/// `yardCargoBuy` / `yardCargoSell`'s act: `cargoBuy` or `cargoSell { g, n, p, k }`.
pub fn cargo_args(port: Option<&Value>, good: &str, n: f64, price: f64) -> Value {
    json!({ "g": good, "n": num(n), "p": num(price), "k": port_key(port) })
}
/// `yardCrewBuy` / `yardCrewSell`'s act: `crewBuy` or `crewSell { u, n, p, k }`.
pub fn crew_args(port: Option<&Value>, uid: f64, n: f64, price: f64) -> Value {
    json!({ "u": num(uid), "n": num(n), "p": num(price), "k": port_key(port) })
}
/// The acts' refusals the page shows.
pub const YARD_EXCHANGE_NOT_PORT: &str = "Trade at the exchange in port.";
pub const YARD_EXCHANGE_MOVED: &str = "The exchange's prices have changed. Look at them again.";
pub const YARD_UNKNOWN: &str = "The realm has no record of that. Try again in a moment.";
pub const YARD_NO_HULL: &str = "The shipmaster builds no such ship.";
pub const YARD_REFIT_PORT: &str = "Ships are refitted at a port.";
pub const YARD_REFIT_ALL: &str = "This ship has every refit of that kind.";
pub const YARD_REFIT_DONE: &str = "The shipwright has done the work.";
