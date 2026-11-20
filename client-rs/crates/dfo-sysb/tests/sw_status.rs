//! The live status readout against the JS: conformance/fixtures/sysb/sw_status.json.

mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_sysb::sw::status_readout::{status_readout_hint, Closed, StatusReadout};

fn log(c: Option<Closed>) -> Value {
    let mut l = Vec::new();
    if let Some(c) = c {
        l.push(json!(["input", c.box_id]));
        if c.drop {
            l.push(json!(["drop", c.box_id]));
        }
    }
    Value::Array(l)
}

#[test]
fn sw_status_matches_js() {
    check("sw_status.json", 2, |name, a| match name {
        "script" => {
            let mut s = StatusReadout::default();
            let mut out = Vec::new();
            for st in a[0].as_array().unwrap() {
                let id = |v: &Value| f(v) as u64 + 1;
                out.push(match st[0].as_str().unwrap() {
                    "up" => json!([s.up(), []]),
                    "act" => {
                        let (spent, closed) = s.takes_action(st[1].as_str().unwrap());
                        json!([spent, log(closed)])
                    }
                    "hold" => {
                        s.hold(id(&st[1]), st[2] == json!(true));
                        json!([null, []])
                    }
                    "forget" => {
                        s.forget(id(&st[1]));
                        json!([null, []])
                    }
                    _ => {
                        let c = s.close();
                        json!([c.is_some(), log(c)])
                    }
                });
            }
            Value::Array(out)
        }
        "hint" => json!(status_readout_hint(None)),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn hint_names_the_key() {
    assert_eq!(status_readout_hint(Some("I")), "press I or ESC to close");
}
