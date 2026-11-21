//! A home's own things into a room and back (src/systems/decor/decorPack.js decorPackTake and decorPackGive, which dfo-rulesc's
//! `systems::decor::pack` waited on): a carried piece taken out of the pack one at a time as a drop moves it, a
//! furnishing out of the deliveries whole, and either given back where it lives. `entity` is the character's JSON.

use dfo_items::{Item, ItemRules};
use serde_json::{Map, Value};

use crate::systems::item::item_transfer::{apply_transfer, SplitStack};

fn furnishing(item: &Value) -> bool {
    dfo_tail::decor::furnish::is_furnishing(Some(item))
}

/// `decorHome(item)`: the list a piece lives in while it stands nowhere, `furnishings` or `items`.
pub fn decor_home(item: &Value) -> &'static str {
    if furnishing(item) {
        "furnishings"
    } else {
        "items"
    }
}

fn list_of<'a>(entity: &'a mut Map<String, Value>, name: &str) -> &'a mut Vec<Value> {
    let v = entity.entry(name).or_insert_with(|| Value::Array(Vec::new()));
    if !v.is_array() {
        *v = Value::Array(Vec::new());
    }
    v.as_array_mut().expect("made an array above")
}

/// `decorPackTake(item)`: the piece at `at` in its home list (`decor_home`) taken to stand in a room. A furnishing
/// leaves whole; a carried piece leaves one of its stack, and never while worn. None when it is no longer there.
/// The lit torch the piece may have been (`clearLightSourceOnLeave`) is the host's to put out.
pub fn decor_pack_take(
    rules: &ItemRules,
    entity: &mut Map<String, Value>,
    home: &str,
    at: usize,
    split: &mut SplitStack,
) -> Option<Value> {
    if home == "furnishings" {
        let Some(Value::Array(list)) = entity.get_mut(home) else { return None };
        if at >= list.len() || !furnishing(&list[at]) {
            return None;
        }
        return Some(list.remove(at));
    }
    if entity.get("items").and_then(|l| l.get(at)).is_some_and(furnishing) {
        // the JS looks for a furnishing in its own home, made on the way, and does not find it there
        list_of(entity, "furnishings");
        return None;
    }
    let Some(Value::Array(pack)) = entity.get_mut("items") else { return None };
    if pack.get(at)?.get("equipSlot").is_some_and(|s| !s.is_null()) {
        return None;
    }
    let mut from: Vec<Item> = pack.drain(..).map(|v| Item(v.as_object().cloned().unwrap_or_default())).collect();
    let mut to = Vec::new();
    let moved = apply_transfer(rules, &mut from, at, 1.0, &mut to, false, split);
    pack.extend(from.into_iter().map(|i| Value::Object(i.0)));
    moved.map(|m| Value::Object(m.0))
}

/// `decorPackGive(item)`: a piece back where it lives. A furnishing joins the deliveries; a carried piece joins the
/// pack's stack it merges with. Answers the index of the record that holds it now, in its home list.
pub fn decor_pack_give(rules: &ItemRules, entity: &mut Map<String, Value>, item: Value) -> usize {
    let home = decor_home(&item);
    let list = list_of(entity, home);
    if home == "furnishings" {
        list.push(item);
        return list.len() - 1;
    }
    let mut held: Vec<Item> = list.drain(..).map(|v| Item(v.as_object().cloned().unwrap_or_default())).collect();
    let at = rules.add_item(&mut held, Item(item.as_object().cloned().unwrap_or_default()), false);
    list.extend(held.into_iter().map(|i| Value::Object(i.0)));
    at
}
