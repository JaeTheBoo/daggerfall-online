//! Shared by the src/world drawing tests: the JS parts' FNV hashes of a packed model, a picture and a list of numbers,
//! and the fixture reader (a missing fixture skips the match).
#![allow(dead_code)]

use std::path::PathBuf;

use dfo_scene::mesh::ModelMesh;
use serde_json::{json, Value};

pub fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

pub fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

pub fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

pub fn u32s(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

/// _mesh.mjs model.
pub fn model(m: &ModelMesh) -> Value {
    let sub_meshes: Vec<Value> =
        m.draws.iter().map(|d| json!([d.archive, d.record, d.start_index, d.index_count / 3])).collect();
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": u32s(&m.indices),
        "vertices": m.positions.len() / 3,
        "subMeshes": sub_meshes,
    })
}

/// _mesh.mjs picture.
pub fn picture(width: usize, height: usize, colors: &[u8]) -> Value {
    json!({ "width": width, "height": height, "colors": fnv(colors) })
}

/// The part's fixture (conformance/fixtures/assets/<name>.json), or None to skip.
pub fn fixture(name: &str) -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../conformance/fixtures/assets/{name}.json"));
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).expect("fixture is JSON")),
        Err(_) => {
            eprintln!("no fixture {name}.json: run `node conformance/run-all.mjs`; skipped");
            None
        }
    }
}

/// JSON equality with numbers compared as f64 (the JS writes 3 where Rust writes 3.0) to within serde_json's
/// parse (without its float_roundtrip feature a decimal can land an ulp off); exact values travel as hashes.
pub fn eq(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => {
            let (x, y) = (x.as_f64().unwrap(), y.as_f64().unwrap());
            x == y || (x - y).abs() <= 4.0 * f64::EPSILON * x.abs().max(y.abs())
        }
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| eq(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| eq(v, w)))
        }
        _ => a == b,
    }
}

/// The first path where `a` and `b` differ, with both values there.
pub fn first_diff(path: String, a: &Value, b: &Value) -> Option<String> {
    match (a, b) {
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(i, (p, q))| first_diff(format!("{path}[{i}]"), p, q))
        }
        (Value::Object(x), Value::Object(y)) if x.len() == y.len() && x.keys().all(|k| y.contains_key(k)) => {
            x.iter().find_map(|(k, v)| first_diff(format!("{path}.{k}"), v, &y[k]))
        }
        _ if eq(a, b) => None,
        _ => Some(format!("{path}: got {a} want {b}")),
    }
}

/// Asserts `got` matches `want` (numbers as f64), naming the first place they differ.
pub fn same(label: &str, got: &Value, want: &Value) {
    if let Some(d) = first_diff(label.to_string(), got, want) {
        panic!("{d}");
    }
    if !eq(got, want) {
        panic!("{label}: got {got}\nwant {want}");
    }
}
