//! The arena-wild fixtures' reading, shared by the `wild_*` tests (`#[path]`-included; its own test binary is empty).
#![allow(dead_code)]

use std::path::PathBuf;

use dfo_arena::wild::mask::{build_wild_mask, MaskSpec, WildMask};
use serde_json::{json, Value};

/// A fixture of `conformance/arena-wild.fixture.mjs`.
pub fn load(name: &str) -> Value {
    let p =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../conformance/fixtures/arena-wild/{name}.json"));
    let s = std::fs::read_to_string(&p)
        .unwrap_or_else(|e| panic!("{}: {e} (run conformance/arena-wild.fixture.mjs)", p.display()));
    serde_json::from_str(&s).unwrap()
}

fn hex_of(v: &Value) -> Option<f64> {
    let o = v.as_object()?;
    if o.len() != 1 {
        return None;
    }
    let h = o.get("f")?.as_str()?;
    if h.len() != 16 {
        return None;
    }
    u64::from_str_radix(h, 16).ok().map(f64::from_bits)
}

/// A fixture number (an integer, or `{"f": hex}`).
pub fn f(v: &Value) -> f64 {
    hex_of(v).or_else(|| v.as_f64()).unwrap_or_else(|| panic!("not a number: {v}"))
}

/// A fixture number or `None` for null/missing.
pub fn fo(v: Option<&Value>) -> Option<f64> {
    match v {
        None | Some(Value::Null) => None,
        Some(v) => Some(f(v)),
    }
}

/// A Rust number as the fixture writes it.
pub fn jf(x: f64) -> Value {
    if x == x.trunc() && x.abs() <= 9_007_199_254_740_991.0 && !(x == 0.0 && x.is_sign_negative()) {
        json!(x as i64)
    } else {
        let b = x.to_bits();
        json!({ "f": format!("{:08x}{:08x}", b >> 32, b & 0xffff_ffff) })
    }
}

/// A fixture value with its numbers decoded (NaN and the infinities, which JSON cannot hold, become null).
pub fn dec(v: &Value) -> Value {
    if let Some(x) = hex_of(v) {
        return serde_json::Number::from_f64(x).map_or(Value::Null, |n| {
            if x == x.trunc() && x.abs() < 9e15 && !(x == 0.0 && x.is_sign_negative()) {
                json!(x as i64)
            } else {
                Value::Number(n)
            }
        });
    }
    match v {
        Value::Array(a) => Value::Array(a.iter().map(dec).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), dec(x))).collect()),
        x => x.clone(),
    }
}

/// A Rust value with its floats written as the fixture writes them.
pub fn enc(v: &Value) -> Value {
    match v {
        Value::Number(n) => match n.as_i64() {
            Some(i) => json!(i),
            None => jf(n.as_f64().unwrap()),
        },
        Value::Array(a) => Value::Array(a.iter().map(enc).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), enc(x))).collect()),
        x => x.clone(),
    }
}

/// The fixture's synthetic shape: the last circle holding a pixel decides it.
pub fn shape_in(circles: &Value) -> impl Fn(i64, i64) -> bool + '_ {
    move |x, y| {
        let mut v = false;
        for c in circles.as_array().unwrap() {
            let (cx, cy, r, s) =
                (c[0].as_i64().unwrap(), c[1].as_i64().unwrap(), c[2].as_i64().unwrap(), c[3].as_i64().unwrap());
            if (x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r {
                v = s > 0;
            }
        }
        v
    }
}

/// The fixture's mask of a spec.
pub fn make_mask(spec: &Value) -> WildMask {
    let pin = shape_in(&spec["circles"]);
    let (ox, oy, cell) = (spec["ox"].as_i64().unwrap(), spec["oy"].as_i64().unwrap(), spec["cell"].as_i64().unwrap());
    let mid = cell / 2;
    let in_zone = |cx: i64, cy: i64| pin(ox + cx * cell + mid, oy + cy * cell + mid);
    let mut s = MaskSpec::new(spec["width"].as_u64().unwrap() as usize, spec["height"].as_u64().unwrap() as usize);
    s.ox = ox;
    s.oy = oy;
    s.cell = cell;
    s.in_zone = Some(&in_zone);
    if spec["exact"].as_bool().unwrap() {
        s.pixel_in = Some(&pin);
    }
    if let Some(n) = spec.get("nearPx") {
        s.near_px = f(n);
    }
    build_wild_mask(&s)
}

/// The fixture's free pixel: a hash of the pixel.
pub fn free_at(x: f64, y: f64) -> bool {
    let (x, y) = (x as i64 as i32, y as i64 as i32);
    !((x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) as u32).is_multiple_of(5)
}

/// The fixture's ground height: a hash of the pixel.
pub fn height_at(x: f64, y: f64) -> f64 {
    let (x, y) = (x as i64 as i32, y as i64 as i32);
    f64::from(((x.wrapping_mul(2_654_435_761u32 as i32) ^ y.wrapping_mul(40503)) as u32) % 1000)
}

/// A string field or None.
pub fn so(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str)
}
