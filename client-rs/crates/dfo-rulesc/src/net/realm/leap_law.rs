//! The leap law's page half (`src/net/realm/leapLaw.js`): a lawful map pixel pair and the leap book that rides the held
//! clock (`lp`): where the character last stood, its anchor, and when each journey, portal and death ended.

use serde_json::{json, Map, Value};

use dfo_travel::world::world_pixel_ok;

use crate::net::v::{is_safe, n, rec};

/// `leapPixelOk`: `[x, y]`, each a lawful world pixel (Tamriel-wide).
pub fn leap_pixel_ok(v: Option<&Value>) -> bool {
    v.and_then(Value::as_array)
        .is_some_and(|a| a.len() == 2 && a.iter().all(|p| p.as_f64().is_some_and(world_pixel_ok)))
}

fn stamped(v: Option<&Value>) -> Option<&Vec<Value>> {
    let a = v?.as_array().filter(|a| a.len() == 3)?;
    let pixel = Value::Array(a[..2].to_vec());
    (leap_pixel_ok(Some(&pixel)) && is_safe(a.get(2)) && n(a.get(2)).is_some_and(|t| t >= 0.0)).then_some(a)
}

/// `leapBookOf`: the lawful book, a fresh copy, or None when it holds nothing.
pub fn leap_book_of(v: Option<&Value>) -> Option<Value> {
    let o = rec(v)?;
    let mut out = Map::new();
    for f in ["s", "a"] {
        if leap_pixel_ok(o.get(f)) {
            out.insert(f.into(), json!([o[f][0], o[f][1]]));
        }
    }
    if n(o.get("k")) == Some(1.0) {
        out.insert("k".into(), json!(1));
    }
    for f in ["j", "p", "d"] {
        if let Some(a) = stamped(o.get(f)) {
            out.insert(f.into(), json!([a[0], a[1], a[2]]));
        }
    }
    (!out.is_empty()).then_some(Value::Object(out))
}
