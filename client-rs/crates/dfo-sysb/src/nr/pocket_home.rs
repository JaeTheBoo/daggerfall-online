//! The page's side of a pocket the home rolls (src/systems/pocketHome.js). The page rolls none of it: it asks the
//! home and acts the answer out; with no answer nothing happens.

use dfo_wire::relay::limits::FOE_LEVEL_MAX;
use serde_json::Value;

/// The level a foe's pocket is asked at: its level, whole, from 1 to `FOE_LEVEL_MAX`; None for a townsperson.
pub fn pocket_level(foe_level: Option<&Value>) -> Option<f64> {
    let lv = foe_level.map(|v| crate::js::to_number(Some(v)))?;
    let lv = if lv.is_nan() || lv == 0.0 { 1.0 } else { lv };
    Some(crate::js::min(FOE_LEVEL_MAX as f64, crate::js::max(1.0, lv.trunc())))
}

/// The home's answer as the talk shows it: `{ ok, g }` when it answered, else None.
pub fn pocket_answer(a: &Value) -> Option<(bool, Value)> {
    if !crate::js::truthy(a.get("ok")) {
        return None;
    }
    Some((a.get("got") == Some(&Value::Bool(true)), a.get("g").cloned().unwrap_or(Value::Null)))
}
