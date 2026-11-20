//! src/systems/revenant/errandServed.js's booking against the JS: conformance/fixtures/rulesf/b_errand_served.json. The JS ran 4.5 s of
//! real time; the loop here stops at the same mark.

mod common;

use dfo_rulesf::systems::revenant::errand_served::{self as es, ErrandBook, Heard};
use serde_json::{json, Value};

fn opt(v: &Value) -> Option<&Value> {
    Some(v).filter(|v| !v.is_null())
}

fn book(a: &[Value]) -> Value {
    let rid = a[0].as_str().unwrap();
    let mut answers = a[3].as_array().unwrap().clone().into_iter();
    let mut b = ErrandBook::default();
    let (mut log, mut elapsed) = (Vec::new(), 0.0);
    loop {
        log.push(json!(["ask", es::go_ask(&a[0], opt(&a[1]), opt(&a[2]))]));
        let r = answers.next().unwrap_or(json!({"why": "hello"}));
        match b.heard(rid, opt(&r)) {
            Heard::Adopt { s, due, pl, v } => {
                log.push(json!(["adopt", s, due, pl.unwrap_or(Value::Null), v.unwrap_or(Value::Null)]));
                break;
            }
            Heard::Done => break,
            Heard::Again(ms) => {
                elapsed += ms;
                if elapsed >= 4500.0 {
                    break;
                }
            }
        }
    }
    json!(log)
}

#[test]
fn errand_served_matches_js() {
    common::check("b_errand_served.json", 9, |name, a| match name {
        "book" => book(a),
        "call" => json!([es::call_ask(&a[0])]),
        _ => panic!("{name}"),
    });
}
