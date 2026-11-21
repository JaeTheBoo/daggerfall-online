//! src/systems/stationFeeActs.js, src/systems/portalActs.js, src/systems/courtActs.js, src/systems/serviceActs.js SERVICE_RULES and src/systems/travel/seaLegsMend.js against the
//! JS: conformance/fixtures/rulesd/sys_realm_acts.json.

mod common;

use dfo_economy::trade_modes::Skills;
use dfo_items::{Item, ItemRules};
use dfo_rulesd::systems::act_place::{deduct_gold, total_gold_amount, Seat};
use dfo_rulesd::systems::card::card_pack_acts::ActAnswer;
use dfo_rulesd::systems::service_acts::{donate_rule, rent_room_rule, summon_rule, Knight, ServiceWorld};
use dfo_rulesd::systems::{court_acts, portal_acts, sea_legs_mend, station_fee_acts};
use serde_json::{json, Value};

const NP: f64 = 32768.0;

fn answer(a: ActAnswer) -> Value {
    json!({ "ok": a.ok, "text": a.text })
}

/// The seat a case's act sits at: its `at` and the place the JS reader answered for it.
fn seat(a: &Value, place: &Value) -> Seat {
    match (a.get("at").and_then(Value::as_str), place) {
        (None, _) | (Some(""), _) => Seat::Unseated,
        (Some(_), Value::Null) => Seat::Unknown,
        (Some(_), p) => Seat::At(p.clone()),
    }
}

fn items_of(v: &Value) -> Vec<Item> {
    v.as_array().unwrap().iter().map(|i| Item(i.as_object().cloned().unwrap())).collect()
}

fn kernel(name: &str) -> Option<Box<dyn Fn(f64, f64) -> bool>> {
    let isle = |cx: f64, cz: f64, r: f64| -> Box<dyn Fn(f64, f64) -> bool> {
        Box::new(move |x, z| dfo_motor::jsmath::hypot2(x - cx, z - cz) > r)
    };
    match name {
        "isle" => Some(isle(10.5 * NP, 20.5 * NP, 0.6 * NP)),
        "small" => Some(isle(10.5 * NP, 20.5 * NP, 0.15 * NP)),
        "wall" => Some(Box::new(|x: f64, _z: f64| (x - 10.5 * NP).abs() >= 0.2 * NP)),
        _ => None,
    }
}

#[test]
fn realm_acts() {
    let rules = ItemRules::default();
    let stands = |_: &Value| true;
    common::check("sys_realm_acts.json", 690, |name, args| match name {
        "purse" => {
            let mut e = json!({ "items": args[1] });
            if !args[0].is_null() {
                e["goldPieces"] = args[0].clone();
            }
            let total = total_gold_amount(&e);
            let owed = deduct_gold(&mut e, dfo_rulesd::js::to_number(Some(&args[2])));
            json!([common::num(total), common::num(owed), e])
        }
        "stationFee" => {
            let mut e = json!({ "goldPieces": args[1], "items": args[2] });
            let a = if args[0].is_null() { json!({}) } else { json!({ "f": args[0] }) };
            let why = station_fee_acts::station_fee_refusal(&e, &a);
            let r = station_fee_acts::station_fee_rule(&mut e, &a);
            json!([why, answer(r), e])
        }
        "stationRefund" => answer(station_fee_acts::station_refund_rule()),
        "portalBuy" => {
            let a = if args[0].is_null() { json!({ "n": args[2] }) } else { json!({ "n": args[2], "at": args[0] }) };
            let mut items = items_of(&args[3]);
            let stone = |n: f64| {
                let mut it = Item(args[4].as_object().cloned().unwrap());
                it.set_num("stackCount", n);
                it
            };
            let r = portal_acts::portal_buy_rule(&rules, &seat(&a, &args[1]), &mut items, &a, &stone);
            json!([answer(r), items.into_iter().map(|i| Value::Object(i.0)).collect::<Vec<_>>()])
        }
        "court_arrest" | "court_plea" => {
            let mut e = args[0].clone();
            let r = if name == "court_arrest" {
                court_acts::court_arrest(&mut e, &args[1])
            } else {
                court_acts::court_plea(&mut e, &args[1])
            };
            json!([answer(r), e])
        }
        "summon" | "donate" | "rentRoom" => {
            let mut e = args[0].clone();
            let a = &args[1];
            let s = seat(a, &args[2]);
            let r = match name {
                "summon" => {
                    let weather = args[4].as_str();
                    let w = ServiceWorld {
                        minute: common::f(&args[3]),
                        weather,
                        skills: Skills::default(),
                        knight: None,
                        online: false,
                        stands: &stands,
                    };
                    summon_rule(&mut e, a, &s, &w)
                }
                "donate" => donate_rule(&mut e, a, &s),
                _ => {
                    let w = ServiceWorld {
                        minute: 600000.0,
                        weather: None,
                        skills: Skills { mercantile: common::f(&args[4]), personality: common::f(&args[5]) },
                        knight: args[3].get("rank").map(|r| Knight { rank: common::f(r), home: None }),
                        online: false,
                        stands: &stands,
                    };
                    rent_room_rule(&mut e, a, &s, &w)
                }
            };
            json!([answer(r), e])
        }
        "mendSeaLegs" => {
            let k = kernel(args[0].as_str().unwrap());
            let half = args[1] == "half";
            let water = move |_px: f64, py: f64| !half || py != 478.0;
            let start = args[3].as_object().map(|s| (s["x"].as_f64().unwrap(), s["z"].as_f64().unwrap()));
            let legs = args[2].as_array().unwrap();
            Value::Array(sea_legs_mend::mend_sea_legs(legs, start, k.as_deref(), &water))
        }
        _ => Value::String(format!("unported {name}")),
    });
}

#[test]
fn act_place_of() {
    use dfo_rulesd::systems::act_place::act_place_of;
    let read = |room: &str| (room == "inn").then(|| json!({ "kind": "interior" }));
    assert_eq!(act_place_of(&json!({}), Some(&read)), Seat::Unseated);
    assert_eq!(act_place_of(&json!({ "at": "" }), Some(&read)), Seat::Unseated);
    assert_eq!(act_place_of(&json!({ "at": 5 }), Some(&read)), Seat::Unseated);
    assert_eq!(act_place_of(&json!({ "at": "inn" }), None), Seat::Unknown);
    assert_eq!(act_place_of(&json!({ "at": "barn" }), Some(&read)), Seat::Unknown);
    assert_eq!(act_place_of(&json!({ "at": "inn" }), Some(&read)), Seat::At(json!({ "kind": "interior" })));
}
