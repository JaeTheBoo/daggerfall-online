//! The held factions' regard (`src/net/realm/guildReps.js` and `src/net/realm/standingReps.js`): where the server holds the guilds,
//! twenty-two factions' regard is the home's; where it holds standing too, every faction's is. A checkpoint takes the
//! store from the page and the held regard over it. A week of the world's calendar gives a standing below zero a
//! point back, and 112 days take one off a standing above zero.
//!
//! Full paths of the JS this module ports: `src/net/realm/standingReps.js`.

use serde_json::{Map, Value};

use crate::net::v::{arr, is_safe, rec};

/// `GUILD_REP_FACTIONS`: the guilds (`GUILD_FACTION_IDS`), the Divines and the knightly orders, in that order.
pub const GUILD_REP_FACTIONS: [f64; 22] = [
    41.0, 40.0, 42.0, 108.0, 26.0, 21.0, 29.0, 27.0, 35.0, 24.0, 33.0, 22.0, 411.0, 368.0, 410.0, 417.0, 413.0, 409.0,
    415.0, 408.0, 414.0, 416.0,
];
/// `MIN_REPUTATION`, `MAX_REPUTATION` (src/systems/guild/guildFactions.js).
pub const MIN_REPUTATION: f64 = -100.0;
pub const MAX_REPUTATION: f64 = 100.0;
/// `STANDING_RECOVERY_MINUTES`: a week.
pub const STANDING_RECOVERY_MINUTES: f64 = 7.0 * 1440.0;
/// `STANDING_WALK_MINUTES`: 112 days.
pub const STANDING_WALK_MINUTES: f64 = 112.0 * 1440.0;

fn columns(v: Option<&Value>) -> Option<(&Vec<Value>, &Vec<Value>)> {
    let m = rec(v)?;
    let (ids, rep) = (arr(m.get("ids"))?, arr(m.get("rep"))?);
    (ids.len() == rep.len()).then_some((ids, rep))
}

/// JS `Map` key equality (SameValueZero) for the ids a store holds.
fn same_key(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(x), Some(y)) => x == y,
        _ => a == b,
    }
}

fn over(base: Option<&Value>, from: Option<&Value>, held: &dyn Fn(&Value) -> bool) -> Option<Value> {
    let (bids, brep) = columns(base)?;
    let (fids, frep) = columns(from)?;
    // the last of a repeated id wins, as a JS Map's set does
    let mut theirs: Vec<(&Value, &Value)> = Vec::new();
    for (id, r) in fids.iter().zip(frep) {
        if held(id) && is_safe(Some(r)) {
            match theirs.iter_mut().find(|(k, _)| same_key(k, id)) {
                Some(e) => e.1 = r,
                None => theirs.push((id, r)),
            }
        }
    }
    let mut rep: Option<Vec<Value>> = None;
    for (i, id) in bids.iter().enumerate() {
        let Some((_, t)) = theirs.iter().find(|(k, _)| same_key(k, id)) else { continue };
        if crate::js::strict_eq(Some(t), brep.get(i)) {
            continue;
        }
        rep.get_or_insert_with(|| brep.clone())[i] = (*t).clone();
    }
    let rep = rep?;
    let mut out: Map<String, Value> = rec(base)?.clone();
    out.insert("rep".into(), Value::Array(rep));
    Some(Value::Object(out))
}

fn guild_held(id: &Value) -> bool {
    id.as_f64().is_some_and(|x| GUILD_REP_FACTIONS.contains(&x))
}

/// `guildRepsOver`: store `base` with the guilds' regard read from store `from`.
pub fn guild_reps_over(base: Option<&Value>, from: Option<&Value>) -> Value {
    over(base, from, &guild_held).unwrap_or_else(|| base.cloned().unwrap_or(Value::Null))
}

/// `allRepsOver`: store `base` with every faction's regard read from store `from`.
pub fn all_reps_over(base: Option<&Value>, from: Option<&Value>) -> Value {
    over(base, from, &|_| true).unwrap_or_else(|| base.cloned().unwrap_or(Value::Null))
}

/// `heldRepsOver`: every faction's where standing is held (`standingHeld()`), else the guilds'.
pub fn held_reps_over(standing_held: bool, base: Option<&Value>, from: Option<&Value>) -> Value {
    if standing_held {
        all_reps_over(base, from)
    } else {
        guild_reps_over(base, from)
    }
}

fn crossed(from: f64, to: f64, every: f64) -> f64 {
    let f = dfo_motor::jsmath::floor;
    dfo_motor::jsmath::max(0.0, f((to - 1.0) / every) - f((from - 1.0) / every))
}

/// `standingDrift`: the store after the drift from the world's minute `from` to `to`; the store itself (None) when
/// nothing moved.
pub fn standing_drift(store: Option<&Value>, from: f64, to: f64) -> Option<Value> {
    let (_, rep0) = columns(store)?;
    if !(to > from) {
        return None;
    }
    let up = crossed(from, to, STANDING_RECOVERY_MINUTES);
    let down = crossed(from, to, STANDING_WALK_MINUTES);
    // `!up && !down`: NaN is falsy too
    let none = |x: f64| x == 0.0 || x.is_nan();
    if none(up) && none(down) {
        return None;
    }
    let mut rep: Option<Vec<Value>> = None;
    for (i, r) in rep0.iter().enumerate() {
        if !is_safe(Some(r)) {
            continue;
        }
        let v = r.as_f64().unwrap_or(0.0);
        let next = if v < 0.0 {
            crate::js::min(0.0, v + up)
        } else if v > 0.0 {
            crate::js::max(0.0, v - down)
        } else {
            v
        };
        if next == v {
            continue;
        }
        let c = next.clamp(MIN_REPUTATION, MAX_REPUTATION);
        rep.get_or_insert_with(|| rep0.clone())[i] = crate::net::v::num(c);
    }
    let mut out = rec(store)?.clone();
    out.insert("rep".into(), Value::Array(rep?));
    Some(Value::Object(out))
}

/// `standingDrifted`: a fold's save and held clock with the drift paid where the server holds standing; `held.sd`
/// becomes `now`. Answers whether the regard moved.
pub fn standing_drifted(standing_held: bool, save: &mut Value, held: &mut Value, now: f64) -> bool {
    if !standing_held || !crate::js::truthy(Some(held)) || !save.is_object() && !save.is_array() {
        return false;
    }
    let was = held.get("sd").filter(|v| is_safe(Some(v))).and_then(Value::as_f64);
    let mut h = held.as_object().cloned().unwrap_or_default();
    h.insert("sd".into(), crate::net::v::num(now));
    *held = Value::Object(h);
    let Some(was) = was else { return false };
    if !crate::js::truthy(save.get("factionRep")) {
        return false;
    }
    let Some(after) = standing_drift(save.get("factionRep"), was, now) else { return false };
    if let Some(m) = save.as_object_mut() {
        m.insert("factionRep".into(), after);
    }
    true
}
