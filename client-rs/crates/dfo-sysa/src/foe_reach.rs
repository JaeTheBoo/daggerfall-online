//! `src/systems/foeReach.js`: a foe that cannot reach the player is no enemy nearby. Aboard and not swimming, a foe in the
//! water is latched `ai.unreachable` each frame, and the nearby-enemies sweep passes it over. A departure from DFU.

use serde_json::Value;

/// `foeInWater(f, seaY)`: an aquatic foe, or one whose controller centre (feet plus `centreOffset`) stands under `seaY`.
pub fn foe_in_water(f: &Value, sea_y: f64) -> bool {
    let Some(ai) = f.get("ai").filter(|a| crate::js::truthy(a)) else { return false };
    if ai.get("swims").is_some_and(crate::js::truthy) {
        return true;
    }
    let y = ai.get("feet").and_then(|f| f.get(1)).and_then(Value::as_f64);
    let off = ai.get("centreOffset").and_then(Value::as_f64).unwrap_or(0.0);
    matches!(y, Some(y) if y.is_finite() && sea_y.is_finite() && y + off < sea_y)
}

/// `markFoeReach(foes, { aboard, seaY })`: each foe with an `ai` latched `unreachable` for this frame.
pub fn mark_foe_reach<'a>(foes: impl IntoIterator<Item = &'a mut Value>, aboard: bool, sea_y: f64) {
    for f in foes {
        if !f.get("ai").is_some_and(crate::js::truthy) {
            continue;
        }
        let un = aboard && foe_in_water(f, sea_y);
        if let Some(ai) = f.get_mut("ai").and_then(Value::as_object_mut) {
            ai.insert("unreachable".into(), Value::Bool(un));
        }
    }
}
