//! A kill's Renown as the game server tells it to a character's home (`src/net/realm/killRenown.js`): the foe's level,
//! the party it paid for, whether the seat fought without the last blow, and the region it was earned in.

use serde_json::{json, Value};

use crate::net::v::{arr, is_num, rec, whole};

/// `RENOWN_PARTY_COUNT_MAX` (src/net/renown.js).
pub const RENOWN_PARTY_COUNT_MAX: f64 = 8.0;
/// `KILL_REGION_NONE`.
pub const KILL_REGION_NONE: f64 = -1.0;
// shortcut: REGION_NAMES.length (71, regions 0..70) inlined so the crate needs no ARENA2 reader; the fixture holds it.
pub(crate) const REGIONS: f64 = 71.0;

/// `seatRegionOk` (src/net/townSeatLaw.js): a region of REGION_NAMES.
pub fn seat_region_ok(r: Option<&Value>) -> bool {
    whole(r, 0.0, REGIONS - 1.0)
}

/// `killRenownOk`: whether a kill event's Renown fields have their shape.
pub fn kill_renown_ok(ev: Option<&Value>) -> bool {
    let g = |k: &str| ev.and_then(|e| e.get(k));
    if g("p").is_some() && !whole(g("p"), 2.0, RENOWN_PARTY_COUNT_MAX) {
        return false;
    }
    if g("rg").is_some() && !seat_region_ok(g("rg")) {
        return false;
    }
    g("as").is_none() || (is_num(g("as"), 1.0) && g("e").is_none() && g("nb").is_none())
}

/// `killRenownOf`: the Renown a kill event pays (`{ l, p, g }`), or null for a death no blow of the seat's made.
pub fn kill_renown_of(ev: Option<&Value>) -> Value {
    let Some(e) = rec(ev) else { return Value::Null };
    if e.get("k").and_then(Value::as_str) != Some("kill") || is_num(e.get("nb"), 1.0) {
        return Value::Null;
    }
    let or = |k: &str, d: f64| match e.get(k) {
        None | Some(Value::Null) => json!(d),
        Some(v) => v.clone(),
    };
    let mut out = serde_json::Map::new();
    if let Some(l) = e.get("l") {
        out.insert("l".into(), l.clone());
    }
    out.insert("p".into(), or("p", 1.0));
    out.insert("g".into(), or("rg", KILL_REGION_NONE));
    Value::Object(out)
}

/// `killRegionsOk`: one region for each of `n` kills, each a seat's region or none.
pub fn kill_regions_ok(g: Option<&Value>, n: usize) -> bool {
    g.is_none()
        || arr(g).is_some_and(|a| {
            a.len() == n && a.iter().all(|v| is_num(Some(v), KILL_REGION_NONE) || seat_region_ok(Some(v)))
        })
}

/// `killPartiesOk`: one party for each of `n` kills' levels, each 1 to a party's most.
pub fn kill_parties_ok(p: Option<&Value>, n: usize) -> bool {
    p.is_none() || arr(p).is_some_and(|a| a.len() == n && a.iter().all(|v| whole(Some(v), 1.0, RENOWN_PARTY_COUNT_MAX)))
}
