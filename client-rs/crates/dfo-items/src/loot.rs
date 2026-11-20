//! The loot lists the server sends, as data (`src/systems/loot/loot.js`, `itemLaw.js`): the bounds a list and a
//! stack keep on the wire and the class-to-group names. The client shows what the server rolled and never rolls:
//! `loot.js`'s rolls are server-side or listed as CLIENT-DECIDES in the port's report.

use crate::inventory::GOLD_TEMPLATE;
use crate::item::Item;

/// `LOOT_LIST_MAX`: the most items one list carries.
pub const LOOT_LIST_MAX: usize = 64;
/// `LOOT_ITEM_KEYS_MAX`: the most fields one item carries.
pub const LOOT_ITEM_KEYS_MAX: usize = 48;
/// `LOOT_DEPTH_MAX`: how deep an item's fields nest.
pub const LOOT_DEPTH_MAX: usize = 4;
/// `LOOT_STACK_MAX`: the most one stack on the wire holds.
pub const LOOT_STACK_MAX: f64 = 65_535.0;
/// `GOLD_INT_MAX`: the most gold one count holds (C#'s `int`).
pub const GOLD_INT_MAX: f64 = 2_147_483_647.0;

/// `ITEM_GROUP_NAME_BY_CLASS`: a classic item class's group name.
pub const ITEM_GROUP_NAME_BY_CLASS: [&str; 29] = [
    "Drugs",
    "UselessItems1",
    "Armor",
    "Weapons",
    "MagicItems",
    "Artifacts",
    "MensClothing",
    "Books",
    "Furniture",
    "UselessItems2",
    "ReligiousItems",
    "Maps",
    "WomensClothing",
    "Paintings",
    "Gems",
    "PlantIngredients1",
    "PlantIngredients2",
    "CreatureIngredients1",
    "CreatureIngredients2",
    "CreatureIngredients3",
    "MiscellaneousIngredients1",
    "MetalIngredients",
    "MiscellaneousIngredients2",
    "Transportation",
    "Deeds",
    "Jewellery",
    "QuestItems",
    "MiscItems",
    "Currency",
];

/// The item law's `stackMax(item)`: gold up to one count, any other stack up to the wire's bound.
pub fn stack_max(item: &Item) -> f64 {
    if item.is("Currency", GOLD_TEMPLATE) {
        GOLD_INT_MAX
    } else {
        LOOT_STACK_MAX
    }
}
