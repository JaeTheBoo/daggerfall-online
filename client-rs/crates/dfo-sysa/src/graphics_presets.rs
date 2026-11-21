//! `src/systems/graphicsPresets.js`: the graphics preset - one choice over the Features rows that cost the most. High
//! is how the game ships (every value its row's default); a preset is the rows' values, read back to say which preset
//! the rows stand at, or Custom (None).

use serde_json::{json, Value};

/// `PRESET_ROWS`, in the order the page draws them.
pub const PRESET_ROWS: [&str; 7] =
    ["land-view-distance", "grass", "cloud-quality", "ground-sharpness", "water-quality", "wet-world", "real-windows"];
/// `PRESET_PARTS`: the drawer switches a preset sets, by pref.
pub const PRESET_PARTS: [&str; 1] = ["steadyShadows"];

/// One preset: its id, label, the rows' values (PRESET_ROWS' order) and its parts (PRESET_PARTS' order).
#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub id: &'static str,
    pub label: &'static str,
    pub values: [Value; 7],
    pub parts: [bool; 1],
}

/// `GRAPHICS_PRESETS`: Low, Medium, High, Ultra.
pub fn graphics_presets() -> [Preset; 4] {
    let p = |id, label, v: [Value; 7], steady| Preset { id, label, values: v, parts: [steady] };
    [
        p(
            "low",
            "Low",
            [json!(3), json!(0.25), json!("lo"), json!("off"), json!("simple"), json!("off"), json!("off")],
            false,
        ),
        p(
            "medium",
            "Medium",
            [json!(4), json!(0.5), json!("lo"), json!("default"), json!("simple"), json!("wet"), json!("rooms")],
            true,
        ),
        p(
            "high",
            "High",
            [json!(5), json!(1), json!("default"), json!("default"), json!("full"), json!("full"), json!("full")],
            true,
        ),
        p(
            "ultra",
            "Ultra",
            [json!(6), json!(1), json!("hi"), json!("max"), json!("full"), json!("full"), json!("full")],
            true,
        ),
    ]
}

/// `presetNow(valueOf, partOf, asRead)`: the preset the rows and parts stand at, or None (Custom). Compared as
/// `String(...)`; `as_read(id, v)` is what a row reads once `v` is written (presetAsRead: the row's lane's `readOf`).
pub fn preset_now(
    value_of: &dyn Fn(&str) -> Value,
    part_of: &dyn Fn(&str) -> Value,
    as_read: &dyn Fn(&str, &Value) -> Value,
) -> Option<Preset> {
    graphics_presets().into_iter().find(|p| {
        PRESET_ROWS
            .iter()
            .zip(&p.values)
            .all(|(id, v)| crate::js::js_string(&value_of(id)) == crate::js::js_string(&as_read(id, v)))
            && PRESET_PARTS.iter().zip(p.parts).all(|(k, v)| crate::js::js_string(&part_of(k)) == v.to_string())
    })
}
