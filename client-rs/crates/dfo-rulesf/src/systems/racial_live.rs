//! The live racial-override predicate: `src/systems/racialLive.js` liveVampirism.

use serde_json::Value;

/// `liveVampirism(entity)`: the vampirism curse entry among the live effects (a racial override not ended), or None.
/// A hole in the list is not a curse.
pub fn live_vampirism(entity: &Value) -> Option<&Value> {
    entity.get("activeEffects")?.as_array()?.iter().find(|a| {
        a.get("kind").and_then(Value::as_str) == Some("racialOverride")
            && a.get("racial").and_then(Value::as_str) == Some("vampirism")
            && !dfo_items::js::truthy(a.get("ended"))
    })
}
