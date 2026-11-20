//! The Portal Stone's counter against the JS: conformance/fixtures/scenerules/scenes_portalCounter.json.

mod common;

use common::{check, f, num};
use dfo_items::Item;
use dfo_scenerules::scenes::top::portal_counter::*;
use dfo_sysb::nr::portal_stone::{portal_stone_refusal, shards_held};
use serde_json::{json, Value};

fn items(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|i| Item::from_value(i).unwrap()).collect()
}
fn field(c: &CountField) -> Value {
    json!({ "numeric": c.numeric, "maxCharacters": num(c.max_characters), "initial": c.initial, "label": c.label })
}
fn onto(v: &Value) -> Option<f64> {
    v.as_f64()
}

#[test]
fn scenes_portal_counter_matches_js() {
    check("scenes_portalCounter.json", 130, |name, a| match name {
        "portalCountField" => field(&portal_count_field(f(&a[0]))),
        "parseSplitAmount" => json!(parse_split_amount(a[0].as_str().unwrap(), f(&a[1])).map(num)),
        "ask" => match counter_ask(&items(&a[0]), onto(&a[1])) {
            CounterAsk::Refused(s) => json!({ "refused": s }),
            CounterAsk::Offer { text, .. } => json!({ "offer": text }),
            CounterAsk::Count(c) => json!({ "count": field(&c) }),
        },
        "count" => json!(counter_count(&items(&a[0]), a[1].as_str().unwrap(), f(&a[2])).map(|(_, t)| t)),
        "sale" => {
            let it = items(&a[0]);
            let n = f(&a[2]);
            let why = portal_stone_refusal(shards_held(&it), onto(&a[1]), n);
            json!([why.is_none(), counter_sale_line(&it, n, why.is_none(), None, why.unwrap_or(""))])
        }
        k => panic!("unknown case {k}"),
    });
}
