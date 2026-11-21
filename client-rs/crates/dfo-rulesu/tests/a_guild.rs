//! A guild's own powers table against the JS (conformance/dfo-rulesu/a_guild.mjs).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesu::guild_powers::{guild_may_in, logo_facts, master_only, seat_keeper, shop_facts, ware_facts};
use dfo_society::guild_law::GUILD_POWERS_EDITABLE;
use dfo_ui_cards::guild::guild_ware_why;

fn opt(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}

/// The fixture's tagged -0 back to the number the service's JSON carries.
fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s == "#num:-0" => json!(-0.0),
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        v => v.clone(),
    }
}

#[test]
fn guild_powers_match_the_js() {
    check("a_guild.json", 280, |name, a| {
        let a: Vec<Value> = if name == "guildMay" { a.to_vec() } else { a.iter().map(untag).collect() };
        let a = a.as_slice();
        let t2 = untag(&a.get(2).cloned().unwrap_or(Value::Null));
        guild_case(name, a, &t2)
    });
}

fn guild_case(name: &str, a: &[Value], t2: &Value) -> Value {
    match name {
        "guildMay" => {
            json!(a[0]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| guild_may_in(f(r), a[1].as_str().unwrap(), opt(t2)))
                .collect::<Vec<_>>())
        }
        "masterOnly" => json!(master_only(opt(&a[0]), a[1].as_str().unwrap())),
        "guildWareWhy" => json!(guild_ware_why(&shop_facts(opt(&a[0]), opt(&a[2])), &ware_facts(&a[1]))),
        "logoFacts" => {
            let l = logo_facts(&a[0]);
            json!([l.approved, l.under_review, l.may, l.master_only])
        }
        "seatKeeper" => json!(seat_keeper(a[0].as_bool().unwrap(), opt(&a[1]))),
        "editable" => json!(GUILD_POWERS_EDITABLE),
        _ => panic!("unknown case {name}"),
    }
}
