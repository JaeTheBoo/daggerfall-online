//! The src/ui A-to-H rules against the JS: conformance/fixtures/scenerules/ui_top_ah.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::ui::top::{bank_act_ask, boat_marks, event_map_marks as em, hit_numbers};
use serde_json::{json, Value};

const PIX: f64 = 819.2;

fn translate(x: f64, y: f64) -> [f64; 3] {
    [x * PIX, 0.0, -y * PIX]
}

fn mark_box(v: &Value) -> em::MarkBox {
    em::MarkBox { x0: f(&v["x0"]), y0: f(&v["y0"]), w: f(&v["w"]), h: f(&v["h"]) }
}

fn hit(n: Option<hit_numbers::HitNumber>) -> Value {
    n.map_or(Value::Null, |n| json!({ "kind": n.kind, "text": n.text, "tag": n.tag }))
}

fn boats() -> Vec<Value> {
    let nan = f64::NAN;
    vec![
        json!({ "GameObject": { "position": [100, 5, 200], "activeSelf": true } }),
        json!({ "GameObject": { "position": [100, 5, 200], "activeSelf": true }, "inside": true, "MapPixel": { "X": 10, "Y": 20 } }),
        json!({ "GameObject": { "position": [10.0 * PIX + 50.0, 0, -20.0 * PIX + 30.0], "activeSelf": false }, "MapPixel": { "X": 10, "Y": 20 } }),
        json!({ "GameObject": { "position": [10.0 * PIX - 500.0, 0, 0], "activeSelf": false }, "MapPixel": { "X": 10, "Y": 20 } }),
        json!({ "GameObject": { "position": [serde_json::Number::from_f64(nan).map_or(Value::Null, Value::Number), 0, 1], "activeSelf": false }, "MapPixel": { "X": 3000, "Y": 2500 } }),
        json!({ "MapPixel": { "X": 1.5, "Y": 2 } }),
        json!({ "GameObject": { "activeSelf": true } }),
        json!({}),
        json!({ "GameObject": { "position": [1, 2, 3], "activeSelf": false }, "inside": true, "MapPixel": { "X": 2999, "Y": 0 } }),
    ]
}

#[test]
fn ui_top_ah_matches_js() {
    let all = boats();
    let mut bi = 0;
    let region = |v: &Value| match v.as_f64() {
        Some(17.0) => "Daggerfall".to_string(),
        Some(60.0) => "Skyrim".to_string(),
        _ => String::new(),
    };
    let local = |m: f64| (m == 900.0).then(|| "3:00 PM".to_string());
    let relay = |k: &str| {
        if k == "s.ev1" {
            Some(json!({ "n": 3, "tg": 4 }))
        } else if k.starts_with("5:") {
            Some(json!({ "n": 1.5, "tg": 0 }))
        } else if k == "42" {
            Some(json!({ "n": 5, "tg": 7 }))
        } else {
            None
        }
    };
    let none = |_: &Value| String::new();
    check("ui_top_ah.json", 80, |name, a| match name {
        "boatMarkAt" => {
            let b = &all[bi];
            bi += 1;
            json!(boat_marks::boat_mark_at(b, &translate, PIX).map(|p| [num(p[0]), num(p[1])]))
        }
        "boatCompassPoints" => {
            let cur = a[0].as_u64().map(|x| x as usize);
            let feet = a[1].as_array().map(|v| [f(&v[0]), f(&v[1]), f(&v[2])]);
            json!(boat_marks::boat_compass_points(&all, cur, feet, &translate, PIX))
        }
        "raidMapMarks" => {
            let full = a[2].as_f64() == Some(1.0);
            let host = if full {
                em::RaidMarkHost { region_name: &region, local_time: Some(&local), relay: Some(&relay) }
            } else {
                em::RaidMarkHost { region_name: &none, local_time: None, relay: None }
            };
            json!(em::raid_map_marks(&a[0], f(&a[1]), &host))
        }
        "raidPartyWord" => {
            json!(a[0].as_array().unwrap().iter().map(|t| em::raid_party_word(f(t))).collect::<Vec<_>>())
        }
        "readTip" => json!(em::read_tip(Some(&a[0]), f(&a[1]) as usize, f(&a[2]) as usize)),
        "readRaidMarksIn" => json!(em::read_raid_marks_in(&a[0], mark_box(&a[1]))),
        "raidMarksKey" => json!(em::raid_marks_key(a[0].as_array().unwrap())),
        "readFissureMarksIn" => json!(em::read_fissure_marks_in(&a[0], mark_box(&a[1]))),
        "numberFor" => hit(hit_numbers::number_for(&a[0])),
        "healNumberFor" => hit(hit_numbers::heal_number_for(a[0].as_f64().or(common::tagged(&a[0])), f(&a[1]))),
        "bankActOfType" => {
            let keys = ["Depositing_gold", "Withdrawing_gold", "Withdrawing_Letter", "Repaying_loan", "Borrowing_loan"];
            Value::Object(keys.iter().map(|k| (k.to_string(), json!(bank_act_ask::bank_act_of_type(k)))).collect())
        }
        _ => panic!("unknown case {name}"),
    });
}
