//! The survival tiers' ids and stored values (`src/systems/survival/difficulty.js` SURVIVAL_TIER_IDS, SURVIVAL_STORED,
//! isStoredTier). The rest of the file (the rules by tier, the stored value's tier) is dfo-rulesc
//! `systems::survival::{status, switch}`.

use serde_json::Value;

/// `SURVIVAL_TIER_IDS`: Off, then the gentlest first.
pub const SURVIVAL_TIER_IDS: [&str; 4] = ["off", "boons", "casual", "hard"];

/// `SURVIVAL_STORED`: each tier's stored pref value (Off is stored as `false`).
pub fn survival_stored(tier: &str) -> Option<Value> {
    match tier {
        "off" => Some(Value::Bool(false)),
        "boons" | "casual" | "hard" => Some(Value::String(tier.into())),
        _ => None,
    }
}

/// `isStoredTier(v)`: a value one of the tiers is stored as.
pub fn is_stored_tier(v: &Value) -> bool {
    match v {
        Value::Bool(false) => true,
        Value::String(s) => matches!(s.as_str(), "boons" | "casual" | "hard"),
        _ => false,
    }
}
