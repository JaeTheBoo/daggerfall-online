//! `src/systems/survival/switch.js`: survival's switch. The tier the prefs shelf stores, whether survival is on, its
//! rules, and whether corpses carry food (survival on, or any online game). The prefs shelf and the page's
//! online flag are the host's.

use serde_json::Value;

use dfo_travel::survival::{rules_for_tier, SurvivalRules};

/// The prefs key.
pub const SURVIVAL_PREF: &str = "survival";
/// The off tier and the default.
pub const SURVIVAL_OFF: &str = "off";
pub const SURVIVAL_DEFAULT: &str = "boons";

/// The tier a stored pref names (src/systems/survival/difficulty.js `tierOfStored`): `false` is off, a tier's name is itself, anything
/// else the default.
pub fn tier_of_stored(v: Option<&Value>) -> &'static str {
    match v {
        Some(Value::Bool(false)) => SURVIVAL_OFF,
        Some(Value::String(s)) if s == "boons" => "boons",
        Some(Value::String(s)) if s == "casual" => "casual",
        Some(Value::String(s)) if s == "hard" => "hard",
        _ => SURVIVAL_DEFAULT,
    }
}

/// Whether survival is on (`survivalOn`).
pub fn survival_on(stored: Option<&Value>) -> bool {
    tier_of_stored(stored) != SURVIVAL_OFF
}

/// The rules of the stored tier (`survivalRules`); None when off.
pub fn survival_rules(stored: Option<&Value>) -> Option<SurvivalRules> {
    rules_for_tier(tier_of_stored(stored))
}

/// Whether corpses carry food (`corpseFoodOn`).
pub fn corpse_food_on(stored: Option<&Value>, online_page: bool) -> bool {
    survival_on(stored) || online_page
}
