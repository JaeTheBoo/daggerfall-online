//! Carpenter's stores (src/systems/naval/navalStores.js): timber, pitch and canvas in a boat's hold, counted and
//! spent by her crew's repairs at sea. The stack itself is minted by the item book (`setItemFields`,
//! `mintCondition`) from [`STORES_TEMPLATE`] in [`STORES_GROUP`].

use dfo_items::item::Item;

use crate::js::{to_int32, to_number};

pub const STORES_TEMPLATE: f64 = 1330.0;
pub const STORES_GROUP: &str = "UselessItems2";

/// Whether an item is the stores (`isStores`).
pub fn is_stores(it: &Item) -> bool {
    it.template_index() == Some(STORES_TEMPLATE)
}

/// `Math.max(1, it.stackCount | 0)`.
fn stack(it: &Item) -> f64 {
    f64::from(to_int32(to_number(it.get("stackCount")))).max(1.0)
}

/// How many stores a list of items holds (`storesIn`).
pub fn stores_in(items: &[Item]) -> f64 {
    items.iter().filter(|it| is_stores(it)).map(stack).fold(0.0, |n, s| n + s)
}

/// One store taken from a list: a stack's count down, or the stack gone (`spendStore`). Whether there was one.
pub fn spend_store(items: &mut Vec<Item>) -> bool {
    let Some(i) = items.iter().position(is_stores) else { return false };
    let n = to_number(items[i].get("stackCount"));
    if to_int32(n) > 1 {
        items[i].set_num("stackCount", n - 1.0);
    } else {
        items.remove(i);
    }
    true
}
