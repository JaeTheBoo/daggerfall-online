//! The collapse from exhaustion, against the JS (conformance/dfo-rulesn/f_out_cold.mjs).
mod common;

use common::{check, f, num};
use dfo_rulesn::out_cold::{exhaustion_outcome, mark_out_cold, Exhaustion, RestBody};
use dfo_travel::survival::new_survival;
use serde_json::{json, Value};

#[test]
fn out_cold_matches_js() {
    check("f_out_cold.json", 700, |name, a| match name {
        "outcome" => {
            let b = &a[2];
            let body = RestBody {
                max_health: b["maxHealth"].as_f64(),
                medical: f(&b["medical"]),
                endurance: f(&b["endurance"]),
                rapid: b["rapid"].as_i64().unwrap(),
                career_flags: b["flags"].as_u64().unwrap() as u32,
                max_magicka: b["maxMagicka"].as_f64(),
                max_fatigue: f(&b["maxFatigue"]),
                online: b["online"] == true,
            };
            match exhaustion_outcome(a[0] == true, a[1] == true, &body, a[3] == true, a[4] == true) {
                Exhaustion::Drown { damage, line } => {
                    json!({"kind": "drown", "damage": num(damage), "line": line, "textId": null, "inWater": true})
                }
                Exhaustion::Spent { damage, line } => {
                    json!({"kind": "spent", "damage": num(damage), "line": line, "textId": null, "inWater": false})
                }
                Exhaustion::Rest { text_id, health, fatigue, magicka } => json!({
                    "kind": "rest", "textId": text_id, "health": num(health), "fatigue": num(fatigue), "magicka": num(magicka)
                }),
            }
        }
        _ => {
            let mut s = a[0].as_object().map(|o| {
                let mut s = new_survival(0.0);
                s.last_minute = o["lastMinute"].as_f64();
                if !o["outColdUntil"].is_null() {
                    s.other.insert("outColdUntil".into(), o["outColdUntil"].clone());
                }
                s
            });
            let ok = mark_out_cold(s.as_mut(), a[1].as_f64(), f(&a[2]));
            let till = s.and_then(|s| s.other.get("outColdUntil").cloned()).unwrap_or(Value::Null);
            json!([ok, till])
        }
    });
}
