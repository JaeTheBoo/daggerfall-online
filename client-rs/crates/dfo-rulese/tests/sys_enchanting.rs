//! The enchant chain against the JS: conformance/fixtures/rulese/sys_enchanting.json.

mod common;

use common::{check, f};
use dfo_items::{Item, ItemRules};
use dfo_rulese::systems::enchanting::{apply_enchantments, classic_enchantment_type, Owner};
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
            // the owner's table: the piece in its slot (an equip table of 27, as createEquipTable makes)
            let mut slots: Option<Vec<Option<Item>>> = before["worn"].as_u64().map(|w| {
                let mut s = vec![None; 27];
                s[w as usize] = Some(item.clone());
                s
            });
            let owner = pack.as_mut().map(|p| Owner { items: p, at: None, slots: slots.as_deref_mut() });
            match apply_enchantments(&rules, &mut item, rows, owner, f(&a[2]), a[3] == json!(true)) {
                Err(_) => json!("throw"),
                Ok(_) => {
                    let worn = before["worn"].as_u64().map(|w| slots.as_ref().unwrap()[w as usize].is_some());
                    json!({
                        "item": item.to_value(),
                        "items": pack.map(|p| p.iter().map(Item::to_value).collect::<Vec<_>>()),
                        "worn": worn,
                    })
                }
            }
        }
        other => panic!("unknown case {other}"),
    });
}
