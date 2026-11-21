//! src/systems/quest/questActionsExtension.js held to the JS (`conformance/rulesd/quest_qae.mjs`).

mod common;
mod netkit;

use dfo_rulesd::systems::quest::qae::{self, QaeAction, QaeItem};
use serde_json::{json, Map, Value};

use common::{f, num};

fn items(v: &Value) -> Vec<QaeItem> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|it| QaeItem {
            group: it["group"].as_str().map(String::from),
            template_index: f(&it["templateIndex"]),
            quest_item: it["questItem"].as_bool().unwrap(),
            stack_count: it.get("stackCount").map(f),
            time_to_disappear: f(&it["timeForItemToDisappear"]),
        })
        .collect()
}

fn out(list: &[QaeItem]) -> Value {
    Value::Array(
        list.iter()
            .map(|it| {
                let mut o = Map::new();
                o.insert("group".into(), json!(it.group));
                o.insert("templateIndex".into(), num(it.template_index));
                o.insert("questItem".into(), json!(it.quest_item));
                if let Some(s) = it.stack_count {
                    o.insert("stackCount".into(), num(s));
                }
                o.insert("timeForItemToDisappear".into(), num(it.time_to_disappear));
                Value::Object(o)
            })
            .collect(),
    )
}

#[test]
fn qae_matches_the_js() {
    common::check("quest_qae.json", 280, |name, args| match name {
        "parse" => match qae::parse_qae(netkit::st(args, 0)) {
            None => Value::Null,
            Some(QaeAction::RaiseTime { hours, minutes, hours_to, minutes_to, saying_id }) => {
                json!(["RaiseTime", num(hours), num(minutes), num(hours_to), num(minutes_to), num(saying_id)])
            }
            Some(QaeAction::ReducePlayerFatigue { percent, amount }) => {
                json!(["ReducePlayerFatigue", num(percent), num(amount)])
            }
            Some(QaeAction::PlayerPossesses { number_of_items: n, item_class: c, item_sub_class: s }) => {
                json!(["PlayerPossesses", num(n), num(c), num(s)])
            }
            Some(QaeAction::PlayerHandsover { number_of_items: n, item_class: c, item_sub_class: s }) => {
                json!(["PlayerHandsover", num(n), num(c), num(s)])
            }
        },
        "raise" => num(qae::raise_time_update(f(&args[0]), f(&args[1]), f(&args[2]), f(&args[3]), f(&args[4]))),
        "fatigue" => num(qae::reduce_fatigue_update(f(&args[0]), f(&args[1]), f(&args[2]), f(&args[3]))),
        "items" => {
            let mut pack = items(&args[0]["items"]);
            let mut wagon = items(&args[0]["wagonItems"]);
            let (n, c, s) = (f(&args[1]), f(&args[2]), f(&args[3]));
            let has = qae::possesses(&pack, &wagon, n, c, s);
            let done = qae::handsover(&mut pack, &mut wagon, n, c, s);
            json!([has, done, out(&pack), out(&wagon)])
        }
        _ => panic!("unknown case {name}"),
    });
}
