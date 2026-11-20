//! A wind-up on the wire, the owner's half, against the JS: conformance/fixtures/rulesc/ai_puppet_blows.json.

mod common;
mod netkit;

use dfo_rulesc::ai::puppet_blows as pb;
use serde_json::{json, Value};

fn project(mode: &str, p: &Value) -> Option<Value> {
    match mode {
        "same" => Some(p.clone()),
        "moved" => {
            let a = p.as_array()?;
            let v: Option<Vec<Value>> = a
                .iter()
                .enumerate()
                .map(|(i, x)| x.as_f64().map(|x| json!(x + [1.0, 0.0, -2.0].get(i).copied().unwrap_or(f64::NAN))))
                .collect();
            v.map(Value::Array)
        }
        _ => None,
    }
}

#[test]
fn puppet_blows() {
    common::check("ai_puppet_blows.json", 5000, |name, args| {
        let args = &netkit::untag(args);
        match name {
            "consts" => json!([
                pb::WIRE_KINDS,
                pb::WIRE_IRON,
                pb::WIRE_FEINT,
                pb::WIRE_LANDED,
                pb::WIRE_SIG,
                pb::WIRE_LANDED_S,
                pb::WIRE_LAND_MS
            ]),
            "blowWire" => {
                let mode = args[2].as_str().unwrap_or("");
                let tac = Some(&args[0]).filter(|v| !v.is_null());
                Value::Object(pb::blow_wire(tac, common::f(&args[1]), &|p| project(mode, p)))
            }
            // a JSON value holds no NaN: the tag's text stands for its template string
            "blowWireKey" => {
                let mut r = args[0].clone();
                if let Some(m) = r.as_object_mut() {
                    for v in m.values_mut() {
                        if let Some(t) = v.as_str().and_then(|t| t.strip_prefix("#num:")) {
                            *v = json!(t);
                        }
                    }
                }
                json!(pb::blow_wire_key(&r))
            }
            _ => Value::String(format!("unported {name}")),
        }
    });
}
