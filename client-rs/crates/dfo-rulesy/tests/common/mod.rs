//! The fixtures' reader: `[name, args, answer]` cases, numbers compared as f64.
#![allow(dead_code)]
use std::path::PathBuf;

use serde_json::Value;

pub fn cases(part: &str) -> Vec<Value> {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../conformance/fixtures/dfo-rulesy/{part}.json"));
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs dfo-rulesy)", p.display()));
    serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap().clone()
}

/// JSON equality with numbers compared as f64 (the JS writes 62 where the Rust holds 62.0).
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same(a, b)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

/// The first place two answers part, as a JSON path.
fn first_diff(a: &Value, b: &Value, at: String) -> String {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find(|(_, (p, q))| !same(p, q))
            .map_or(at.clone(), |(i, (p, q))| first_diff(p, q, format!("{at}[{i}]"))),
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() => {
            x.iter().find(|(k, v)| !y.get(*k).is_some_and(|w| same(v, w))).map_or(at.clone(), |(k, v)| {
                y.get(k).map_or(format!("{at}.{k} (missing)"), |w| first_diff(v, w, format!("{at}.{k}")))
            })
        }
        _ => format!("{at}: {a} vs {b}"),
    }
}

pub fn check(name: &str, args: &Value, got: &Value, want: &Value) {
    assert!(same(got, want), "{name} at {}\n{args}:\n got  {got}\n want {want}", first_diff(got, want, String::new()));
}

/// A JSON number as f64; null (the JS's NaN) as NaN.
pub fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
