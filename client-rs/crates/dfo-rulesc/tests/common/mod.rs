//! What every rulesc conformance test shares: the fixture reader, numbers as the fixture tags them, and JSON equality
//! with numbers compared as numbers.
#![allow(dead_code)]

use std::path::PathBuf;

use serde_json::Value;

/// The cases a fixture file holds: `[name, args, answer]`.
pub fn cases(file: &str) -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/rulesc").join(file);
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
        Value::String(s) => dfo_rulesc::js::string_to_number(s),
        _ => f64::NAN,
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

/// JSON equality with numbers compared as numbers, and tagged numbers by their value (NaN equals NaN). A Rust answer
/// tags its NaN, infinities and -0 with `num`: serde's null for them matches nothing but a null.
pub fn same(a: &Value, b: &Value) -> bool {
    let n = |v: &Value| v.as_f64().or_else(|| tagged(v));
    match (n(a), n(b)) {
        (Some(x), Some(y)) => {
            return x == y && x.is_sign_negative() == y.is_sign_negative() || (x.is_nan() && y.is_nan())
        }
        _ => {}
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

/// The JS's recorded rolls, drawn in order. The Rust drawing more panics at once; drawing fewer panics when the
/// roller is dropped (both mean the Rust rolled other dice than the JS).
pub fn roller(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().map_or(&[][..], Vec::as_slice).iter().map(f).collect();
    let mut drawn = AllDrawn { want: list.len(), got: 0 };
    move || {
        // the whole guard moves into the closure (a bare `drawn.got` would capture only the field)
        let d = &mut drawn;
        d.got += 1;
        *list.get(d.got - 1).expect("the Rust drew more rolls than the JS")
    }
}

struct AllDrawn {
    want: usize,
    got: usize,
}

impl Drop for AllDrawn {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert_eq!(self.got, self.want, "the Rust drew fewer rolls than the JS");
        }
    }
}
