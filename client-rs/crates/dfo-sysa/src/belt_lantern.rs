//! `src/systems/beltLantern.js`: the lantern's own slot. A lantern marked `beltLantern: true` hangs at the waist when
//! lit; one hangs at a time. Items are the save's JSON objects.

use serde_json::Value;

/// Handheld Torches' and DFU's lantern template (`src/systems/playerTorch.js` LANTERN_TEMPLATE).
pub const LANTERN_TEMPLATE: f64 = 248.0;

/// `isLanternItem`.
pub fn is_lantern_item(item: &Value) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(LANTERN_TEMPLATE)
}

/// `src/systems/playerTorch.js` lanternAtWaist: a lantern hangs at the waist when marked, or when the mod's waist switch is on
/// (`waist_switch`: Handheld Torches enabled and its Handling.LanternsAtWaist).
pub fn lantern_at_waist(item: &Value, waist_switch: bool) -> bool {
    if !is_lantern_item(item) {
        return false;
    }
    item.get("beltLantern") == Some(&Value::Bool(true)) || waist_switch
}

/// `beltLanternOf(entity)`: the index of the lantern on the belt in `items`.
pub fn belt_lantern_of(items: &[Value]) -> Option<usize> {
    items.iter().position(|it| it.get("beltLantern") == Some(&Value::Bool(true)) && is_lantern_item(it))
}

/// Where the waist lantern comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaistLantern {
    /// The lit light, hung at the waist.
    Lit,
    /// The belt's lantern (index into the items), unlit.
    Belt(usize),
}

/// `waistLanternOf(entity)`: the lit light where it hangs at the waist, else the one on the belt.
pub fn waist_lantern_of(light: &Value, items: &[Value], waist_switch: bool) -> Option<WaistLantern> {
    if lantern_at_waist(light, waist_switch) {
        Some(WaistLantern::Lit)
    } else {
        belt_lantern_of(items).map(WaistLantern::Belt)
    }
}

/// `hangBeltLantern(entity, item)`: marks `items[at]` (another one there comes off); whether it hangs.
pub fn hang_belt_lantern(items: &mut [Value], at: usize) -> bool {
    if !items.get(at).is_some_and(is_lantern_item) {
        return false;
    }
    for (i, it) in items.iter_mut().enumerate() {
        if i != at && it.get("beltLantern").is_some_and(crate::js::truthy) {
            if let Some(o) = it.as_object_mut() {
                o.remove("beltLantern");
            }
        }
    }
    if let Some(o) = items[at].as_object_mut() {
        o.insert("beltLantern".into(), Value::Bool(true));
    }
    true
}

/// `unhangBeltLantern(item)`: whether it was on the belt.
pub fn unhang_belt_lantern(item: &mut Value) -> bool {
    if !item.get("beltLantern").is_some_and(crate::js::truthy) {
        return false;
    }
    if let Some(o) = item.as_object_mut() {
        o.remove("beltLantern");
    }
    true
}
