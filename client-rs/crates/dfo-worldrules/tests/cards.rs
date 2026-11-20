//! The tables' small rules and the Witches' Festival kit against the JS: conformance/fixtures/wrules/cards.json.

mod common;

use common::{check, f, num};
use dfo_worldrules::cards::{self as c, Legal, RaiseRange, SeatMove, TableEvent};
use dfo_worldrules::js::num_text;
use dfo_worldrules::witches;
use serde_json::{json, Value};

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty() && s != "#num:NaN",
        _ => true,
    }
}

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| f(v))
}

#[test]
fn cards_match_js() {
    check("cards.json", 380, |name, a| match name {
        "dragBet" => {
            let l = (!a[0].is_null()).then(|| Legal {
                raise: a[0].get("raise").map(|r| RaiseRange { min: f(&r["min"]), max: f(&r["max"]) }),
                call: a[0].get("call").map_or(f64::NAN, f),
            });
            c::drag_bet(l.as_ref(), opt(&a[1]), f(&a[2]))
                .map_or(Value::Null, |b| json!({ "id": b.id, "value": num(b.value), "amount": num(b.amount) }))
        }
        "leavesSeat" => {
            let m = (!a[0].is_null()).then(|| SeatMove {
                forwards: a[0].get("forwards").is_some_and(truthy),
                backwards: a[0].get("backwards").is_some_and(truthy),
                left: a[0].get("left").is_some_and(truthy),
                right: a[0].get("right").is_some_and(truthy),
                analog: a[0].get("analog").map(|g| (f(&g["x"]), f(&g["y"]))),
            });
            json!(c::leaves_seat(m.as_ref(), truthy(&a[1])))
        }
        "regularBark" => {
            let e = &a[0];
            let ev = match e["t"].as_str().unwrap() {
                "act" => TableEvent::Act {
                    kind: e.get("type").and_then(Value::as_str).unwrap_or("").into(),
                    all_in: e.get("allIn").is_some_and(truthy),
                    bet: e.get("bet").is_some_and(truthy),
                    to: e.get("to").map_or("undefined".into(), |v| num_text(f(v))),
                },
                "won" => TableEvent::Won,
                "leave" => TableEvent::Leave,
                _ => TableEvent::Other,
            };
            json!(c::regular_bark(&ev, f(&a[1])))
        }
        "gambitPile" => {
            let (end, side) = (a[0].as_bool().unwrap(), f(&a[1]) as u32);
            json!([c::gambit_pile(end, side), c::gambit_pile_step(end, side)])
        }
        "witchCulture" => json!(witches::witch_culture(opt(&a[0]), opt(&a[1]))),
        "witchStepSide" => json!(witches::witch_step_side(f(&a[0]), f(&a[1]))),
        "wyrdSister" => json!([witches::WYRD_SISTER_FLAT.0, witches::WYRD_SISTER_FLAT.1]),
        _ => panic!("unknown case {name}"),
    });
}
