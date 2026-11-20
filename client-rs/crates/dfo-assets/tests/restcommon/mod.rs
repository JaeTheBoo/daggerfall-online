//! Shared by the text and record conformance tests (sky, vid, flc, book, text_rsc, bio, gfx, paint, class, faction,
//! spells): compare a decoded record with the JS's JSON, numbers by value (the JS writes 2 where serde writes 2.0).
#![allow(dead_code)]
use serde_json::Value;

/// Panics with the path of the first difference.
pub fn same(path: &str, got: &Value, want: &Value) {
    match (got, want) {
        (Value::Number(a), Value::Number(b)) => assert_eq!(a.as_f64(), b.as_f64(), "{path}"),
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}: length");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                same(&format!("{path}[{i}]"), x, y);
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            let mut ka: Vec<_> = a.keys().collect();
            let mut kb: Vec<_> = b.keys().collect();
            ka.sort();
            kb.sort();
            assert_eq!(ka, kb, "{path}: keys");
            for k in ka {
                same(&format!("{path}.{k}"), &a[k], &b[k]);
            }
        }
        _ => assert_eq!(got, want, "{path}"),
    }
}

/// [`same`] on anything that serializes.
pub fn same_as<T: serde::Serialize>(path: &str, got: &T, want: &Value) {
    same(path, &serde_json::to_value(got).unwrap(), want);
}
