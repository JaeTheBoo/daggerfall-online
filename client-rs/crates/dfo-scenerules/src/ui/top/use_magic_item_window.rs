//! The Use Magic Item window's list (`src/ui/useMagicItemWindow.js` `usableMagicItems`): DFU's
//! UpdateUsableMagicItems, which pieces of the pack it offers. The window is the drawing thread's.

use dfo_items::inventory::is_enchanted;
use dfo_items::item::Item;
use dfo_items::powers::kind::CAST_WHEN_USED;
use serde_json::Value;

/// `NO_ITEM_TO_ACTIVATE_TEXT`: what a press says with nothing to use.
pub const NO_ITEM_TO_ACTIVATE_TEXT: &str = "You have no usable magic item";

/// src/systems/item/itemKinds.js `isPotion`: a filled bottle.
fn is_potion(it: &Item) -> bool {
    it.is("UselessItems1", 83)
}

/// `usableMagicItems`: the pack's places, in order, of each enchanted piece with a CastWhenUsed power (once however
/// many it carries), and each potion that is not enchanted. A hole (None) is skipped.
pub fn usable_magic_items(items: &[Option<Item>]) -> Vec<usize> {
    let mut out = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let Some(item) = item else { continue };
        let powers = item.get("enchantments").filter(|e| !e.is_null());
        if is_enchanted(item) && powers.is_some() {
            let used = powers.and_then(Value::as_array).is_some_and(|a| {
                a.iter().any(|e| e.get("type").and_then(Value::as_f64) == Some(CAST_WHEN_USED as f64))
            });
            if used {
                out.push(i);
            }
        } else if is_potion(item) {
            out.push(i);
        }
    }
    out
}
