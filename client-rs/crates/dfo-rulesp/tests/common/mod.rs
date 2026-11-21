//! What every dfo-rulesp conformance test shares: the fixture reader, numbers as the fixture tags them, and JSON equality
//! with numbers compared as numbers.
#![allow(dead_code)]

use std::path::PathBuf;

use serde_json::Value;

/// The cases a fixture file holds: `[name, args, answer]`.
pub fn cases(file: &str) -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/dfo-rulesp").join(file);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs)", p.display()));
    serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap().clone()
}

/// A tagged number ("#num:NaN", "#num:Infinity", "#num:-Infinity", "#num:-0").
pub fn tagged(v: &Value) -> Option<f64> {
    match v.as_str()?.strip_prefix("#num:")? {
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        "-0" => Some(-0.0),
        _ => None,
    }
}

/// A number as JS `Number()` reads the fixture's value (tagged numbers included).
pub fn f(v: &Value) -> f64 {
    if let Some(x) = tagged(v) {
        return x;
    }
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::String(s) => dfo_items::js::string_to_number(s),
        // an array reads as its one element's string: [] and [null] are "" (0), [x] is x
        Value::Array(a) => match a.as_slice() {
            [] | [Value::Null] => 0.0,
            [x @ (Value::Number(_) | Value::String(_) | Value::Array(_))] => f(x),
            _ => f64::NAN,
        },
        Value::Object(_) => f64::NAN,
    }
}

/// A Rust answer as the fixture writes it: NaN, the infinities and -0 tagged.
pub fn num(x: f64) -> Value {
    if x.is_nan() {
        "#num:NaN".into()
    } else if x.is_infinite() {
        (if x > 0.0 { "#num:Infinity" } else { "#num:-Infinity" }).into()
    } else if x == 0.0 && x.is_sign_negative() {
        "#num:-0".into()
    } else {
        Value::from(x)
    }
}

/// JSON equality with numbers compared as numbers, and tagged numbers by their value (NaN equals NaN). A null never
/// matches a tagged NaN or infinity: a Rust answer writes those through `num`.
pub fn same(a: &Value, b: &Value) -> bool {
    let n = |v: &Value| v.as_f64().or_else(|| tagged(v));
    if let (Some(x), Some(y)) = (n(a), n(b)) {
        return x == y && x.is_sign_negative() == y.is_sign_negative() || (x.is_nan() && y.is_nan());
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

/// Runs every case through `run`; fails listing the first differences.
pub fn check(file: &str, min_cases: usize, mut run: impl FnMut(&str, &[Value]) -> Value) {
    let all = cases(file);
    let mut failed = Vec::new();
    let mut count = 0;
    for c in &all {
        let (name, args, want) = (c[0].as_str().unwrap(), c[1].as_array().unwrap(), &c[2]);
        let got = run(name, args);
        if !same(&got, want) {
            count += 1;
            if failed.len() < 25 {
                failed.push(format!("{name}({args:?})\n  js:   {want}\n  rust: {got}"));
            }
        }
    }
    assert!(failed.is_empty(), "{file}: {count} cases differ:\n{}", failed.join("\n"));
    assert!(all.len() >= min_cases, "{file} shrank: {} cases", all.len());
}

/// A record's canonical text (conformance/dfo-rulesp/cases.mjs `canon`): object keys sorted, numbers as JS writes them.
pub fn canon(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Number(n) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(_) | Value::Bool(_) => serde_json::to_string(v).unwrap(),
        Value::Array(a) => format!("[{}]", a.iter().map(canon).collect::<Vec<_>>().join(",")),
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            let parts: Vec<String> =
                keys.iter().map(|k| format!("{}:{}", serde_json::to_string(k).unwrap(), canon(&m[*k]))).collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// FNV-1a 32 of a string's UTF-8 bytes, as 8 hex digits (cases.mjs `fnvText`).
pub fn fnv_text(s: &str) -> String {
    let mut h: u32 = 0x811c9dc5;
    for b in s.bytes() {
        h = (h ^ u32::from(b)).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
