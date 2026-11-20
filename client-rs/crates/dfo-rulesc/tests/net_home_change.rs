//! What a realm character's home did to its save, against the JS: conformance/fixtures/rulesc/net_home_change.json.

mod common;
mod netkit;

use dfo_rulesc::net::realm::home_change as h;
use netkit::{a, b, f};
use serde_json::{json, Value};

fn only(v: Option<&Value>) -> Option<Vec<f64>> {
    v.and_then(Value::as_array).map(|a| a.iter().map(common::f).collect())
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[][..], Vec::as_slice)
}

#[test]
fn home_change() {
    common::check("net_home_change.json", 1500, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!([
                h::USES_CLAMP,
                h::SKILL_PASS,
                h::SKILL_TOP,
                h::CHANGE_MOST,
                h::GOLD_CHANGE_MOST,
                h::TOLD_MAX,
                h::CHANGE_PIECES_MOST
            ]),
            "countGold" => {
                let (c, p) = h::count_gold(&args[0]);
                json!({ "c": c, "p": p })
            }
            "placeChange" => {
                let mut t = args[0].clone();
                let o = only(a(args, 2));
                let rest = h::place_change(&mut t, a(args, 1), o.as_deref());
                json!({ "rest": rest.to_value(), "target": t })
            }
            "applyChange" => {
                let o = only(a(args, 2));
                let (save, rest) = h::apply_change(a(args, 0), a(args, 1), o.as_deref());
                json!({ "save": save, "rest": rest.to_value() })
            }
            "changeValid" => json!(h::change_valid(a(args, 0))),
            "weighedAlike" => json!(h::weighed_alike(f(args, 0), b(args, 1), a(args, 2))),
            "usesAfter" => json!(h::uses_after(f(args, 0), f(args, 1), f(args, 2), b(args, 3))),
            "changesAfter" => json!(h::changes_after(a(args, 0), f(args, 1))),
            "movedBy" => json!(h::moved_by(list(&args[0]))),
            "goldMoved" => {
                let (c, p) = h::gold_moved(list(&args[0]));
                json!({ "c": c, "p": p })
            }
            "toldOf" => json!(h::told_of(a(args, 0), f(args, 1))),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
