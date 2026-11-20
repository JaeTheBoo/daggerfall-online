//! `src/systems/healingSupply.js`: Potions of Healing and of Restore Power on a looting foe, in a J-O pile and on a
//! shop's first shelf. The chances step with the roller's Renown (src/systems/renownLoot.js `quarters`, the caller's).
//! CLIENT-DECIDES: offline the client rolls these potions into its own loot.
#![allow(clippy::neg_cmp_op_on_partial_ord)] // NaN reads as the JS's negated compares read it

use dfo_items::item::Item;
use dfo_loot::generate::{tables, Gen};
use dfo_travel::rest_items::loot_eased;

/// `CLASSIC_RECIPE_KEYS[2]` (healing) and `[4]` (restore power).
pub fn healing_recipe_key() -> f64 {
    tables().recipe_keys.get(2).copied().unwrap_or(f64::NAN)
}
pub fn magicka_recipe_key() -> f64 {
    tables().recipe_keys.get(4).copied().unwrap_or(f64::NAN)
}
pub const HEALING_ENEMY_CHANCE: f64 = 4.0;
pub const HEALING_PILE_CHANCE: f64 = 8.0;
pub const MAGICKA_ENEMY_CHANCE: f64 = 2.0;
pub const MAGICKA_PILE_CHANCE: f64 = 4.0;
pub const HEALING_ENEMY_CHANCE_BEFORE: f64 = 2.0;
pub const HEALING_PILE_CHANCE_BEFORE: f64 = 4.0;

/// The four chances, percent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SupplyChances {
    pub enemy_healing: f64,
    pub enemy_magicka: f64,
    pub pile_healing: f64,
    pub pile_magicka: f64,
}

/// `healingSupplyChances(quarters)`: the chances at `quarters` of the loot buff (4 offline and at Renown 20).
pub fn healing_supply_chances(quarters: f64) -> SupplyChances {
    SupplyChances {
        enemy_healing: loot_eased(HEALING_ENEMY_CHANCE_BEFORE, HEALING_ENEMY_CHANCE, quarters),
        enemy_magicka: loot_eased(0.0, MAGICKA_ENEMY_CHANCE, quarters),
        pile_healing: loot_eased(HEALING_PILE_CHANCE_BEFORE, HEALING_PILE_CHANCE, quarters),
        pile_magicka: loot_eased(0.0, MAGICKA_PILE_CHANCE, quarters),
    }
}

/// `BUILDING_TYPES.Alchemist` and `.GeneralStore`.
pub const BUILDING_ALCHEMIST: f64 = 0.0;
pub const BUILDING_GENERAL_STORE: f64 = 9.0;

/// `healingShelfCount(buildingType, quality)`: an alchemist 2 + a fifth of its quality, a general store 1 + a tenth.
pub fn healing_shelf_count(building_type: f64, quality: f64) -> f64 {
    let q = if quality.is_nan() { 0.0 } else { quality.trunc().max(0.0) };
    if building_type == BUILDING_ALCHEMIST {
        2.0 + (q / 5.0).trunc()
    } else if building_type == BUILDING_GENERAL_STORE {
        1.0 + (q / 10.0).trunc()
    } else {
        0.0
    }
}

/// `maybeAddHealingPotion(items, pct, rolls)`: one roll, and a Potion of Healing on a hit.
pub fn maybe_add_healing_potion(gen: &Gen, items: &mut Vec<Item>, pct: f64, rolls: &mut dyn FnMut() -> f64) -> bool {
    maybe_add(gen, items, pct, rolls, healing_recipe_key())
}
/// `maybeAddMagickaPotion(items, pct, rolls)`: one roll, and a Potion of Restore Power on a hit.
pub fn maybe_add_magicka_potion(gen: &Gen, items: &mut Vec<Item>, pct: f64, rolls: &mut dyn FnMut() -> f64) -> bool {
    maybe_add(gen, items, pct, rolls, magicka_recipe_key())
}
fn maybe_add(gen: &Gen, items: &mut Vec<Item>, pct: f64, rolls: &mut dyn FnMut() -> f64, key: f64) -> bool {
    if !(rolls() * 100.0 < pct) {
        return false;
    }
    items.push(gen.create_potion(key));
    true
}

/// The tabled handler's roll (`installHealingSupply`): a J-O pile (`key` J..O) takes the healing draw, then the
/// magicka draw; any other key nothing.
pub fn pile_supply(gen: &Gen, key: &str, items: &mut Vec<Item>, quarters: f64, rolls: &mut dyn FnMut() -> f64) {
    let i = key.encode_utf16().next().map_or(0.0, |c| f64::from(c) - 64.0);
    if (10.0..=15.0).contains(&i) {
        let c = healing_supply_chances(quarters);
        maybe_add_healing_potion(gen, items, c.pile_healing, rolls);
        maybe_add_magicka_potion(gen, items, c.pile_magicka, rolls);
    }
}
/// The enemy extra's roll: the healing draw, then the magicka draw.
pub fn enemy_supply(gen: &Gen, items: &mut Vec<Item>, quarters: f64, rolls: &mut dyn FnMut() -> f64) {
    let c = healing_supply_chances(quarters);
    maybe_add_healing_potion(gen, items, c.enemy_healing, rolls);
    maybe_add_magicka_potion(gen, items, c.enemy_magicka, rolls);
}
