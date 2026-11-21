//! src/systems/ayleidStones.js: the two stones used, against the JS.

mod common;
mod netkit;

use dfo_items::item::Item;
use dfo_rulesd::systems::ayleid_stones::{use_varla_stone, use_welkynd_stone, Magicka};
use serde_json::{json, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().filter_map(Item::from_value).collect()
}
fn val(list: &[Item]) -> Value {
    Value::Array(list.iter().map(|i| Value::Object(i.0.clone())).collect())
}

#[test]
fn ayleid_stones() {
    common::check("sys_ayleid_stones.json", 50, |name, args| {
        let mut list = items(&args[0]);
        let at = args[1].as_u64().map(|i| i as usize);
        let src = at.unwrap_or_else(|| {
            list.iter()
                .position(|i| i.get("templateIndex").and_then(Value::as_f64).is_some_and(|t| t >= 573.0))
                .unwrap()
        });
        let mut stone = list[src].clone();
        match name {
            "welkynd" => {
                let mut e = args[2].as_object().map(|o| Magicka {
                    magicka: o.get("magicka").map_or(f64::NAN, common::f),
                    max_magicka: o.get("maxMagicka").map_or(f64::NAN, common::f),
                });
                let text = use_welkynd_stone(&mut stone, &mut list, at, e.as_mut());
                json!({ "text": text, "list": val(&list), "stone": Value::Object(stone.0.clone()),
                    "magicka": e.map(|e| common::num(e.magicka)) })
            }
            "varla" => {
                let mut worn: Option<Vec<Option<Item>>> =
                    args[2].as_array().map(|a| a.iter().map(Item::from_value).collect());
                let text = use_varla_stone(&mut stone, &mut list, at, worn.as_deref_mut(), &mut |_, _| {});
                let worn = worn.map(|w| {
                    Value::Array(w.into_iter().map(|i| i.map_or(Value::Null, |i| Value::Object(i.0))).collect())
                });
                json!({ "text": text, "list": val(&list), "stone": Value::Object(stone.0.clone()), "worn": worn })
            }
            _ => panic!("unknown case {name}"),
        }
    });
}
