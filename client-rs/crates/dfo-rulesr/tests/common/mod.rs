//! What every rulesr conformance test shares: the fixture reader, numbers as the fixture tags them, and JSON equality
//! with numbers compared as numbers.
#![allow(dead_code)]

use std::path::PathBuf;

use serde_json::Value;

/// The cases a fixture file holds: `[name, args, answer]`.
pub fn cases(file: &str) -> Vec<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/dfo-rulesr").join(file);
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

/// cases.mjs mulberry32.
pub fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4294967296.0
    }
}

/// cases.mjs fnvInts.
pub fn fnv(list: impl IntoIterator<Item = i64>) -> u32 {
    list.into_iter().fold(2166136261u32, |h, v| (h ^ (v as u32)).wrapping_mul(16777619))
}
/// cases.mjs fnvF32.
pub fn fnv_f32(a: &[f32]) -> u32 {
    fnv(a.iter().map(|v| i64::from(v.to_bits())))
}

/// cases.mjs fieldOf.
pub fn field_of(seed: u32) -> impl Fn(f64, f64, f64) -> f64 + Copy {
    let hash = move |ix: i64, iy: i64| {
        let mut h = (ix as i32 as u32).wrapping_mul(0x27d4eb2d) ^ (iy as i32 as u32).wrapping_mul(0x165667b1) ^ seed;
        h = (h ^ (h >> 15)).wrapping_mul(0x2c1b3c6d);
        h = (h ^ (h >> 12)).wrapping_mul(0x297a2d39);
        f64::from(h ^ (h >> 15)) / 4294967296.0
    };
    move |x: f64, y: f64, cell: f64| {
        let (fx, fy) = (x / cell, y / cell);
        let (ix, iy) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - ix, fy - iy);
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let (ix, iy) = (ix as i64, iy as i64);
        let (a, b, c, d) = (hash(ix, iy), hash(ix + 1, iy), hash(ix, iy + 1), hash(ix + 1, iy + 1));
        a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
    }
}

/// cases.mjs groundOf.
pub fn ground_of(seed: u32) -> impl Fn(i32, i32) -> f64 {
    let field = field_of(seed);
    move |x, y| {
        let (x, y) = (f64::from(x), f64::from(y));
        (-40.0 + 160.0 * field(x, y, 40.0) + 50.0 * field(x, y, 9.0)).floor().clamp(0.0, 255.0)
    }
}

/// cases.mjs samplesOf.
pub fn samples_of(seed: u32, px: i32, py: i32, lo: f64, amp: f64) -> Vec<f32> {
    let field = field_of(seed);
    let mut s = vec![0f32; 129 * 129];
    for x in 0..129 {
        for y in 0..129 {
            s[x * 129 + y] =
                (lo + amp * field(f64::from(px * 128 + x as i32), f64::from(py * 128 + 128 - y as i32), 37.0)) as f32;
        }
    }
    s
}

/// cases.mjs shapeOf.
pub fn shape_of(cx: f64, cy: f64, rb: f64, rm: f64) -> Vec<u8> {
    let mut out = vec![0u8; 128 * 128];
    for y in 0..128 {
        for x in 0..128 {
            let d = dfo_motor::jsmath::hypot2(f64::from(x) + 0.5 - cx, f64::from(y) + 0.5 - cy);
            if d <= rm {
                out[x as usize + y as usize * 128] = (1.0 + (4.0 * (d - rb).max(0.0) + 0.5).floor()) as u8;
            }
        }
    }
    out
}
