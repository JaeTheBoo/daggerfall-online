//! Canonical JSON, the same text as conformance/assets/_canon.mjs writes: keys sorted at every level, no whitespace.
//! A decoded record serializes to it and is compared with the JS by one FNV-1a hash.
#![allow(dead_code)]
use serde_json::Value;

pub fn canon(v: &Value) -> String {
    let mut out = String::new();
    write(v, &mut out);
    out
}

fn write(v: &Value, out: &mut String) {
    match v {
        Value::Array(a) => {
            out.push('[');
            for (i, x) in a.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(x, out);
            }
            out.push(']');
        }
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(k).unwrap());
                out.push(':');
                write(&o[k], out);
            }
            out.push('}');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// FNV-1a of a value's canonical text.
pub fn canon_hash<T: serde::Serialize>(value: &T) -> String {
    crate::common::fnv(canon(&serde_json::to_value(value).unwrap()).as_bytes())
}
