//! src/systems/travel/travelFarPlaces.js: the settlements the Overworld's edge names beyond the view's grid, nearest first, and a
//! distance in words.
//!
//! Full paths of the JS this module ports: `src/systems/travel/travelFarPlaces.js`.

use serde_json::Value;

use crate::js::jsmath::hypot2;
use crate::js::{to_fixed, value_to_string};

use super::js_round;

/// How far the edge looks for places (map pixels, a circle).
pub const TV_FAR_RANGE: f64 = 24.0;
/// The most far places marked at once.
pub const TV_FAR_MAX: usize = 10;
/// A map pixel's width in kilometres.
pub const PIXEL_KM: f64 = 0.8192;
/// The settlements the edge speaks for: TownCity, TownHamlet, TownVillage (MapsFile's location types).
pub const TV_FAR_TYPES: [f64; 3] = [0.0, 1.0, 2.0];

/// `farDistanceText(km)`: tenths of a kilometre under ten, whole kilometres past it; '' for no distance.
pub fn far_distance_text(km: f64) -> String {
    if !km.is_finite() || km < 0.0 {
        return String::new();
    }
    if km < 10.0 {
        format!("{} km", to_fixed(js_round(km * 10.0) / 10.0, 1))
    } else {
        format!("{} km", crate::js::number_to_string(js_round(km)))
    }
}

/// A pixel of the index and the location standing on it.
#[derive(Clone, Debug, PartialEq)]
pub struct PixelLoc {
    pub x: f64,
    pub y: f64,
    pub loc: Value,
}

/// The `"x,y"` key's two numbers, as `Number(key.slice(...))` reads them.
pub fn key_pixel(key: &str) -> (f64, f64) {
    let num = crate::js::string_to_number;
    match key.find(',') {
        Some(c) => (num(&key[..c]), num(&key[c + 1..])),
        // indexOf -1: slice(0, -1) and slice(0), as the JS does
        None => {
            let cut = key.char_indices().next_back().map_or(0, |(i, _)| i);
            (num(&key[..cut]), num(key))
        }
    }
}

/// `settlementPixels(index)`: every named location of TV_FAR_TYPES in the pixel index (`"x,y"` -> the location).
pub fn settlement_pixels(index: &[(String, Value)]) -> Vec<PixelLoc> {
    let mut out = Vec::new();
    for (key, loc) in index {
        if !crate::js::truthy(loc.get("name")) {
            continue;
        }
        let t = loc.get("mapTableData").and_then(|m| m.get("locationType")).and_then(Value::as_f64);
        if !t.is_some_and(|t| TV_FAR_TYPES.contains(&t)) {
            continue;
        }
        let (x, y) = key_pixel(key);
        out.push(PixelLoc { x, y, loc: loc.clone() });
    }
    out
}

/// A far place: `far:<mapId>`, its summary, its pixel and its distance (map pixels).
#[derive(Clone, Debug, PartialEq)]
pub struct FarPlace {
    pub key: String,
    pub summary: Value,
    pub x: f64,
    pub y: f64,
    pub d: f64,
}

/// `farPlaces({ at, near, settlements, summaryOf, range, max })`: the settlements beyond the grid's square and
/// within the range's circle that `summary_of` answers for (discovered), nearest first, at most `max`.
pub fn far_places(
    at: (f64, f64),
    near: f64,
    settlements: &[(f64, f64)],
    summary_of: &dyn Fn(f64, f64) -> Option<Value>,
    range: f64,
    max: usize,
) -> Vec<FarPlace> {
    let mut found = Vec::new();
    for &(sx, sy) in settlements {
        let (dx, dy) = (sx - at.0, sy - at.1);
        let cheb = crate::js::max(dx.abs(), dy.abs());
        if cheb <= near || hypot2(dx, dy) > range {
            continue;
        }
        let Some(summary) = summary_of(sx, sy).filter(|s| crate::js::truthy(Some(s))) else { continue };
        let key = format!("far:{}", summary.get("mapId").map_or("undefined".into(), value_to_string));
        found.push(FarPlace { key, summary, x: sx, y: sy, d: hypot2(dx, dy) });
    }
    // shortcut: byte order stands in for localeCompare - the keys are `far:` and a number
    dfo_js::sort_by(&mut found, |a, b| {
        (a.d.partial_cmp(&b.d).unwrap_or(std::cmp::Ordering::Equal).then(a.key.cmp(&b.key))) as i8 as f64
    });
    found.truncate(max);
    found
}
