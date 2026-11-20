//! Fixture helpers every `tests/*.rs` shares: load a part's JSON, read its numbers, compare bit for bit.
#![allow(dead_code)]

pub use serde_json::Value;

/// Loads `conformance/fixtures/actors/<part>.json`.
pub fn load(part: &str) -> Vec<Value> {
    let path = format!("{}/../../conformance/fixtures/actors/{part}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("run `node conformance/actors.fixture.mjs` first ({path})"));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the strings the fixture writes for the ones JSON cannot hold.
pub fn n(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap(),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Inf" => f64::INFINITY,
            "-Inf" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => panic!("not a number: {s}"),
        },
        Value::Null => f64::NAN,
        _ => panic!("not a number: {v}"),
    }
}

/// Bit-for-bit equal, any NaN equal to any NaN.
pub fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// Asserts `got` is the fixture's number bit for bit.
pub fn check(what: &str, got: f64, want: &Value) {
    assert!(same(got, n(want)), "{what}: got {got:?}, JS {want}");
}

/// Writes a number as the fixture does, so whole answers can be compared as JSON.
pub fn enc(v: f64) -> Value {
    if v.is_nan() {
        "NaN".into()
    } else if v == f64::INFINITY {
        "Inf".into()
    } else if v == f64::NEG_INFINITY {
        "-Inf".into()
    } else if v == 0.0 && v.is_sign_negative() {
        "-0".into()
    } else {
        serde_json::Number::from_f64(v).map(Value::Number).unwrap()
    }
}

/// The fixture's xorshift128 stream (conformance/actors/enc.mjs `rng`), as the JS writes it.
pub fn rng(seed: i32) -> impl FnMut() -> f64 {
    let (mut a, mut b, mut c, mut d) = (123456789i32 ^ seed, 362436069i32, 521288629i32, 88675123i32);
    move || {
        let t = a ^ a.wrapping_shl(11);
        a = b;
        b = c;
        c = d;
        d = (d ^ ((d as u32) >> 19) as i32) ^ (t ^ ((t as u32) >> 8) as i32);
        (d as u32) as f64 / 4294967296.0
    }
}
