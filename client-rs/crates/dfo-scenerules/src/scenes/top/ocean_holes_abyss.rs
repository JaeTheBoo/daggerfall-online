//! Ocean Holes' abyss dungeon (`src/scenes/oceanHolesAbyss.js`): its save data, the Recall binding, the depth the way back
//! records, where the swimmer stands on the way up, and the door a dungeon death wakes at. The descent itself (the
//! template, the teleport, the flood) is the host's: see the crate's report.

use dfo_motor::jsmath::fround as f32_;
use serde_json::{json, Map, Value};

use crate::js::{strict_eq, truthy};

/// OceanHoleSaveData's defaults (`newAbyssSaveData`), in the JS's key order.
pub fn new_abyss_save_data() -> Value {
    json!({
        "Active": false, "PitMapX": 0, "PitMapY": 0, "ReturnWorldX": 0, "ReturnWorldZ": 0, "HasReturnPitDepth": false,
        "ReturnPitDepth": 0, "TemplateRegionIndex": -1, "TemplateLocationIndex": -1, "TemplateMapX": -1, "TemplateMapY": -1,
        "DungeonName": "", "RecallBinding": null,
    })
}

/// `restoredData(saved)`: a save's record in the defaults' shape; a missing field keeps its default.
pub fn restored_data(saved: Option<&Value>) -> Value {
    let mut d = new_abyss_save_data();
    if let (Some(Value::Object(s)), Value::Object(m)) = (saved, &mut d) {
        for (k, v) in m.iter_mut() {
            if let Some(x) = s.get(k) {
                *v = x.clone();
            }
        }
    }
    d
}

const BINDING_DATA_KEYS: [&str; 11] = [
    "PitMapX",
    "PitMapY",
    "ReturnWorldX",
    "ReturnWorldZ",
    "HasReturnPitDepth",
    "ReturnPitDepth",
    "TemplateRegionIndex",
    "TemplateLocationIndex",
    "TemplateMapX",
    "TemplateMapY",
    "DungeonName",
];

/// `bindingOf(data, anchor)`: an OceanHoleRecallBinding from the data and a Recall anchor.
pub fn binding_of(data: &Value, anchor: &Value) -> Value {
    let mut m = Map::new();
    let or_null = |v: Option<&Value>| v.cloned().unwrap_or(Value::Null);
    m.insert("AnchorWorldX".into(), or_null(anchor.get("worldPosX")));
    m.insert("AnchorWorldZ".into(), or_null(anchor.get("worldPosZ")));
    m.insert(
        "AnchorPosition".into(),
        Value::Array(anchor.get("position").and_then(Value::as_array).cloned().unwrap_or_default()),
    );
    for k in BINDING_DATA_KEYS {
        m.insert(k.into(), or_null(data.get(k)));
    }
    Value::Object(m)
}

/// `matchesRecallAnchor(binding, anchor)`: an anchor inside a dungeon, at the binding's world coordinates, within
/// 0.1 m (Unity's `sqrMagnitude < 0.01f`, in floats).
pub fn matches_recall_anchor(binding: Option<&Value>, anchor: Option<&Value>) -> bool {
    let (Some(b), Some(a)) = (binding.filter(|b| truthy(Some(b))), anchor.filter(|a| truthy(Some(a)))) else {
        return false;
    };
    if !truthy(a.get("insideDungeon"))
        || !strict_eq(a.get("worldPosX"), b.get("AnchorWorldX"))
        || !strict_eq(a.get("worldPosZ"), b.get("AnchorWorldZ"))
    {
        return false;
    }
    let at = |v: &Value, i: usize| crate::js::to_number(v.get(i));
    let d = |i: usize| {
        let ap = a.get("position").unwrap_or(&Value::Null);
        let bp = b.get("AnchorPosition").unwrap_or(&Value::Null);
        f32_(f32_(at(ap, i)) - f32_(at(bp, i)))
    };
    let (dx, dy, dz) = (d(0), d(1), d(2));
    f32_(f32_(f32_(dx * dx) + f32_(dy * dy)) + f32_(dz * dz)) < f32_(0.01)
}

/// The Recall binding kept as the frame runs (`refreshRecallBinding`): while the abyss is active and the live dungeon
/// is the bound abyss (`bound`, isBoundAbyssDungeon), an anchor inside it at the GPS's world coordinates that the
/// binding does not match yet becomes the binding; while it is not, a binding the anchor no longer matches is let go.
pub fn refresh_recall_binding(data: &mut Value, anchor: Option<&Value>, bound: bool, gps: (f64, f64)) {
    if truthy(data.get("Active")) {
        let Some(a) = anchor.filter(|a| truthy(Some(a))) else { return };
        let at_gps = a.get("worldPosX").and_then(Value::as_f64) == Some(gps.0)
            && a.get("worldPosZ").and_then(Value::as_f64) == Some(gps.1);
        if bound
            && truthy(a.get("insideDungeon"))
            && at_gps
            && !matches_recall_anchor(data.get("RecallBinding"), Some(a))
        {
            data["RecallBinding"] = binding_of(data, a);
        }
    } else if truthy(data.get("RecallBinding")) && !matches_recall_anchor(data.get("RecallBinding"), anchor) {
        data["RecallBinding"] = Value::Null;
    }
}

