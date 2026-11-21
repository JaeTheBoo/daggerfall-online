//! src/systems/quest/castMarkers.js: a site's quest markers laid on its made interior's own.
//!
//! Left out: layMadeBuildingMarkers, the host's walk of the machine's site links and the world's blocks that finds
//! each made interior; it hands each to [`lay_cast_markers`].
//!
//! Full paths of the JS this module ports: `src/systems/quest/castMarkers.js`.

use serde_json::{json, Map, Value};

use crate::js::{to_number, truthy, value_to_string};

/// MeshReader.GlobalScale.
const UNIT: f64 = 0.025;
const EDITOR_FLATS: f64 = 199.0;

fn at(f: &Value) -> Value {
    let n = |k: &str| to_number(f.get(k));
    json!({ "x": crate::js::number(n("xPos") * UNIT), "y": crate::js::number(-n("yPos") * UNIT),
            "z": crate::js::number(n("zPos") * UNIT) })
}

fn same(a: Option<&Value>, b: Option<&Value>) -> bool {
    let (Some(a), Some(b)) = (a.filter(|a| truthy(Some(a))), b.filter(|b| truthy(Some(b)))) else { return false };
    ["x", "y", "z"].iter().all(|k| (to_number(a.get(*k)) - to_number(b.get(*k))).abs() < 1e-6)
}

/// `{ ...v }`: an object's own keys, nothing for anything else (a string's characters aside).
fn spread(v: Option<&Value>) -> Value {
    Value::Object(v.and_then(Value::as_object).cloned().unwrap_or_else(Map::new))
}

/// Moves marker `m` onto `p`, keeping where it stood first (`curatedFrom`). Whether it moved.
fn move_to(m: &mut Value, p: &Value) -> bool {
    if same(m.get("flatPosition"), Some(p)) {
        return false;
    }
    let from = spread(m.get("flatPosition"));
    let Some(o) = m.as_object_mut() else { return false };
    if matches!(o.get("curatedFrom"), None | Some(Value::Null)) {
        o.insert("curatedFrom".into(), from);
    }
    o.insert("flatPosition".into(), spread(Some(p)));
    true
}

fn list_len(v: Option<&Value>) -> usize {
    v.and_then(Value::as_array).map_or(0, Vec::len)
}

/// `layCastMarkers(siteDetails, interior)`: each of the site's spawn and item markers onto the interior's own of its
/// kind and number, its selected marker onto the one it was a copy of. A site whose lists are not the interior's
/// count is left alone. The selected marker is its own copy, as a save holds it. Answers how many moved.
pub fn lay_cast_markers(site: &mut Value, interior: &Value) -> usize {
    let (mut spawn, mut item) = (Vec::new(), Vec::new());
    for f in interior.get("blockFlatObjectRecords").and_then(Value::as_array).into_iter().flatten() {
        if f.get("textureArchive").and_then(Value::as_f64) != Some(EDITOR_FLATS) {
            continue;
        }
        match f.get("textureRecord").map(value_to_string).as_deref() {
            Some("11") => spawn.push(at(f)),
            Some("18") => item.push(at(f)),
            _ => {}
        }
    }
    let keys = [("questSpawnMarkers", &spawn), ("questItemMarkers", &item)];
    if keys.iter().any(|(k, laid)| list_len(site.get(*k)) != laid.len()) {
        return 0;
    }
    let sel_pos = site.pointer("/selectedMarker/flatPosition").filter(|p| truthy(Some(p))).cloned();
    let sel_to = sel_pos.and_then(|sp| {
        keys.iter().find_map(|(k, laid)| {
            let held = site.get(*k).and_then(Value::as_array)?;
            let n = held.iter().position(|m| same(m.get("flatPosition"), Some(&sp)))?;
            laid.get(n).cloned()
        })
    });
    let mut moved = 0;
    for (k, laid) in keys {
        if let Some(held) = site.get_mut(k).and_then(Value::as_array_mut) {
            for (m, p) in held.iter_mut().zip(laid.iter()) {
                if truthy(m.get("flatPosition")) && move_to(m, p) {
                    moved += 1;
                }
            }
        }
    }
    if let (Some(to), Some(sel)) = (sel_to, site.get_mut("selectedMarker")) {
        if move_to(sel, &to) {
            moved += 1;
        }
    }
    moved
}
