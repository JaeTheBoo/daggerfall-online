//! Which gem of a pack takes a trapped soul (src/systems/soulTraps.js, SoulTrap.cs:117-163): Azura's Star first,
//! then the first empty Soul Trap.

use serde_json::Value;

/// MiscItems.Soul_trap's template index (`SOUL_TRAP_TEMPLATE`).
pub const SOUL_TRAP_TEMPLATE: f64 = 274.0;
/// The Dwarven Dragon's monster id (src/characters/dwarvenDragonId.js): a clockwork has no soul.
pub const DWARVEN_DRAGON_ID: f64 = 512.0;
/// ENCHANTMENT_TYPES.SpecialArtifactEffect.
const SPECIAL_ARTIFACT_EFFECT: f64 = 26.0;
/// ARTIFACTS.AzurasStar.
const AZURAS_STAR: f64 = 9.0;

/// `hasArtifactSubtype(item, AzurasStar)` (src/systems/artifactEffects.js): an enchantment of type 26 with param 9.
pub fn is_azuras_star(it: &Value) -> bool {
    it.get("enchantments").and_then(Value::as_array).is_some_and(|m| {
        m.iter().any(|e| {
            e.get("type").and_then(Value::as_f64) == Some(SPECIAL_ARTIFACT_EFFECT)
                && e.get("param").and_then(Value::as_f64) == Some(AZURAS_STAR)
        })
    })
}

/// The default `isSoulTrap`: a MiscItems piece of template 274.
pub fn is_soul_trap(it: &Value) -> bool {
    it.get("group").and_then(Value::as_str) == Some("MiscItems")
        && it.get("templateIndex").and_then(Value::as_f64) == Some(SOUL_TRAP_TEMPLATE)
}

fn empty(it: &Value) -> bool {
    it.get("trappedSoulType").is_none_or(Value::is_null)
}

/// `fillEmptyTrap(items, soulType, { azurasStarOnly })`: fills the first empty Azura's Star, else (unless
/// `azurasStarOnly`) the first empty Soul Trap, with `soul_type`. Answers the index of the gem filled, or None.
pub fn fill_empty_trap(items: &mut [Value], soul_type: &Value, azuras_star_only: bool) -> Option<usize> {
    if soul_type.as_f64() == Some(DWARVEN_DRAGON_ID) {
        return None;
    }
    let mut at = items.iter().position(|it| is_azuras_star(it) && empty(it));
    if at.is_none() && azuras_star_only {
        return None;
    }
    if at.is_none() {
        at = items.iter().position(|it| is_soul_trap(it) && empty(it));
    }
    let i = at?;
    if let Some(o) = items[i].as_object_mut() {
        o.insert("trappedSoulType".into(), soul_type.clone());
    }
    Some(i)
}