/// `applyRecallBinding(b)`: the binding's pit, way back and template become the data's; the binding is spent.
pub fn apply_recall_binding(data: &mut Value, b: &Value) {
    for k in BINDING_DATA_KEYS {
        data[k] = b.get(k).cloned().unwrap_or(Value::Null);
    }
    data["RecallBinding"] = Value::Null;
}

/// Where the respawner stands in a Recall (`isPendingAbyssRecall`'s facts).
pub struct RecallLanding<'a> {
    pub respawning: bool,
    pub load_in_progress: bool,
    pub anchor: Option<&'a Value>,
    /// The live dungeon's location (`d.location()`), None with no dungeon.
    pub dungeon: Option<&'a Value>,
    /// The GPS's map pixel.
    pub pixel: (f64, f64),
}

/// `isPendingAbyssRecall`: a Recall landing in the bound template's dungeon, before the binding is applied.
pub fn is_pending_abyss_recall(binding: Option<&Value>, at: &RecallLanding<'_>) -> bool {
    if !at.respawning || at.load_in_progress {
        return false;
    }
    let (Some(b), Some(loc)) = (binding, at.dungeon) else { return false };
    if !matches_recall_anchor(Some(b), at.anchor) {
        return false;
    }
    let n = |k: &str| crate::js::to_number(b.get(k));
    if n("TemplateMapX") >= 0.0
        && n("TemplateMapY") >= 0.0
        && (at.pixel.0 != n("TemplateMapX") || at.pixel.1 != n("TemplateMapY"))
    {
        return false;
    }
    strict_eq(loc.get("regionIndex"), b.get("TemplateRegionIndex"))
        && strict_eq(loc.get("locationIndex"), b.get("TemplateLocationIndex"))
}

/// tryEnterPit's recorded depth: the sea's surface over the pit's top, in floats, kept when over 0.5 m.
/// Answers `(HasReturnPitDepth, ReturnPitDepth)`.
pub fn return_pit_depth(sea: Option<f64>, entrance_top: Option<f64>) -> (bool, f64) {
    match (sea, entrance_top) {
        (Some(s), Some(top)) => {
            let num = f32_(s - top);
            (num > 0.5, num)
        }
        _ => (false, 0.0),
    }
}

/// Where restoreOceanPosition stands the swimmer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OceanPlace {
    /// The feet at this point (on the pit's entrance, or by the recorded depth).
    Feet([f64; 3]),
    /// The controller's centre at this height: 0.1 m under the surface.
    CentreY(f64),
    /// Nowhere: the stream gave no surface.
    Stay,
}

/// `restoreOceanPosition`'s stand: back at the pit (`to_pit`) on its entrance (`entrance`: position and top) or by
/// the recorded depth (`depth`, with the pit's placement `placement`), else at the surface.
pub fn ocean_place(
    to_pit: bool,
    surface: Option<f64>,
    entrance: Option<([f64; 3], f64)>,
    depth: Option<f64>,
    placement: impl FnOnce() -> (f64, f64),
) -> OceanPlace {
    let Some(surface) = surface else { return OceanPlace::Stay };
    if to_pit {
        if let Some((p, top)) = entrance {
            return OceanPlace::Feet([p[0], f32_(top + 0.25), p[2]]);
        }
        if let Some(d) = depth {
            let (x, z) = placement();
            return OceanPlace::Feet([x, f32_(f32_(surface - d) + 0.25), z]);
        }
    }
    OceanPlace::CentreY(f32_(surface - 0.1))
}

/// `returnPoint()`: the drowned dungeon's door (its world coordinates and pit pixel), or None outside it.
pub fn return_point(data: &Value) -> Option<Value> {
    truthy(data.get("Active")).then(|| {
        let g = |k: &str| data.get(k).cloned().unwrap_or(Value::Null);
        json!({ "worldX": g("ReturnWorldX"), "worldZ": g("ReturnWorldZ"), "pixel": { "x": g("PitMapX"), "y": g("PitMapY") } })
    })
}

/// `loadRebuilds(saved)`: a load the abyss stands in is the world host's rebuild.
pub fn load_rebuilds(building: bool, entry_pending: bool, data: &Value, saved: Option<&Value>) -> bool {
    building || entry_pending || truthy(data.get("Active")) || truthy(saved.and_then(|s| s.get("Active")))
}

/// The words the descent and the way up say.
pub const ABYSS_REFUSED_TEXT: &str = "The darkness below refuses to open.";
/// `You descend into <name>.`
pub fn abyss_descend_text(name: &str) -> String {
    format!("You descend into {name}.")
}
/// `You rise from <name>.`
pub fn abyss_rise_text(name: &str) -> String {
    format!("You rise from {name}.")
}
