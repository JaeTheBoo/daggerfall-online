//! src/systems/wearLaw.js against the JS: conformance/fixtures/rulesf/s_wear_law.json.

mod common;

use dfo_items::equip::Career;
use dfo_items::{Item, ItemRules};
use dfo_rulesf::systems::wear_law::{self as w, WearVerdict};
use serde_json::{json, Value};

fn worn_list(v: &Value) -> Vec<(String, i32)> {
    v.as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap().to_string(), r[1].as_i64().unwrap() as i32)).collect()
}

#[test]
fn wear_law_matches_js() {
    let rules = ItemRules::default();
    common::check("s_wear_law.json", 500, |_, a| {
        let e = &a[0];
        let items: Vec<Item> = e["items"].as_array().unwrap().iter().map(|v| Item::from_value(v).unwrap()).collect();
        let table: Vec<Option<Item>> = a[1].as_array().unwrap().iter().map(Item::from_value).collect();
        let career = e["career"].as_object().map(|c| Career {
            weapon_armor_shields_bitfield: c["weaponArmorShieldsBitfield"].as_u64().unwrap() as u32,
            forbidden_materials_flags: c["forbiddenMaterialsFlags"].as_u64().unwrap() as u32,
        });
        let told = worn_list(&a[2]);
        let lay: Vec<i32> = a[3].as_array().unwrap().iter().map(|v| v.as_i64().unwrap() as i32).collect();
        let worn = w::worn_of(&table);
        let keep = w::unnamed_slots(&table);
        let v = w::wear_verdict(&rules, &items, &table, career.as_ref(), &told);
        let verdict = match &v {
            WearVerdict::Ok(by) => json!({ "ok": true, "bySlot": by }),
            WearVerdict::No(why) => json!({ "ok": false, "why": why }),
            WearVerdict::Unheld(u) => json!({ "ok": false, "why": "unheld", "unheld": u }),
        };
        let (moved, after) = match &v {
            WearVerdict::Ok(by) => {
                let (moves, t) = w::lay_worn_moves(&rules, &items, &table, by, &lay);
                let after: Vec<Value> = t
                    .iter()
                    .map(|x| x.as_ref().map_or(Value::Null, |it| json!(it.str("uid").unwrap_or("?"))))
                    .collect();
                (json!(!moves.is_empty()), json!(after))
            }
            _ => (Value::Null, Value::Null),
        };
        json!({
            "worn": worn, "keep": keep, "key": w::worn_key(&worn, &keep),
            "slots": items.iter().map(|it| w::wear_slots(&rules, it)).collect::<Vec<_>>(),
            "verdict": verdict, "pieces": w::worn_pieces(&items, &told), "moved": moved, "after": after,
        })
    });
}
