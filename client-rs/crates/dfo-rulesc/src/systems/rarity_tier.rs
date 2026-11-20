//! `src/systems/rarityTier.js`: which rarity tiers a piece carries. A rolled tier (magic, rare, legendary) is Loot
//! Rarity's own; a stamped one adds the aetheric and the gilded.

use serde_json::Value;

/// The tiers Loot Rarity rolls (`ROLLED_TIERS`).
pub const ROLLED_TIERS: [&str; 3] = ["magic", "rare", "legendary"];

fn rarity(item: Option<&Value>) -> Option<&str> {
    item?.get("rarity")?.as_str()
}

/// Whether a piece's rarity is a rolled tier (`rolledTier`).
pub fn rolled_tier(item: Option<&Value>) -> bool {
    rarity(item).is_some_and(|r| ROLLED_TIERS.contains(&r))
}

/// Whether a piece carries a stamped tier: rolled, aetheric or gilded (`stampedTier`).
pub fn stamped_tier(item: Option<&Value>) -> bool {
    rolled_tier(item) || matches!(rarity(item), Some("aetheric" | "gilded"))
}
