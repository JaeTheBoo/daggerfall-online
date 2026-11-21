//! What a craft pays against the JS: conformance/fixtures/scenerules/ui_top_craft.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::ui::top::craft_xp_words::*;
use serde_json::{json, Value};

fn facts(v: &Value) -> Option<RecipeFacts> {
    (!v.is_null()).then(|| RecipeFacts {
        tier: f(&v["tier"]),
        counter_made: v["counter_made"].as_bool().unwrap(),
        first_xp: f(&v["first_xp"]),
        first_pays: v["first_pays"].as_bool().unwrap(),
    })
}

fn limit(v: &Value) -> Option<CraftLimit> {
    (!v.is_null()).then(|| CraftLimit {
        room: f(&v["room"]),
        by: v["by"].as_array().unwrap().iter().map(|b| b.as_str().unwrap().to_string()).collect(),
        rank: v.get("rank").map_or(f64::NAN, f),
    })
}

fn pay(v: &Value) -> CraftPay {
    CraftPay { limit: v.get("limit").and_then(limit), pct: v.get("pct").map_or(0.0, f) }
}

fn strings(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|b| b.as_str().unwrap().to_string()).collect()
}

#[test]
fn ui_top_craft_matches_js() {
    check("ui_top_craft.json", 700, |name, a| match name {
        "craftXpLine" => json!(craft_xp_line(
            &facts(&a[0]).unwrap(),
            f(&a[1]),
            a[2].as_str().unwrap(),
            &pay(&a[3]),
            f(&a[4]),
            a[5].as_bool()
        )),
        "capLine" => json!(cap_line(a[0].as_str().unwrap(), &pay(&a[1]), f(&a[2]))),
        "limitRuleLine" => json!(limit_rule_line(&strings(&a[0]))),
        "paidXp" => num(paid_xp(f(&a[0]), &pay(&a[1]))),
        "craftXpText" => json!(craft_xp_text(facts(&a[0]).as_ref(), &a[1], "Outfitting", limit(&a[2]).as_ref())),
        _ => panic!("unknown case {name}"),
    });
}
