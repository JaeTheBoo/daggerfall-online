//! `src/systems/concealment.js`: a blow breaks a Normal-power concealment (chameleon, invisibility, shade). A worn
//! item's power is ended and kept down; a cast one is taken off.

use serde_json::{json, Value};

/// `NORMAL_POWER_CONCEALMENTS`.
pub const NORMAL_POWER_CONCEALMENTS: [&str; 3] = ["chameleonNormal", "invisNormal", "shadeNormal"];

fn is_concealment(a: &Value) -> bool {
    a.get("kind").and_then(Value::as_str).is_some_and(|k| NORMAL_POWER_CONCEALMENTS.contains(&k))
}
fn on(a: &Value, k: &str) -> bool {
    a.get(k).is_some_and(crate::js::truthy)
}

/// `breakNormalPowerConcealment(entity)` on the entity's `activeEffects`: whether one was broken.
pub fn break_normal_power_concealment(effects: &mut Vec<Value>) -> bool {
    if effects.is_empty() {
        return false;
    }
    for a in effects.iter_mut() {
        if on(a, "heldItem") && on(a, "ended") && is_concealment(a) {
            a["endedRounds"] = json!(0);
        }
    }
    let broken: Vec<usize> =
        (0..effects.len()).filter(|&i| is_concealment(&effects[i]) && !on(&effects[i], "ended")).collect();
    if broken.is_empty() {
        return false;
    }
    for &i in &broken {
        let a = &mut effects[i];
        if on(a, "heldItem") {
            a["roundsRemaining"] = json!(0);
            a["ended"] = json!(true);
            a["endedRounds"] = json!(0);
        }
    }
    let mut i = 0;
    effects.retain(|a| {
        let keep = on(a, "heldItem") || !broken.contains(&i);
        i += 1;
        keep
    });
    true
}
