//! Port of src/world/land/landLayer.js, its reading of src/world/land/landEdits.json: the land as data, each row a
//! rectangle of world pixels and its ground (`height` a WOODS byte, `climate` a CLIMATE.PAK byte), later rows winning;
//! a bad row dropped (a row in the seam band past the Bay's edge or in the Eltheric Ocean's box is refused). The rows
//! are ours, not the game's: DFU has no land edits, so the crate reads the JS's own file.
//!
//! Left to the host: writing the Bay's rows into WOODS.WLD and CLIMATE.PAK as they are served (landServedBytes, and
//! the filed bytes under them), and a test's layer in place of the game's (setLandLayer: build one with
//! [`land_layer_of`]).

use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

use crate::ether::in_ether_law;
use crate::{in_bay, WORLD_PIXEL_SPAN};

/// The JS's own rows.
pub const LAND_EDITS_JSON: &str = include_str!("../../../../src/world/land/landEdits.json");

/// The highest water byte.
pub const WATER_LINE: u8 = 3;
/// The band past the Bay's edge whose ground is the Bay's own, then blended.
pub const LAND_SEAM_REACH: i32 = 14;
/// The least land byte.
pub const LAND_LEAST: f64 = 6.0;
/// The widest side of one row's rectangle, pixels.
pub const LAND_ROW_SIDE_MAX: f64 = 64.0;
/// CLIMATE.PAK's climate values.
const CLIMATE_BYTES: std::ops::RangeInclusive<i64> = 223..=232;
const OCEAN: f64 = 223.0;
// BAY-OWN: the Bay's own extent, the seam measured from its edge
const BAY_W: i32 = 1000;
const BAY_H: i32 = 500;

fn int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|f| f.fract() == 0.0)
}
fn safe_int(v: Option<&Value>) -> Option<f64> {
    int(v).filter(|f| f.abs() <= 9007199254740991.0)
}
fn grid(x: Option<f64>, y: Option<f64>) -> bool {
    matches!((x, y), (Some(x), Some(y)) if x.abs() < WORLD_PIXEL_SPAN as f64 && y.abs() < WORLD_PIXEL_SPAN as f64)
}
/// `r.k ?? d`.
fn or(r: &serde_json::Map<String, Value>, k: &str, d: f64) -> Option<f64> {
    match r.get(k) {
        None | Some(Value::Null) => Some(d),
        v => safe_int(v),
    }
}

/// Whether a pixel is in the band past the Bay's edge where the ground is the Bay's (Chebyshev).
fn in_seam_pixel(i: i32, j: i32) -> bool {
    let d = 0.max(-i).max(i - (BAY_W - 1)).max(-j).max(j - (BAY_H - 1));
    d > 0 && d <= LAND_SEAM_REACH
}

fn any_pixel(x: i32, y: i32, w: i32, h: i32, is: impl Fn(i32, i32) -> bool) -> bool {
    (y..y + h).any(|j| (x..x + w).any(|i| is(i, j)))
}

/// landRowProblems: a row's problems as words, none for a good row.
pub fn land_row_problems(r: &Value) -> Vec<&'static str> {
    let Value::Object(r) = r else { return vec!["not a row"] };
    let mut out = Vec::new();
    let side = |v: Option<f64>| v.is_some_and(|v| (1.0..=LAND_ROW_SIDE_MAX).contains(&v));
    let (w, h) = (or(r, "w", 1.0), or(r, "h", 1.0));
    let (x, y) = (int(r.get("x")), int(r.get("y")));
    if !grid(x, y) {
        out.push("pixel");
    } else {
        let (x, y) = (x.unwrap(), y.unwrap());
        if !side(w) || !side(h) || !grid(Some(x + w.unwrap() - 1.0), Some(y + h.unwrap() - 1.0)) {
            out.push("size");
        } else {
            let (x, y, w, h) = (x as i32, y as i32, w.unwrap() as i32, h.unwrap() as i32);
            if any_pixel(x, y, w, h, in_seam_pixel) {
                out.push("seam");
            } else if any_pixel(x, y, w, h, in_ether_law) {
                out.push("ether");
            }
        }
    }
    let height = r.get("height");
    let hv = height.and_then(Value::as_f64);
    if height.is_some() && !safe_int(height).is_some_and(|h| h <= 255.0 && (h == 0.0 || h >= LAND_LEAST)) {
        out.push("height");
    }
    let climate = r.get("climate");
    if climate.is_some() && !int(climate).is_some_and(|c| CLIMATE_BYTES.contains(&(c as i64))) {
        out.push("climate");
    } else if if climate.and_then(Value::as_f64) == Some(OCEAN) {
        hv != Some(0.0)
    } else {
        hv.is_some_and(|h| h >= LAND_LEAST) && climate.is_none()
    } {
        out.push("land-climate");
    }
    if height.is_none() && climate.is_none() {
        out.push("says nothing");
    }
    if !r.get("note").and_then(Value::as_str).is_some_and(|n| !dfo_js::trim(n).is_empty()) {
        out.push("note");
    }
    out
}

/// A pixel's edits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LandEdit {
    pub height: Option<u8>,
    pub climate: Option<i32>,
}

/// landLayerOf's layer: the good rows, the dropped rows' indices, each pixel's edit, and a stamp that moves with the
/// rows ('' for none).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LandLayer {
    pub rows: Vec<Value>,
    pub dropped: Vec<usize>,
    pub stamp: String,
    at: HashMap<(i32, i32), LandEdit>,
    bay: Vec<(i32, i32)>,
}

