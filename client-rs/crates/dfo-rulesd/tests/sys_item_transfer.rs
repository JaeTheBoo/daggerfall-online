//! src/systems/item/itemTransfer.js against the JS: conformance/fixtures/rulesd/sys_item_transfer.json.

mod common;

use dfo_items::{Item, ItemRules};
use dfo_rulesd::systems::item::item_transfer as t;
use serde_json::{json, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().map_or(Vec::new(), |a| a.iter().map(|x| Item(x.as_object().cloned().unwrap_or_default())).collect())
}
fn item(v: &Value) -> Option<Item> {
    v.as_object().map(|o| Item(o.clone()))
}
fn opt_s(v: &Value) -> Option<String> {
    v.as_str().map(str::to_string)
}
fn cap(v: &Value) -> Option<t::Capacity> {
    v.as_object().map(|c| t::Capacity {
        kg: c.get("kg").and_then(Value::as_f64).unwrap_or(f64::NAN),
        gone: c.get("gone") == Some(&json!(true)),
        name: c.get("name").and_then(Value::as_str).unwrap_or("").into(),
    })
}
/// getQuest is null and CanDropQuestItems is off: questTransferRefused through the port.
fn quest(from_local: bool, to_wagon: bool) -> impl FnMut(&Item) -> bool {
    move |it: &Item| t::quest_transfer_refused(it, None, from_local, to_wagon, false, false).0
}
fn items_out(l: &[Item]) -> Value {
    Value::Array(l.iter().map(|i| Value::Object(i.0.clone())).collect())
}

#[test]
fn item_transfer() {
    let rules = ItemRules::default();
    common::check("sys_item_transfer.json", 900, |name, args| {
        let b = |v: &Value| v == &json!(true);
        match name {
            "planStore" => {
                let o = &args[1];
                let remote = items(&o["remote"]);
                let using_wagon = b(&o["usingWagon"]);
                let store = t::Store {
                    remote: &remote,
                    remote_remains: o.get("remains").filter(|v| !v.is_null()).cloned(),
                    using_wagon,
                    choose_one: b(&o["chooseOne"]),
                    dry_run: b(&o["dryRun"]),
                    ground_refusal: opt_s(&o["groundRefusal"]),
                    store_refusal: opt_s(&o["storeRefusal"]),
                    capacity: cap(&o["capacity"]),
                    bag_loaded: b(&o["bagLoaded"]),
                    wagon_kg: o["wagonKg"].as_f64(),
                };
                t::plan_store(&rules, item(&args[0]).as_ref(), &store, &mut quest(true, using_wagon))
            }
            "planTake" => {
                let bag = items(&args[0]);
                let at = common::f(&args[1]) as usize;
                let e = &args[2];
                let (pack, wagon) = (items(&e["items"]), items(&e["wagonItems"]));
                let taker = e.is_object().then(|| t::Taker {
                    items: &pack,
                    wagon_items: Some(&wagon),
                    bag_items: None,
                    own_wagon_at: None,
                    max_kg: common::f(&e["maxKg"]),
                    extra_kg: common::f(&e["extraKg"]),
                });
                let using_wagon = b(&args[5]);
                t::plan_take(
                    &rules,
                    &bag,
                    at,
                    taker.as_ref(),
                    b(&args[3]),
                    b(&args[4]),
                    using_wagon,
                    false,
                    &mut quest(false, using_wagon),
                )
            }
            "planDropGold" => {
                let o = &args[1];
                let remote = items(&o["remote"]);
                let d = t::DropGold {
                    carried: common::f(&o["carried"]),
                    using_wagon: b(&o["usingWagon"]),
                    remote: &remote,
                    shared: b(&o["shared"]),
                    ground_refusal: opt_s(&o["groundRefusal"]),
                    store_refusal: None,
                    capacity: cap(&o["capacity"]),
                    wagon_kg: None,
                };
                t::plan_drop_gold(&rules, args[0].as_str().unwrap_or(""), &d)
            }
            "parseSplitAmount" => json!(t::parse_split_amount(args[0].as_str(), common::f(&args[1]))),
            "splitRequired" => json!(t::split_required(item(&args[0]).as_ref(), common::f(&args[1]), b(&args[2]))),
            "texts" => {
                let n = common::f(&args[0]);
                json!([
                    t::shared_gold_text(n),
                    t::wagon_full_gold_text(n),
                    t::pack_full_gold_text("", n),
                    t::how_many_items(n)
                ])
            }
            "applyTransfer" => {
                let (mut from, mut to) = (items(&args[0]), items(&args[3]));
                let moved = t::apply_transfer(
                    &rules,
                    &mut from,
                    common::f(&args[1]) as usize,
                    common::f(&args[2]),
                    &mut to,
                    b(&args[4]),
                    &mut |from: &mut Vec<Item>, at: usize, n: f64| {
                        let minted = item(&args[5])?;
                        let had = from[at].get("stackCount").and_then(Value::as_f64).unwrap_or(1.0);
                        from[at].0.insert("stackCount".into(), json!(had - n));
                        Some(minted)
                    },
                );
                json!([moved.map(|m| Value::Object(m.0)), items_out(&from), items_out(&to)])
            }
            "questTransferRefused" => {
                let q = args[1].as_object().map(|q| t::QuestItemView {
                    allow_drop: q.get("allowDrop") == Some(&json!(true)),
                    made_permanent: q.get("madePermanent") == Some(&json!(true)),
                    shelved: q.get("shelved") == Some(&json!(true)),
                });
                let it = item(&args[0]).unwrap();
                let (r, mark, permanent) =
                    t::quest_transfer_refused(&it, q, b(&args[2]), b(&args[3]), b(&args[4]), false);
                let mark = match mark {
                    t::QuestMark::None => Value::Null,
                    t::QuestMark::Dropped => json!(true),
                    t::QuestMark::Picked => json!(false),
                };
                json!([r, mark, permanent])
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
