//! A kill effect's ghost (`src/systems/killEffects.js` ghostOf): what the burst copies of the body it burns away. The
//! rest of the file plays the effect through the host's magic engine and tells the others (drawing and the wire's
//! own reach), so it is not here. The effect is the account's worn look: no reward rides on it.

use serde_json::{json, Map, Value};

use dfo_items::js::truthy;

/// `obj[k]` as JS reads it off any value: an array's index, an object's key, a string's UTF-16 unit.
fn at(v: &Value, i: usize) -> Value {
    match v {
        Value::Array(a) => a.get(i).cloned().unwrap_or(Value::Null),
        Value::Object(o) => o.get(&i.to_string()).cloned().unwrap_or(Value::Null),
        Value::String(s) => {
            let u: Vec<u16> = s.encode_utf16().collect();
            u.get(i).map_or(Value::Null, |c| Value::String(String::from_utf16_lossy(&[*c])))
        }
        _ => Value::Null,
    }
}

/// `ghostOf(b)`: a flat as the effect's ghost copies it (what it showed this frame, where), or None. A field JS
/// reads as `undefined` is left out, as JSON writes it.
pub fn ghost_of(b: &Value) -> Option<Value> {
    let o = b.as_object()?;
    if !truthy(o.get("origin")) || !truthy(o.get("size")) || !o.contains_key("archive") {
        return None;
    }
    let mut out = Map::new();
    out.insert("archive".into(), o["archive"].clone());
    if let Some(r) = o.get("record") {
        out.insert("record".into(), r.clone());
    }
    out.insert("frame".into(), o.get("frame").cloned().unwrap_or(Value::Null));
    let mut size = Map::new();
    for k in ["w", "h"] {
        if let Some(v) = o["size"].as_object().and_then(|s| s.get(k)) {
            size.insert(k.into(), v.clone());
        }
    }
    out.insert("size".into(), Value::Object(size));
    out.insert("origin".into(), json!([at(&o["origin"], 0), at(&o["origin"], 1), at(&o["origin"], 2)]));
    for k in ["dye", "tint"] {
        if let Some(v) = o.get(k) {
            out.insert(k.into(), v.clone());
        }
    }
    Some(Value::Object(out))
}
