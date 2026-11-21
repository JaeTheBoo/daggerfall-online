//! Shared by the duel conformance tests (`#[path]`-included): the fixtures' canonical numbers both ways.
#![allow(dead_code)]
use serde_json::Value;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/arena-duel/");

/// One fixture file.
pub fn load(name: &str) -> Value {
    let path = format!("{ROOT}{name}.json");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{path}: {e} - run conformance/arena-duel.fixture.mjs"));
    serde_json::from_str(&text).unwrap()
}

/// A number as the fixture writes it: a safe integer (not -0) plain, anything else `f:<hex>`.
pub fn fx(x: f64) -> Value {
    if x.is_finite() && x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0 && !(x == 0.0 && x.is_sign_negative()) {
        Value::from(x as i64)
    } else {
        Value::String(format!("f:{:016x}", x.to_bits()))
    }
}

/// A record canonical: every number by [`fx`].
pub fn norm(v: Value) -> Value {
    match v {
        Value::Number(n) => n.as_f64().map(fx).unwrap_or(Value::Null),
        Value::Array(a) => Value::Array(a.into_iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.into_iter().map(|(k, v)| (k, norm(v))).collect()),
        v => v,
    }
}

/// A fixture number back (`f:<hex>` or plain); NaN for null.
pub fn num(v: &Value) -> f64 {
    match v {
        Value::String(s) => f64::from_bits(u64::from_str_radix(s.strip_prefix("f:").unwrap(), 16).unwrap()),
        Value::Null => f64::NAN,
        v => v.as_f64().unwrap(),
    }
}

/// A canonical record back to plain JSON (an `f:` number that is not finite becomes null).
pub fn denorm(v: &Value) -> Value {
    match v {
        Value::String(s) if s.starts_with("f:") && s.len() == 18 => {
            serde_json::Number::from_f64(num(v)).map(Value::Number).unwrap_or(Value::Null)
        }
        Value::Array(a) => Value::Array(a.iter().map(denorm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), denorm(v))).collect()),
        v => v.clone(),
    }
}

/// A Rust value serialised canonical.
pub fn ser<T: serde::Serialize>(t: &T) -> Value {
    norm(serde_json::to_value(t).unwrap())
}

/// The fixture's view of an optional value: Rust's or null.
pub fn opt<T: serde::Serialize>(t: Option<T>) -> Value {
    t.map(|t| ser(&t)).unwrap_or(Value::Null)
}
