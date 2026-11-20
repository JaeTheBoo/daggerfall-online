//! The Resonant Maul (`src/systems/pass/resonantMaul.js`): the Brass Colossus's drop, a Dwarven warhammer of the
//! Legendary rung that no roll lands on. Its record is the law the item law reads; the piece itself is minted where
//! the service says yes (see [`super::host`]), through the item crate's minting.

use serde_json::Value;

/// A warhammer (`WEAPONS_ENUM.Warhammer`), of Dwarven make.
pub const RESONANT_MAUL_TEMPLATE: i64 = 126;
pub const RESONANT_MAUL_MATERIAL: i64 = 4;

/// The legendary's record, as the JS registers it: Resonance, a bane on the season's constructs.
pub const RESONANT_MAUL_JSON: &str = r#"{"id":"resonant-maul","name":"The Resonant Maul","group":"Weapons","templates":[126],"unrolled":true,"affixes":[{"id":"damage","value":30},{"id":"stat","param":"strength","value":12},{"id":"skill","param":32,"value":25}],"enchantment":{"type":ENCH,"param":13},"lore":"Struck from the Colossus's heart-bell. It still rings when brass is near.","power":{"name":"Resonance","kind":"bane","foes":[289,270,290],"pct":40,"brief":"+40% vs Dwemer constructs","text":"This weapon deals 40% more damage to Dwemer constructs: spheres, golems and centurions"},"hint":"The Brass Colossus drops it, in the Dwemer's Breach season"}"#;
/// MAGIC.DEF's Cast When Held.
pub const CAST_WHEN_HELD: i64 = 1;

/// The record as JSON.
pub fn resonant_maul() -> Value {
    serde_json::from_str(&RESONANT_MAUL_JSON.replace("ENCH", &CAST_WHEN_HELD.to_string())).unwrap_or(Value::Null)
}
