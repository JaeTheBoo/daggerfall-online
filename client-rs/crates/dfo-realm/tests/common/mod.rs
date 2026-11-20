//! Shared by the realm tests: reads a part's fixture (`conformance/realm/common.mjs` writes it) and replays it.
#![allow(dead_code)]

use serde_json::{json, Value};

/// One recorded call: its name, its arguments (encoded), and the JS's answer or the message it threw.
pub struct Case {
    pub func: String,
    pub args: Vec<Value>,
    pub out: Result<Value, String>,
}

/// Reads `conformance/fixtures/realm/<part>.json`.
pub fn load(part: &str) -> Vec<Case> {
    let path = format!("{}/../../conformance/fixtures/realm/{part}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("run `node conformance/realm.fixture.mjs {part}` first ({path})"));
    let raw: Vec<Value> = serde_json::from_str(&text).expect("fixture JSON");
    raw.into_iter()
        .map(|c| Case {
            func: c["fn"].as_str().unwrap_or_default().to_string(),
            args: c["args"].as_array().cloned().unwrap_or_default(),
            out: match c.get("throws") {
                Some(t) => Err(t.as_str().unwrap_or_default().to_string()),
                None => Ok(c.get("out").cloned().unwrap_or(Value::Null)),
            },
        })
        .collect()
}

/// A fixture number: JSON's, or the strings `enc` writes for the ones JSON cannot hold.
pub fn f(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Inf" => f64::INFINITY,
            "-Inf" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => f64::NAN,
        },
        _ => f64::NAN,
    }
}

/// `undefined` as the fixtures write it.
pub fn undef() -> Value {
    json!({ "$u": 1 })
}

/// Whether a fixture value is `undefined`.
pub fn is_undef(v: &Value) -> bool {
    v.get("$u").is_some()
}

/// A number as `enc` writes it.
pub fn n(x: f64) -> Value {
    if x.is_nan() {
        json!("NaN")
    } else if x == f64::INFINITY {
        json!("Inf")
    } else if x == f64::NEG_INFINITY {
        json!("-Inf")
    } else if x == 0.0 && x.is_sign_negative() {
        json!("-0")
    } else if dfo_realm::js::is_safe_integer(x) {
        json!(x as i64)
    } else {
        json!(x)
    }
}

/// An optional number: `None` is `undefined`.
pub fn on(x: Option<f64>) -> Value {
    x.map_or_else(undef, n)
}

/// Deep equality where numbers compare by their bits (1 and 1.0 are the same number).
pub fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64().map(f64::to_bits) == y.as_f64().map(f64::to_bits),
        // a Rust -0 against the fixture's spelling of it
        (Value::Number(x), Value::String(s)) | (Value::String(s), Value::Number(x)) => {
            s == "-0" && x.as_f64().is_some_and(|v| v == 0.0 && v.is_sign_negative())
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

/// The path and both sides of the first place `a` and `b` differ, for a short failure message.
fn first_diff(a: &Value, b: &Value, at: String) -> String {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find(|(_, (p, q))| !same(p, q))
            .map_or(at.clone(), |(i, (p, q))| first_diff(p, q, format!("{at}[{i}]"))),
        (Value::Object(x), Value::Object(y)) => {
            let keys = |m: &serde_json::Map<String, Value>| m.keys().cloned().collect::<Vec<_>>();
            if let Some(k) = x.keys().find(|k| y.get(*k).is_none_or(|w| !same(&x[*k], w))) {
                match y.get(k) {
                    Some(w) => first_diff(&x[k], w, format!("{at}.{k}")),
                    None => format!("{at}.{k} only in got; got keys {:?} want keys {:?}", keys(x), keys(y)),
                }
            } else {
                format!("{at}: want keys {:?} got keys {:?}", keys(y), keys(x))
            }
        }
        _ => format!("{at}: got {a} want {b}"),
    }
}

/// Replays every case of `part` through `port`; `port` answers `None` for a function it does not know, which fails
/// the test too (every recorded function must be ported). Panics with the first mismatches.
pub fn run(part: &str, mut port: impl FnMut(&str, &[Value]) -> Option<Result<Value, String>>) {
    let cases = load(part);
    assert!(!cases.is_empty(), "{part}: no cases");
    let mut bad = Vec::new();
    let mut unknown = std::collections::BTreeSet::new();
    for (i, c) in cases.iter().enumerate() {
        match port(&c.func, &c.args) {
            None => {
                unknown.insert(c.func.clone());
            }
            Some(got) => {
                let ok = match (&got, &c.out) {
                    (Ok(g), Ok(w)) => same(g, w),
                    (Err(_), Err(_)) => true,
                    _ => false,
                };
                if !ok && bad.len() < 12 {
                    let at = match (&got, &c.out) {
                        (Ok(g), Ok(w)) => first_diff(g, w, String::new()),
                        _ => String::new(),
                    };
                    bad.push(format!(
                        "#{i} {}({:?})\n  first diff {at}\n  got  {:?}\n  want {:?}",
                        c.func, c.args, got, c.out
                    ));
                }
            }
        }
    }
    assert!(unknown.is_empty(), "{part}: functions not ported: {unknown:?}");
    assert!(bad.is_empty(), "{part}: {} mismatches:\n{}", bad.len(), bad.join("\n"));
}

/// The fixtures' xorshift128 (`common.mjs` `rng`).
pub struct Xs128 {
    s: [u32; 4],
}

impl Xs128 {
    pub fn new(seed: i32) -> Self {
        Xs128 { s: [123_456_789 ^ seed as u32, 362_436_069, 521_288_629, 88_675_123] }
    }

    pub fn next(&mut self) -> f64 {
        let [a, b, c, d] = self.s;
        let t = a ^ (a << 11);
        let d2 = (d ^ (d >> 19)) ^ (t ^ (t >> 8));
        self.s = [b, c, d, d2];
        f64::from(d2) / 4_294_967_296.0
    }
}
