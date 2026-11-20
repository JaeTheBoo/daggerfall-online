//! src/systems/decor/decorPack.js decorPackTake and decorPackGive against the JS: conformance/fixtures/rulesd/sys_decor_pack.json.

mod common;

use dfo_items::ItemRules;
use dfo_rulesd::systems::decor::pack as d;
use serde_json::{json, Value};

#[test]
fn decor_pack() {
    let rules = ItemRules::default();
    common::check("sys_decor_pack.json", 50, |name, args| {
        let mut ent = args[0].as_object().cloned().unwrap();
        match name {
            "decorPackTake" => {
                let home = args[1].as_str().unwrap();
                // splitStack's minted part is the host's: hand the JS's own back
                let minted = common::cases("sys_decor_pack.json")
                    .into_iter()
                    .find(|c| c[0] == "decorPackTake" && c[1] == Value::Array(args.to_vec()))
                    .map(|c| c[2][0].clone());
                let mut split = |from: &mut Vec<dfo_items::Item>, at: usize, n: f64| {
                    let had = from[at].get("stackCount").and_then(Value::as_f64).unwrap_or(1.0);
                    from[at].0.insert("stackCount".into(), json!(had - n));
                    minted.clone().and_then(|m| m.as_object().cloned()).map(dfo_items::Item)
                };
                let r = d::decor_pack_take(&rules, &mut ent, home, common::f(&args[2]) as usize, &mut split);
                json!([r, ent])
            }
            "decorPackGive" => {
                let home = d::decor_home(&args[1]);
                let at = d::decor_pack_give(&rules, &mut ent, args[1].clone());
                json!([home, at, ent])
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
