//! tradePack.js's rest against the JS (conformance/rulesv/a_market_goods.mjs).
mod common;

use common::{cases, check, f, num};
use serde_json::{json, Value};

use dfo_economy::market::StoresForms;
use dfo_items::law::NoArena;
use dfo_items::{Item, ItemRules};
use dfo_rulesv::market_goods::*;

fn items(v: &Value) -> Vec<Item> {
    v.as_array().map(|l| l.iter().map(|x| Item::from_value(x).unwrap()).collect()).unwrap_or_default()
}
fn texts(v: &Value) -> Vec<String> {
    v.as_array().map(|l| l.iter().map(|x| x.as_str().unwrap().to_string()).collect()).unwrap_or_default()
}
fn lot(l: Option<Vec<Item>>) -> Value {
    l.map_or(Value::Null, |l| Value::Array(l.iter().map(Item::to_value).collect()))
}
fn listed(l: &[Item]) -> Value {
    Value::Array(l.iter().map(Item::to_value).collect())
}

#[test]
fn market_goods() {
    let rules = ItemRules::default();
    let form_list = cases("a_market_goods.json").iter().find(|c| c[0] == "storesForms").map(|c| texts(&c[2])).unwrap();
    let forms: StoresForms = form_list.iter().cloned().collect();
    check("a_market_goods.json", 700, |name, a| match name {
        "storesForms" => json!(form_list),
        "goods" => {
            let mut list = items(&a[0]);
            let mut gold = 50.0;
            let locked = texts(&a[2]);
            let kept = texts(&a[3]);
            let pack = Pack { items: &mut list, gold: &mut gold, wagon_items: f(&a[1]) as usize, locked: &locked };
            let rows = goods(&rules, &NoArena, &forms, &pack, &|p| kept.iter().any(|k| k == p));
            Value::Array(rows.into_iter().map(|r| json!({ "at": r.at, "name": r.name, "why": r.why })).collect())
        }
        "good" => {
            let mut list = items(&a[0]);
            let mut gold = 50.0;
            let locked = texts(&a[2]);
            let at = f(&a[3]) as usize;
            let item = list[at].clone();
            let offered = good_offered(&rules, &NoArena, &list, at);
            let mut pack = Pack { items: &mut list, gold: &mut gold, wagon_items: f(&a[1]) as usize, locked: &locked };
            let took = good_take(&rules, &forms, &mut pack, at, &item);
            let after = took.as_ref().map(|_| listed(pack.items));
            if let Some(h) = took {
                restore(&rules, &mut pack, h);
            }
            json!({ "offered": lot(offered.map(|o| vec![o])).get(0).cloned().unwrap_or(Value::Null), "pick": at, "took": after, "back": listed(pack.items) })
        }
        "wire" => {
            let list = items(&a[1]);
            let entries: Vec<(usize, f64)> =
                a[0].as_array().unwrap().iter().map(|e| (f(&e[0]) as usize, f(&e[1]))).collect();
            lot(wire(&rules, &NoArena, &list, &entries))
        }
        "receive" => {
            let mut list = items(&a[0]);
            let mut gold = f(&a[1]);
            let locked = texts(&a[4]);
            let mut pack = Pack { items: &mut list, gold: &mut gold, wagon_items: 0, locked: &locked };
            let said = receive(&rules, &NoArena, &mut pack, &a[2], a[3].as_str());
            json!({ "ok": said.is_some(), "said": said, "items": listed(pack.items), "gold": num(gold) })
        }
        "goodName" => json!(good_name(&rules, &NoArena, &a[0])),
        other => panic!("unknown case {other}"),
    });
}
