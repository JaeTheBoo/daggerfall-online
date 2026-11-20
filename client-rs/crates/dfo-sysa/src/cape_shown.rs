//! `src/systems/capeShown.js`: whether this player's capes are drawn, and the equip table as the body is drawn.
//! The switch itself is this device's preference (the app's storage keeps it).

use serde_json::Value;

/// The preference the inventory's switch keeps.
pub const CAPE_PREF: &str = "capeShown";
/// The slots a cloak is worn in (`EQUIP_SLOTS.Cloak1`, `Cloak2`).
pub const CAPE_SLOTS: [usize; 2] = [14, 16];

/// `capeShown()` from the stored preference: anything but `false` draws the capes.
pub fn cape_shown(pref: Option<&Value>) -> bool {
    pref != Some(&Value::Bool(false))
}

/// `setCapeShown(on)`: the value stored (`on !== false`).
pub fn cape_pref_value(on: &Value) -> bool {
    on != &Value::Bool(false)
}

/// `drawnEquipTable(entity, shown)` given the entity's equip table: the player's own with its cloak slots emptied
/// while capes are hidden, anyone else's as it is.
pub fn drawn_equip_table(is_player: bool, table: &Value, shown: bool) -> Value {
    let Some(t) = table.as_array() else { return table.clone() };
    let worn = |s: usize| t.get(s).is_some_and(crate::js::truthy);
    if shown || !is_player || !CAPE_SLOTS.iter().any(|&s| worn(s)) {
        return table.clone();
    }
    let mut out = t.clone();
    for s in CAPE_SLOTS {
        if s < out.len() {
            out[s] = Value::Null;
        }
    }
    Value::Array(out)
}

/// `lookCapesHidden(look)`: a look whose `hc` is 1.
pub fn look_capes_hidden(look: &Value) -> bool {
    look.get("hc").and_then(Value::as_f64) == Some(1.0)
}
