//! src/systems/levelUpAct.js's Oghma act and settles against the JS: conformance/fixtures/rulesf/d_level_up_act.json.

mod common;

use dfo_rulesf::systems::level_up_act as lu;
use dfo_sheet::jsval::JsNum;
use dfo_sheet::{Character, Stat};
use serde_json::{json, Value};

fn spread(v: &Value) -> Option<Vec<f64>> {
    v.as_array()?.iter().map(Value::as_f64).collect()
}

/// The entity and its `oghmaRead` as the page holds them after the load.
fn load(raw: &Value) -> (Character, Value) {
    (serde_json::from_value(raw.clone()).unwrap(), raw.get("oghmaRead").cloned().unwrap_or(Value::Null))
}

fn snap(c: &Character, read: &Value) -> Value {
    let stats: Vec<Value> =
        Stat::ALL.iter().map(|&s| c.stats.as_ref().map_or(Value::Null, |p| json!(p.raw(s)))).collect();
    json!({ "level": c.level, "stats": stats, "ready": c.ready_to_level_up, "pending": c.pending_level,
        "pool": c.pending_bonus_pool, "oghma": c.oghma_level_up, "items": c.items, "read": read })
}

#[test]
fn level_up_act_matches_js() {
    common::check("d_level_up_act.json", 150, |name, a| match name {
        "words" => json!([
            lu::level_now_text(&JsNum::Num(7.0)),
            lu::level_taken_text(3.0, 4.0, 12.0),
            lu::level_taken_text(1.5, 2.0, -0.25)
        ]),
        "entity" => {
            let raw = &a[0];
            let (e, read) = load(raw);
            let spreads: Vec<Value> = {
                let low = dfo_sheet::spread::lowest_spread(e.stats.as_ref(), 30.0);
                vec![
                    json!(low),
                    json!([30, 0, 0, 0, 0, 0, 0, 0]),
                    json!([5, 5, 5, 5, 5, 5, 0, 0]),
                    json!([1, 1]),
                    Value::Null,
                    json!([10, 10, 10, 0, 0, 0, 0, 0]),
                ]
            };
            let (mut acted, mut r) = load(raw);
            let s = spread(&a[1]);
            let answer = lu::oghma_act(&mut acted, &mut r, s.as_deref());
            let settled: Vec<Value> = [false, true]
                .iter()
                .map(|&o| {
                    let (mut c, r) = load(raw);
                    json!([lu::settle_refusal(&mut c, &r, o), snap(&c, &r)])
                })
                .collect();
            let told: Vec<Value> = [0.0, 1.0]
                .iter()
                .map(|&before| {
                    let (mut c, r) = load(raw);
                    lu::settle_told(&mut c, &r, before);
                    snap(&c, &r)
                })
                .collect();
            json!({
                "holds": lu::holds_oghma(&e),
                "readBefore": lu::oghma_read_before(&read),
                "refusals": spreads.iter().map(|x| lu::oghma_refusal(&e, &read, spread(x).as_deref())).collect::<Vec<_>>(),
                "act": [{ "ok": answer.ok, "text": answer.text }, snap(&acted, &r)],
                "settled": settled,
                "told": told,
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