impl LandLayer {
    /// The pixels edited.
    pub fn size(&self) -> usize {
        self.at.len()
    }
    /// heightAt: a pixel's edited height.
    pub fn height_at(&self, x: i32, y: i32) -> Option<u8> {
        self.at.get(&(x, y)).and_then(|e| e.height)
    }
    /// climateAt: a pixel's edited climate.
    pub fn climate_at(&self, x: i32, y: i32) -> Option<i32> {
        self.at.get(&(x, y)).and_then(|e| e.climate)
    }
    /// bayPixels: the Bay's edited pixels, in the order first edited.
    pub fn bay_pixels(&self) -> Vec<(i32, i32, LandEdit)> {
        self.bay.iter().map(|&(x, y)| (x, y, self.at[&(x, y)])).collect()
    }
}

/// JSON.stringify of a row (numbers as the JS writes them).
fn stringify(v: &Value, out: &mut String) {
    match v {
        Value::Number(n) => out.push_str(&dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN))),
        Value::String(s) => out.push_str(&serde_json::to_string(s).unwrap()),
        Value::Array(a) => {
            out.push('[');
            for (k, e) in a.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                stringify(e, out);
            }
            out.push(']');
        }
        Value::Object(m) => {
            out.push('{');
            for (k, (key, e)) in m.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).unwrap());
                out.push(':');
                stringify(e, out);
            }
            out.push('}');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// FNV-1a of a string's UTF-16 units, in base 36.
fn fnv36(s: &str) -> String {
    let mut h: u32 = 0x811c9dc5;
    for u in s.encode_utf16() {
        h = (h ^ u as u32).wrapping_mul(0x01000193);
    }
    let mut digits = Vec::new();
    loop {
        digits.push(std::char::from_digit(h % 36, 36).unwrap());
        h /= 36;
        if h == 0 {
            break;
        }
    }
    digits.iter().rev().collect()
}

/// landLayerOf: the layer of the good rows of a landEdits document.
pub fn land_layer_of(json: &Value) -> LandLayer {
    let raw = json.get("edits").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    let mut layer = LandLayer::default();
    for (i, r) in raw.iter().enumerate() {
        if land_row_problems(r).is_empty() {
            layer.rows.push(r.clone());
        } else {
            layer.dropped.push(i);
        }
    }
    for r in &layer.rows {
        let n = |k: &str, d: f64| r.get(k).and_then(Value::as_f64).unwrap_or(d) as i32;
        let (x, y, w, h) = (n("x", 0.0), n("y", 0.0), n("w", 1.0), n("h", 1.0));
        let height = r.get("height").and_then(Value::as_f64).map(|v| v as u8);
        let climate = r.get("climate").and_then(Value::as_f64).map(|v| v as i32);
        for py in y..y + h {
            for px in x..x + w {
                let e = layer.at.entry((px, py)).or_default();
                e.height = height.or(e.height);
                e.climate = climate.or(e.climate);
                if in_bay(px, py) && !layer.bay.contains(&(px, py)) {
                    layer.bay.push((px, py));
                }
            }
        }
    }
    if !layer.rows.is_empty() {
        let mut s = String::new();
        stringify(&Value::Array(layer.rows.clone()), &mut s);
        layer.stamp = fnv36(&s);
    }
    layer
}

/// landLayer: the layer every reader reads, the game's file.
pub fn land_layer() -> &'static LandLayer {
    static LAYER: OnceLock<LandLayer> = OnceLock::new();
    LAYER.get_or_init(|| land_layer_of(&serde_json::from_str(LAND_EDITS_JSON).unwrap_or(Value::Null)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rows_are_checked_as_the_js_checks_them() {
        let ok = json!({ "x": 2000, "y": -40, "w": 2, "height": 9, "climate": 226, "note": "a hill" });
        assert!(land_row_problems(&ok).is_empty());
        assert_eq!(land_row_problems(&json!(3)), ["not a row"]);
        assert_eq!(land_row_problems(&json!({ "x": 1005, "y": 10, "height": 0, "note": "n" })), ["seam"]);
        assert_eq!(land_row_problems(&json!({ "x": 100, "y": -5000, "height": 0, "note": "n" })), ["ether"]);
        assert_eq!(land_row_problems(&json!({ "x": 2000, "y": 0, "w": 65, "height": 0, "note": "n" })), ["size"]);
        assert_eq!(land_row_problems(&json!({ "x": 2000, "y": 0, "height": 4, "note": " " })), ["height", "note"]);
        assert_eq!(land_row_problems(&json!({ "x": 2000, "y": 0, "height": 9, "note": "n" })), ["land-climate"]);
        assert_eq!(land_row_problems(&json!({ "x": 2000, "y": 0, "climate": 223, "note": "n" })), ["land-climate"]);
        assert_eq!(land_row_problems(&json!({ "x": 2000.5, "y": 0, "note": "n" })), ["pixel", "says nothing"]);
    }

    #[test]
    fn later_rows_win_and_the_bay_is_kept_apart() {
        let doc = json!({ "edits": [
            { "x": 10, "y": 10, "w": 2, "height": 9, "climate": 226, "note": "a" },
            { "x": 11, "y": 10, "climate": 231, "note": "b" },
            { "x": 2000, "y": 0, "height": 0, "note": "c" },
            { "x": 1005, "y": 0, "height": 0, "note": "seam" },
        ]});
        let l = land_layer_of(&doc);
        assert_eq!((l.rows.len(), l.dropped.clone(), l.size()), (3, vec![3], 3));
        assert_eq!((l.height_at(11, 10), l.climate_at(11, 10), l.climate_at(10, 10)), (Some(9), Some(231), Some(226)));
        assert_eq!(l.bay_pixels().len(), 2);
        assert!(!l.stamp.is_empty());
        assert!(land_layer().rows.len() + land_layer().dropped.len() < 10_000);
    }
}
