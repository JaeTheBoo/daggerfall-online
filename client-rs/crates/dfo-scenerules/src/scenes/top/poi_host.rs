//! src/scenes/poiHost.js's rules: whether a POI's new word changes what is built or only where it stands.

use serde_json::Value;

/// A field as `JSON.stringify` writes it inside an array: absent reads null.
fn field(p: &Value, k: &str) -> Value {
    match p.get(k) {
        None => Value::Null,
        Some(Value::Number(n)) if n.as_f64().is_some_and(|x| x == 0.0) => Value::from(0),
        Some(v) => v.clone(),
    }
}

fn parts(d: &Value) -> &[Value] {
    d.get("parts").and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// `sameBuild`: two POI words build the same (each part's key, mesh, materials, collision and shadow).
pub fn same_build(a: &Value, b: &Value) -> bool {
    let build = |d: &Value| -> Vec<Vec<Value>> {
        parts(d)
            .iter()
            .map(|p| ["key", "mesh", "materials", "collide", "shadow"].map(|k| field(p, k)).to_vec())
            .collect()
    };
    parts(a).len() == parts(b).len() && build(a) == build(b)
}

/// `sameStand`: two POI words stand alike (the place, each part's move, turn and size, and the lights).
pub fn same_stand(a: &Value, b: &Value) -> bool {
    let at = |d: &Value| -> (Value, Vec<Vec<Value>>, Value) {
        let lights = match d.get("lights") {
            None | Some(Value::Null) => Value::Array(vec![]),
            Some(v) => v.clone(),
        };
        (field(d, "place"), parts(d).iter().map(|p| ["t", "r", "s"].map(|k| field(p, k)).to_vec()).collect(), lights)
    };
    at(a) == at(b)
}
