//! What every dfo-rulesab conformance test shares: the fixture reader, the replayed height windows and the check.
#![allow(dead_code)]

use std::collections::HashMap;
use std::path::PathBuf;

use dfo_terrain::HeightSource;
use serde_json::Value;

/// The cases a fixture file holds: `[name, args, answer]`.
pub fn cases(file: &str) -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/dfo-rulesab").join(file);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run node conformance/run-all.mjs dfo-rulesab)", p.display()));
    serde_json::from_str::<Value>(&text).unwrap().as_array().unwrap().clone()
}

pub fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

pub fn i(v: &Value) -> i64 {
    v.as_i64().unwrap()
}

/// The windows the JS's woods handed out (`[kind, x0, y0, dim, bytes]`), handed out again; any other read panics.
pub struct Windows(HashMap<(String, i32, i32, usize), Vec<u8>>);

impl Windows {
    pub fn new(seen: &Value) -> Self {
        let mut m = HashMap::new();
        for w in seen.as_array().unwrap() {
            let bytes = w[4].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect();
            let key = (w[0].as_str().unwrap().to_string(), i(&w[1]) as i32, i(&w[2]) as i32, i(&w[3]) as usize);
            m.insert(key, bytes);
        }
        Windows(m)
    }
    fn get(&self, kind: &str, x: i32, y: i32, d: usize) -> Vec<u8> {
        self.0.get(&(kind.to_string(), x, y, d)).unwrap_or_else(|| panic!("unrecorded read {kind} {x},{y} {d}")).clone()
    }
}

impl HeightSource for Windows {
    fn small_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        self.get("s", x, y, dim)
    }
    fn large_window(&self, x: i32, y: i32, dim: usize) -> Vec<u8> {
        self.get("l", x * 3, y * 3, dim * 3)
    }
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
            if failed.len() < 25 {
                failed.push(format!("{name}({:?})\n  js:   {want}\n  rust: {got}", &args[..2.min(args.len())]));
            }
        }
    }
    assert!(failed.is_empty(), "{file}: {count} cases differ:\n{}", failed.join("\n"));
    assert!(all.len() >= min_cases, "{file} shrank: {} cases", all.len());
}
