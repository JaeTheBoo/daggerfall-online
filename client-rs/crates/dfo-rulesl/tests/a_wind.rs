//! src/systems/wind/wind.js createWindModel, frontFactor and gustEnvelope against the JS
//! (conformance/dfo-rulesl/a_wind.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesl::wind_model::{front_factor, gust_envelope, WindModel};

#[test]
fn a_wind() {
    check("a_wind.json", 500, |name, args| match name {
        "frontFactor" => num(front_factor(f(&args[0]), f(&args[1]))),
        "gustEnvelope" => num(gust_envelope(f(&args[0]), f(&args[1]))),
        "windRun" => {
            let mut m = WindModel::new(f(&args[0]));
            let mut out = Vec::new();
            for (k, s) in args[1].as_array().unwrap().iter().enumerate() {
                match s[0].as_str().unwrap() {
                    "arrive" => m.arrive(),
                    "jump" => m.jump(),
                    _ => m.tick(f(&s[1]), s[2].as_str().unwrap(), s[3].as_str(), f(&s[4])),
                }
                let v = m.vector();
                out.push(json!([
                    num(m.strength()),
                    num(m.front_progress()),
                    num(m.arrival()),
                    m.in_lead(),
                    num(m.heading_now()),
                    [num(v[0]), num(v[1])],
                    num(m.gust(k as f64 * 1.7)),
                    num(m.lead_minutes())
                ]));
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
