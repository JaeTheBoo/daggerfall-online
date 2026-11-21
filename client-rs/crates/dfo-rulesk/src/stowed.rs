//! The pieces a save holds beyond the character's own five lists (`src/scenes/realmHoldHost.js` `stowedKeysOf`): a
//! room's chest, a ship's hold, a companion's pack, keyed as the realm's ledger keys them, for the shelf that names
//! the pieces the realm has locked.

use dfo_rulesc::systems::item::item_ids::ledger_key_of;
use dfo_rulesc::systems::item::possessed_items::possessed_item_lists;
use serde_json::Value;

/// The character's own lists: the live pack's to say, never the save's.
const OWN_LISTS: [&str; 5] = ["items", "wagonItems", "bagItems", "furnishings", "otherItems"];

/// `stowedKeysOf(save)`: the ledger keys of the stowed pieces, once each, in the order the save holds them (a JS Set's).
pub fn stowed_keys_of(save: &Value) -> Vec<String> {
    // an array spreads into an object of indices, which names no list the walk reads
    let Some(o) = save.as_object() else { return Vec::new() };
    let mut away = o.clone();
    for k in OWN_LISTS {
        away.insert(k.into(), Value::Array(Vec::new()));
    }
    let mut out: Vec<String> = Vec::new();
    for list in possessed_item_lists(&Value::Object(away), false) {
        for k in list.iter().filter_map(ledger_key_of) {
            if !out.contains(&k) {
                out.push(k);
            }
        }
    }
    out
}
