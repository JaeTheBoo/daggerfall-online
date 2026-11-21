//! `src/net/boatIdentity.js`: a boat is its saved deed's UID; a cabin's descriptor and a bank's cabin link read.
//! (dfo-wire's relay hub reads the same cabin privately; this is the page's.)

use serde_json::{json, Value};

use crate::js::is_safe_integer;
use crate::peer::util::get;

/// src/net/boatIdentity.js `boatUid`: a positive safe integer.
pub fn boat_uid(uid: Option<&Value>) -> bool {
    uid.and_then(Value::as_f64).is_some_and(|u| is_safe_integer(u) && u > 0.0)
}

fn vec3(v: Option<&Value>) -> Option<Vec<Value>> {
    let a = v?.as_array()?;
    (a.len() == 3 && a.iter().all(|n| n.as_f64().is_some_and(|x| x.is_finite() && x.abs() <= 1e9))).then(|| a.clone())
}

fn hull_ok(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|h| [2.0, 3.0, 4.0].contains(h))
}

/// src/net/boatIdentity.js `readSailingCabin`: `{ v: 1, uid, hull, origin, deck, yaw }`, or None.
pub fn read_sailing_cabin(v: Option<&Value>) -> Option<Value> {
    if get(v, "v").and_then(Value::as_f64) != Some(1.0) || !boat_uid(get(v, "uid")) {
        return None;
    }
    let hull = hull_ok(get(v, "hull"))?;
    let origin = vec3(get(v, "origin"))?;
    let deck = vec3(get(v, "deck"))?;
    let yaw = get(v, "yaw").and_then(Value::as_f64).filter(|y| y.is_finite() && y.abs() <= 1e9)?;
    Some(json!({ "v": 1, "uid": get(v, "uid"), "hull": hull, "origin": origin, "deck": deck, "yaw": yaw }))
}

/// src/net/boatIdentity.js `readBankCabinLink`: `{ v: 1, uid, hull, type }` - a sloop (hull 2) is type 0, a ship type 1.
pub fn read_bank_cabin_link(v: Option<&Value>) -> Option<Value> {
    if get(v, "v").and_then(Value::as_f64) != Some(1.0) || !boat_uid(get(v, "uid")) {
        return None;
    }
    let ty = get(v, "type").and_then(Value::as_f64).filter(|t| *t == 0.0 || *t == 1.0)?;
    let hull = hull_ok(get(v, "hull"))?;
    if (if hull == 2.0 { 0.0 } else { 1.0 }) != ty {
        return None;
    }
    Some(json!({ "v": 1, "uid": get(v, "uid"), "hull": hull, "type": ty }))
}
