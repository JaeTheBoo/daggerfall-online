//! Holds the dishes to the JS: conformance/fixtures/sysa/a_cook.json, written by conformance/sysa/a_cook.mjs.

mod common;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_sysa::cook_items as cook;

fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
/// No effect in these cases carries a settings key: the feast's gift forms are never asked.
fn no_gift(_: &str, _: &str) -> bool {
    false
}

fn run(name: &str, a: &[Value], want: &Value) -> Value {
    match name {
        "cook.dishes" => Value::Array(
            cook::DISHES
                .iter()
                .map(|d| {
                    let stats: Vec<Value> = d.stats.iter().map(|(k, v)| json!([k, v])).collect();
                    json!([d.id, d.name, d.template_index, stats, d.stamina, d.minutes, d.party])
                })
                .collect(),
        ),
        "cook.renew" => {
            let mut l = arr(&a[0]);
            let ok = cook::renew_dish(&mut l, s(&a[1]), f(&a[2]), &no_gift);
            json!([ok, l])
        }
        "cook.stamina" => num(cook::dish_stamina_factor(&arr(&a[0]))),
        "cook.feed" => {
            let d = cook::dish_of(s(&a[0])).expect("a dish");
            let hand = a[1].as_f64();
            let mut l = arr(&a[2]);
            // the bundle the JS's src/systems/effects.js made, as it stood before the dish's own fields
            let mut base = want[0].get(0).cloned().unwrap_or(Value::Null);
            if let Some(o) = base.as_object_mut() {
                o.remove("stat");
                o.remove("magnitude");
            }
            let mut bundle = |effects: &mut Vec<Value>, _: &str, _: &str, _: f64| {
                effects.push(base.clone());
                base.clone()
            };
            let laid = cook::feed_effect(&mut l, d, hand, &no_gift, &mut bundle);
            json!([laid, l])
        }
        "cook.recipes" => json!(cook::DISH_RECIPES),
        "cook.is" => json!(cook::is_dish(&a[0])),
        "cook.hand" => json!(cook::hand_of_dish(&a[0])),
        "cook.party" => json!(cook::is_party_dish_spell(s(&a[0]))),
        "cook.stands" => json!(cook::dish_stands_line(a[0].as_str().and_then(cook::dish_of))),
        "cook.shared" => {
            let names: Vec<String> = arr(&a[0]).iter().map(|n| s(n).to_string()).collect();
            json!(cook::feast_shared_line(&names))
        }
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn dishes_match_the_js() {
    let all = common::cases("a_cook.json");
    assert!(all.len() >= 500);
    let mut failed = Vec::new();
    for c in &all {
        let (name, a, want) = (s(&c[0]), arr(&c[1]), &c[2]);
        let got = run(name, &a, want);
        if !same(&got, want) && failed.len() < 15 {
            failed.push(format!("{name}({a:?})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
}
