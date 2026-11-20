//! Reading `conformance/fixtures/tail/` and holding Rust's answers to the JS's.
#![allow(dead_code)]

use serde_json::Value;

/// A fixture file of `conformance/tail.fixture.mjs` (one per part: `revenant.json`, `legacy.json` ...).
pub fn load(file: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/tail/").to_string() + file;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/run-all.mjs tail` in client-rs first)"));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A number as `enc` wrote it: -0, NaN and the infinities as strings.
pub fn dec(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().expect("number"),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Inf" => f64::INFINITY,
            "-Inf" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => panic!("not a number: {s}"),
        },
        _ => panic!("not a number: {v}"),
    }
}

/// Bit for bit: the same double, or both NaN.
pub fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}
