//! `src/systems/heldFieldSetters.js`: the page fields a held group makes the server's, written into the live character
//! as the save's restore writes them. The faction store's setter rides the save's faction-rep restore and the held
//! regard's merge, which this crate does not hold; the guilds' and the legal standing's are here.

use serde_json::{Map, Value};

/// `HELD_SETTERS.guildMemberships`: the answer's memberships, whole, or none for anything that is not a plain object.
pub fn held_guild_memberships(v: &Value) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.clone()),
        _ => Value::Object(Map::new()),
    }
}

/// `HELD_SETTERS.legalRep`: each region's finite standing, whole; `None` (the field kept) for a value that is no object.
pub fn held_legal_rep(v: &Value) -> Option<Value> {
    let o = v.as_object()?;
    Some(Value::Object(
        o.iter().filter(|(_, n)| n.as_f64().is_some_and(f64::is_finite)).map(|(k, n)| (k.clone(), n.clone())).collect(),
    ))
}
