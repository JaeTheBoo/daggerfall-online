//! src/systems/smithItems.js: the repair kits and the craft's words, against the JS.

mod common;
mod netkit;

use dfo_items::item::Item;
use dfo_items::naming::NameOpts;
use dfo_items::ItemRules;
use dfo_rulesd::systems::smith_items::*;
use dfo_sea::js::Mulberry32;
use netkit::f;
use serde_json::{json, Value};

fn item(v: &Value) -> Item {
    Item::from_value(v).unwrap_or_default()
}
fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(item).collect()
}
fn val(list: &[Item]) -> Value {
    Value::Array(list.iter().map(|i| Value::Object(i.0.clone())).collect())
}

#[test]
fn smith_items() {
    let rules = ItemRules::default();
    let name = |it: &Item| rules.item_long_name(it, NameOpts::default());
    common::check("sys_smith_items.json", 400, |cname, args| match cname {
        "ceilingText" => json!(kit_ceiling_text(Some(&item(&args[0])))),
        "metalName" => json!(kit_metal_name(Some(&item(&args[0])))),
        "mends" => {
            let m =
                if args[0] == "any" { KitMetal::Any } else { KitMetal::Metal(args[0].as_f64().unwrap_or(f64::NAN)) };
            json!(kit_mends(m, Some(&item(&args[1]))))
        }
        "ceiling" => common::num(kit_ceiling(&item(&args[0]), Some(&item(&args[1])))),
        "gives" => json!(kit_gives(&item(&args[0]), Some(&item(&args[1])))),
        "targets" => {
            let list = items(&args[0]);
            let at = f(args, 1) as usize;
            json!(repair_kit_targets(&list[at], Some(at), &list))
        }
        "use" => {
            let mut list = items(&args[0]);
            let at = f(args, 1) as usize;
            let kit = list[at].clone();
            let aim = args[3].as_u64().map(|a| a as usize);
            let out = repair_kit_use(&kit, &mut list, Some(at), aim, args[2] == true, None, &name, &mut |_, _| {});
            let out = match out {
                KitUse::Choose { targets, labels, .. } => json!({ "choose": targets, "labels": labels }),
                KitUse::Said { text, refused } => json!({ "text": text, "refused": refused }),
            };
            json!({ "out": out, "items": val(&list) })
        }
        "crafted" => json!(crafted_text(&items(&args[0]), &name)),
        "stored" => json!(stored_text(args[0].as_str().unwrap(), f(args, 1))),
        "fieldKit" => {
            let mut list = Vec::new();
            let mut m = Mulberry32::new(f(args, 1) as u32);
            let hit = maybe_add_field_kit(&mut list, f(args, 0), &mut || m.next_f64(), &Item::default);
            json!([hit, list.len()])
        }
        _ => panic!("unknown case {cname}"),
    });
}
