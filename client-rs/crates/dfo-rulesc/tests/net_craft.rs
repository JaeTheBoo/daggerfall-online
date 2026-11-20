//! A craft's pieces against the JS: conformance/fixtures/rulesc/net_craft.json.

mod common;
mod netkit;

use dfo_items::ItemRules;
use dfo_rulesc::net::realm::craft_book as cb;
use netkit::{a, b};
use serde_json::{json, Value};

#[test]
fn craft() {
    let rules = ItemRules::default();
    common::check("net_craft.json", 1500, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => {
                let lists: serde_json::Map<String, Value> =
                    cb::CRAFT_LISTS.iter().map(|(k, v)| ((*k).into(), json!(v))).collect();
                json!([cb::CRAFT_PIECES_MOST, cb::CRAFT_COUNT_MOST, lists])
            }
            "craftAnswerOk" => json!(cb::craft_answer_ok(&rules, a(args, 0).filter(|v| !v.is_null()))),
            "craftLaid" => {
                let mut t = args[0].clone();
                let mut n = 0;
                let first = args[2].as_f64();
                let mut mint = || {
                    let u = format!("{:016x}", first.unwrap_or(0.0) as u64 + n);
                    n += 1;
                    Some(u)
                };
                let m: Option<&mut dyn FnMut() -> Option<String>> =
                    if first.is_some() { Some(&mut mint) } else { None };
                let laid = cb::craft_laid(&rules, &mut t, a(args, 1).filter(|v| !v.is_null()), m, b(args, 3));
                json!({ "laid": laid, "target": t })
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
