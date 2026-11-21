//! Quick loot's rules (src/systems/quickLoot.js): which pieces the take-all leaves by the player's tier, the lines a
//! take says, and when a container is empty. The plaque's highlight and the wheel are the UI's (src/systems/worldHover.js,
//! src/ui/worldPlaque.js); the take's plan is src/systems/item/itemTransfer.js's.

use dfo_items::inventory::is_enchanted;
use dfo_items::weapons::{w, PELLET_TEMPLATE};
use dfo_items::Item;
use serde_json::Value;

/// The pref that names the take-all's tier.
pub const QUICK_LOOT_TIER: &str = "quickLootTier";
/// src/systems/item/itemJunk.js `JUNK_GROUPS`: the gear the ladder grades.
pub const JUNK_GROUPS: [&str; 5] = ["Weapons", "Armor", "Jewellery", "MensClothing", "WomensClothing"];

/// `QUICK_LOOT_FLOORS[tier]`: `all` 0, `magic` Magic's rank, `rare` Rare's.
pub fn quick_loot_floor(tier: Option<&str>) -> f64 {
    match tier {
        Some("magic") => 1.0,
        Some("rare") => 2.0,
        _ => 0.0,
    }
}

/// `takeAllLeaves(item)`: a junk piece always; a piece of gear under the tier's floor while the ladder is on (`on`),
/// never DFU's own magic item, a quiver or a quest's piece.
pub fn take_all_leaves(item: Option<&Item>, tier: Option<&str>, on: bool) -> bool {
    let Some(it) = item else { return false };
    if it.truthy("questItem") {
        return false;
    }
    if it.is_true("junk") {
        return true;
    }
    let floor = quick_loot_floor(tier);
    let ammo = it.is_template(w::ARROW) || it.is_template(PELLET_TEMPLATE);
    if !(floor > 0.0) || !on || !it.group().is_some_and(|g| JUNK_GROUPS.contains(&g)) || ammo {
        return false;
    }
    if !it.truthy("rarity") && is_enchanted(it) {
        return false;
    }
    (dfo_loot::rarity::rarity_rank(it) as f64) < floor
}

/// `QUICK_LOOT_LEFT(n)`.
pub fn quick_loot_left(n: f64) -> String {
    format!("{} left by your quick-loot filter.", crate::js::number_to_string(n))
}

/// `tookItemText(item)`: the row's own name (src/systems/item/itemInfo.js itemNameParts), or "item".
pub fn took_item_text(name: &str) -> String {
    format!("You take the {}.", if name.is_empty() { "item" } else { name })
}

/// `containerEmptied(items)`: nothing left in it.
pub fn container_emptied(items: &[Value]) -> bool {
    !items.iter().any(|v| crate::js::truthy(Some(v)))
}
