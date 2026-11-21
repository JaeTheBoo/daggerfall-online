//! Plunder's worth to the captain's log (src/systems/naval/navalTransfer.js `navalLootWorth`). `giveNavalItems`
//! (into a hold or the pack) is the inventory's carry law, held by the host's inventory; not ported here.

use dfo_items::inventory::is_gold_pieces;
use dfo_items::item::Item;

use crate::js::{round, to_int32, to_number};

/// What plunder is worth to the captain's log (`navalLootWorth`): gold pieces their count, every other thing its
/// value (`value_of`, the book's `itemValueOf`) a piece of its stack. `None` entries are skipped.
pub fn naval_loot_worth(items: &[Option<Item>], value_of: &dyn Fn(&Item) -> f64) -> f64 {
    let mut worth = 0.0;
    for it in items.iter().flatten() {
        let s = to_int32(to_number(it.get("stackCount")));
        let n = f64::from(if s == 0 { 1 } else { s }).max(1.0);
        worth += if is_gold_pieces(it) {
            n
        } else {
            let v = value_of(it);
            (if v.is_nan() { 0.0 } else { v }).max(0.0) * n
        };
    }
    round(worth)
}
