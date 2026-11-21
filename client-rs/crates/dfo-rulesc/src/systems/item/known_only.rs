//! src/systems/item/knownItemsOnly.js: a save from a newer realm loses the pieces whose template this build does not have.
//!
//! Full paths of the JS this module ports: `src/systems/item/knownItemsOnly.js`.

use dfo_items::templates::TemplateBook;
use dfo_realm::save::{saved_item_lists, ListKind};
use serde_json::Value;

/// The Roleplay & Realism: Items rows, known whether registered or not (src/systems/roleplayRealismItems/rriItems.js RRI_TEMPLATES).
pub const RRI_INDEXES: [f64; 14] =
    [513.0, 514.0, 515.0, 516.0, 517.0, 518.0, 519.0, 520.0, 521.0, 522.0, 523.0, 524.0, 525.0, 526.0];

fn unknown(book: &TemplateBook, it: &Value) -> bool {
    let Some(t) = it.get("templateIndex").and_then(Value::as_f64).filter(|t| t.fract() == 0.0) else { return false };
    (it.is_object() || it.is_array()) && book.by_index(t).is_none() && !RRI_INDEXES.contains(&t)
}

/// `dropUnknownItems(snap)`: every unknown piece out of every item list the save holds, the lit light's index found
/// again. A list the JS builds fresh (a companion's worn gear, a quest's one item) counts its unknown pieces but keeps
/// them, as the JS's splice on its copy does (a room's `decorOwn` too). Answers how many went.
pub fn drop_unknown_items(book: &TemplateBook, snap: &mut Value) -> usize {
    let lit_at = snap.get("lightSourceIndex").and_then(Value::as_f64).unwrap_or(-1.0);
    let lit = snap
        .get("items")
        .and_then(Value::as_array)
        .and_then(|l| (lit_at >= 0.0 && lit_at.fract() == 0.0).then(|| l.get(lit_at as usize)).flatten())
        .cloned();
    let mut lit_pos = lit.as_ref().map(|_| lit_at as usize);
    let mut gone = 0;
    for at in saved_item_lists(snap, None) {
        let Some(held) = snap.pointer_mut(&at.pointer) else { continue };
        match (at.kind, held) {
            (ListKind::Array, Value::Array(list)) => {
                let pack = at.pointer == "/items";
                for i in (0..list.len()).rev() {
                    if unknown(book, &list[i]) {
                        list.remove(i);
                        gone += 1;
                        if pack {
                            lit_pos = lit_pos.and_then(|p| match p.cmp(&i) {
                                std::cmp::Ordering::Less => Some(p),
                                std::cmp::Ordering::Equal => None,
                                std::cmp::Ordering::Greater => Some(p - 1),
                            });
                        }
                    }
                }
            }
            // the JS's `listsOf(Object.values(o))` makes the values one fresh list: a value that is an unknown piece is
            // counted and kept, and a value that is a list is never walked
            (ListKind::Values | ListKind::Objects, Value::Object(o)) => {
                gone += o.values().filter(|v| unknown(book, v)).count()
            }
            (ListKind::One, v) => gone += usize::from(unknown(book, v)),
            _ => {}
        }
    }
    if gone > 0 && snap.get("items").is_some_and(Value::is_array) {
        let index = match &lit {
            Some(l) if crate::js::truthy(Some(l)) => {
                if l.is_object() || l.is_array() {
                    lit_pos.map_or(-1.0, |p| p as f64)
                } else {
                    let items = snap.get("items").and_then(Value::as_array);
                    items.and_then(|i| i.iter().position(|x| x == l)).map_or(-1.0, |p| p as f64)
                }
            }
            _ => -1.0,
        };
        if let Some(m) = snap.as_object_mut() {
            m.insert("lightSourceIndex".into(), crate::js::number(index));
        }
    }
    gone
}
