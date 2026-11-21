//! src/net/patronLaw.js against the JS: conformance/fixtures/rulesd/net_patron.json.

mod common;

use std::collections::HashMap;

use dfo_rulesd::net::patron_law as p;
use serde_json::{json, Value};

fn worth_of(it: &Value) -> f64 {
    let n = |k: &str| it.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let t = |k: &str| dfo_rulesc::js::truthy(it.get(k));
    n("templateIndex") * 3.0
        + if t("rarity") { 50.0 } else { 0.0 }
        + if t("provenance") { 7.0 } else { 0.0 }
        + n("quality") * 11.0
}

fn listings(v: &Value) -> Vec<p::Listing> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|l| p::Listing {
            id: l["id"].as_str().unwrap().into(),
            seller: l["seller"].as_str().unwrap().into(),
            price: l["price"].as_f64().unwrap(),
            worth: l["worth"].as_f64().unwrap(),
            takes: l.get("takes") != Some(&Value::Bool(false)),
        })
        .collect()
}

#[test]
fn patrons() {
    let all = common::cases("net_patron.json");
    let ls = listings(&all.iter().find(|c| c[0] == "listings").unwrap()[2]);
    common::check("net_patron.json", 160, |name, args| {
        let f = |i: usize| common::f(&args[i]);
        let s = |i: usize| args[i].as_str().unwrap_or("");
        match name {
            "listings" => all.iter().find(|c| c[0] == "listings").unwrap()[2].clone(),
            "patronMark" => json!(p::patron_mark(f(0), f(1))),
            "draws" => {
                json!([p::patron_draw(s(0), f(1), s(2)), p::patron_seed(s(0), f(1)), p::patron_minute(s(0), f(1))])
            }
            "patronOdds" => common::num(p::patron_odds(f(0))),
            "patronCap" => common::num(p::patron_cap(f(0))),
            "patronTakes" => json!(p::patron_takes(&args[0])),
            "patronWorth" => common::num(p::patron_worth(&args[0], &worth_of)),
            "patronCands" => {
                json!(p::patron_cands(&ls, f(0), s(1)).into_iter().map(|(l, d)| json!([l.id, d])).collect::<Vec<_>>())
            }
            "patronHour" => {
                let hour: HashMap<String, usize> =
                    serde_json::from_value::<Vec<(String, usize)>>(args[2].clone()).unwrap().into_iter().collect();
                let day: HashMap<String, f64> =
                    serde_json::from_value::<Vec<(String, f64)>>(args[3].clone()).unwrap().into_iter().collect();
                json!(p::patron_hour(&ls, f(0), f(1) as usize, &hour, &day, s(4))
                    .into_iter()
                    .map(|b| json!({ "id": b.id, "seller": b.seller, "price": b.price, "hour": b.hour, "minute": b.minute, "seed": b.seed }))
                    .collect::<Vec<_>>())
            }
            "patronHours" => json!(p::patron_hours(args[0].as_f64(), f(1), f(2))),
            _ => Value::String(format!("unported {name}")),
        }
    });
}
