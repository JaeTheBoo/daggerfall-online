//! A potion's kinds for the fight clock (`src/combat/pvpPotions.js`): `pvpPotionKind`, `potionKindsOf` and
//! `pvpPotionBundle`. The clock itself (`PVP_POTION_MS`, `POTION_KINDS`, `pvpPotionRefusal`, `potionWaits`, the drink)
//! is dfo-combat `damage::pvp`. The host hands the bundle's effects (dfo-rulesc `systems::potions` potion_bundle).
//!
//! Left out: the listeners (`setPotionListener`, `setBossPotionListener`, `registerPotionClockHere`) and the fight
//! switch (`setPvpFight`, `playerInPvpFight`, `resetPvpPotions`), which the host keeps as a flag it passes in.
//!
//! CLIENT-DECIDES: only the page cuts a bundle to its first effect in a fight (`src/combat/pvpPotions.js:130`, laid
//! by `src/scenes/hostMagic.js:1803`); a client can skip it.

use serde_json::Value;

/// src/systems/potionRecipes.js `HEAL_SPELL_POINTS_KEY`.
pub const HEAL_SPELL_POINTS_KEY: &str = "Heal-SpellPoints";

/// src/systems/effects.js `isHealHealth(e)`: type 10, sub-type 8.
fn is_heal_health(e: &Value) -> bool {
    e.get("type").and_then(Value::as_f64) == Some(10.0) && e.get("subType").and_then(Value::as_f64) == Some(8.0)
}

/// An effect's kind: health, magicka or other.
fn effect_kind(e: &Value) -> &'static str {
    if is_heal_health(e) {
        "health"
    } else if e.get("key").and_then(Value::as_str) == Some(HEAL_SPELL_POINTS_KEY) {
        "magicka"
    } else {
        "other"
    }
}

/// `pvpPotionKind(item)`: the kind of the bundle's first effect, or None for a bundle with none (or a falsy first).
pub fn pvp_potion_kind(effects: &[Value]) -> Option<&'static str> {
    effects.first().filter(|e| dfo_items::js::truthy(Some(e))).map(effect_kind)
}

/// `potionKindsOf(item, whole)`: the kinds a drink lands, in the clock's order. Out of a fight (`whole`) every effect
/// lands; in one only the first.
pub fn potion_kinds_of(effects: &[Value], whole: bool) -> Vec<&'static str> {
    let landed = if whole { effects } else { &effects[..effects.len().min(1)] };
    ["health", "magicka", "other"].into_iter().filter(|k| landed.iter().any(|e| effect_kind(e) == *k)).collect()
}

/// `pvpPotionBundle(bundle)`: in a fight, a bundle of several effects lands its first alone.
pub fn pvp_potion_bundle(bundle: &Value, fight: bool) -> Value {
    match bundle.get("effects").and_then(Value::as_array) {
        Some(effects) if fight && effects.len() > 1 => {
            let mut b = bundle.clone();
            b["effects"] = Value::Array(effects[..1].to_vec());
            b
        }
        _ => bundle.clone(),
    }
}
