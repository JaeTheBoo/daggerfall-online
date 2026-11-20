//! The enchant chain against the JS: conformance/fixtures/rulese/sys_enchanting.json.

mod common;

use common::{check, f};
use dfo_items::{Item, ItemRules};
use dfo_rulese::systems::enchanting::{apply_enchantments, classic_enchantment_type, held_slots, Owner};
use serde_json::{json, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().filter_map(Item::from_value).collect()
}

#[test]
fn enchanting_matches_the_js() {
    let rules = ItemRules::default();
    check("sys_enchanting.json", 250, |name, a| match name {
        "classicType" => classic_enchantment_type(Some(&a[0]).filter(|v| !v.is_null())).unwrap_or(Value::Null),
        "apply" => {
            let before = &a[0];
            let mut item = Item::from_value(&before["item"]).unwrap();
            let rows = a[1].as_array().unwrap();
            let mut pack = before["owner"].get("items").map(items);
            // the piece in its slot, if worn
            let worn: Vec<usize> = before["worn"].as_u64().map(|w| w as usize).into_iter().collect();
            let owner = pack.as_mut().map(|p| Owner { items: p, at: None, worn: &worn });
            match apply_enchantments(&rules, &mut item, rows, owner, f(&a[2]), a[3] == json!(true)) {
                Err(_) => json!("throw"),
                Ok(laid) => {
                    let still = worn.first().map(|w| !laid.cleared.contains(w));
                    json!({
                        "item": item.to_value(),
                        "items": pack.map(|p| p.iter().map(Item::to_value).collect::<Vec<_>>()),
                        "worn": still,
                    })
                }
            }
        }
        "held" => {
            // the piece in the pack at `at` and in the slots marked "P" (the table holds it by its pack index; a
            // record in a slot, even one equal to the piece, is another piece); the host writes it back at the answered
            // index
            let before = &a[0];
            let mut item = Item::from_value(&before["item"]).unwrap();
            let mut pack = items(&before["items"]);
            let slots = before["slots"].as_array().unwrap();
            let at = before["at"].as_u64().unwrap() as usize;
            let table: Vec<(usize, Option<usize>)> =
                slots.iter().map(|s| (s[0].as_u64().unwrap() as usize, (s[1] == json!("P")).then_some(at))).collect();
            let worn = held_slots(&table, at);
            let owner = Owner { items: &mut pack, at: before["at"].as_u64().map(|i| i as usize), worn: &worn };
            let laid = apply_enchantments(&rules, &mut item, a[1].as_array().unwrap(), Some(owner), 0.0, true).unwrap();
            if let Some(i) = laid.at {
                pack[i] = item.clone();
            }
            let slot = |s: &Value| match s[0].as_u64().map(|i| laid.cleared.contains(&(i as usize))) {
                Some(true) => json!([s[0], null]),
                _ => s.clone(),
            };
            json!({
                "item": item.to_value(),
                "items": pack.iter().map(Item::to_value).collect::<Vec<_>>(),
                "at": laid.at.map_or(-1, |i| i as i64),
                "slots": slots.iter().map(slot).collect::<Vec<_>>(),
            })
        }
        other => panic!("unknown case {other}"),
    });
}
