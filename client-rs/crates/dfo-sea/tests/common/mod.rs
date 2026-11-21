//! Reading `conformance/fixtures/sea/` and holding Rust's answers to the JS's.
#![allow(dead_code)]

use serde_json::Value;

/// A fixture file of `conformance/sea.fixture.mjs`.
pub fn load(file: &str) -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/sea/").to_string() + file;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} (run `node conformance/run-all.mjs` in client-rs first)"));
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

/// A field read the way the JS reads it: absent is `undefined`, a NaN in arithmetic.
pub fn f(v: &Value, key: &str) -> f64 {
    v.get(key).map_or(f64::NAN, dec)
}

/// An optional field.
pub fn of(v: &Value, key: &str) -> Option<f64> {
    v.get(key).filter(|x| !x.is_null()).map(dec)
}

pub fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

pub fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).map(str::to_string)
}

pub fn nums(v: &Value) -> Vec<f64> {
    v.as_array().expect("array").iter().map(dec).collect()
}

pub fn v3(v: &Value) -> [f64; 3] {
    let n = nums(v);
    [n[0], n[1], n[2]]
}

/// Bit for bit: the same double, or both NaN.
pub fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// Assert a Rust number is the fixture's to the bit.
#[track_caller]
pub fn bits(rust: f64, js: &Value, what: &str) {
    let j = dec(js);
    assert!(same_bits(rust, j), "{what}: rust {rust:e} ({:016x}), js {j:e} ({:016x})", rust.to_bits(), j.to_bits());
}

#[track_caller]
pub fn bits3(rust: [f64; 3], js: &Value, what: &str) {
    let a = js.as_array().expect("array");
    assert_eq!(a.len(), 3, "{what}");
    for i in 0..3 {
        bits(rust[i], &a[i], &format!("{what}[{i}]"));
    }
}

/// Two JSON values the same: numbers by value (an integer and a float of one value are one number), objects by key.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[track_caller]
pub fn assert_same(rust: &Value, js: &Value, what: &str) {
    assert!(same(rust, js), "{what}\n rust: {rust}\n   js: {js}");
}
