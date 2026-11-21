//! What every dfo-rulesac conformance test shares: the fixture reader and the check.
#![allow(dead_code)]

use std::path::PathBuf;

use serde_json::Value;

/// A fixture number, tagged ("#num:NaN") where JSON cannot carry it.
pub fn untag(v: &Value) -> Value {
    match v {
        Value::String(s) if s.starts_with("#num:") => {
            let n = match &s[5..] {
                "NaN" => f64::NAN,
                "Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                _ => -0.0,
            };
            serde_json::Number::from_f64(n).map_or(Value::Null, Value::Number)
        }
        Value::Array(a) => Value::Array(a.iter().map(untag).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), untag(v))).collect()),
        _ => v.clone(),
    }
}

/// The cases a fixture file holds: `[name, args, answer]`.
pub fn cases(file: &str) -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/dfo-rulesac").join(file);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs dfo-rulesac)", p.display()));
    serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap().clone()
}

pub fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

pub fn s(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

/// JSON equality with numbers compared as numbers (the JS writes 40, the Rust 40.0).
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
            if failed.len() < 12 {
                failed.push(format!("{name}({})\n  js:   {want}\n  rust: {got}", Value::Array(args.to_vec())));
            }
        }
    }
    assert!(failed.is_empty(), "{file}: {count} of {} cases differ:\n{}", all.len(), failed.join("\n"));
    assert!(all.len() >= min_cases, "{file} shrank: {} cases", all.len());
}
