//! Ocean Holes' abyss against the JS: conformance/fixtures/scenerules/scenes_ocean.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::js::{strict_eq, truthy};
use dfo_scenerules::scenes::top::ocean_holes_abyss::*;
use serde_json::{json, Value};

/// The fixture's scenario as the host's seams answer it: restore, the frame's binding, the door and the stand.
fn abyss(scn: &Value, abyss_id: &Value) -> Value {
    let saved = scn.get("saved").filter(|v| !v.is_null());
    let mut data = restored_data(saved);
    let inside = scn["inside"] == json!(true);
    let tpl = json!({ "regionIndex": 17, "locationIndex": 40 });
    let loc = scn.get("loc").cloned().unwrap_or(tpl);
    let loaded = |d: &Value| {
        inside
            && strict_eq(loc.get("regionIndex"), d.get("TemplateRegionIndex"))
            && strict_eq(loc.get("locationIndex"), d.get("TemplateLocationIndex"))
    };
    if truthy(data.get("Active")) && !loaded(&data) {
        data["Active"] = json!(false);
    }
    let pixel = scn.get("pixel").cloned().unwrap_or(json!({ "x": 300, "y": 200 }));
    let at_pixel = if f(&data["TemplateMapX"]) >= 0.0 && f(&data["TemplateMapY"]) >= 0.0 {
        pixel["x"] == data["TemplateMapX"] && pixel["y"] == data["TemplateMapY"]
    } else {
        true
    };
    let name = scn.get("name").and_then(Value::as_str).unwrap_or("The Drowned Hall");
    let bound = loaded(&data) && at_pixel && data["DungeonName"].as_str() == Some(name) && !abyss_id.is_null();
    let active = truthy(data.get("Active"));
    let mut out = json!({
        "bound": bound,
        "loadRebuilds": load_rebuilds(false, false, &data, saved),
        "loadRebuildsNull": load_rebuilds(false, false, &data, None),
        "returnPoint": return_point(&data),
        "pending": active && bound,
    });
    refresh_recall_binding(&mut data, scn.get("anchor").filter(|a| !a.is_null()), bound, (5000.0, 7000.0));
    out["save"] = data.clone();
    if scn["stand"] == json!(true) {
        let surface = scn.get("surface").map(f);
        let entrance = scn
            .get("entrance")
            .map(|e| ([f(&e["position"][0]), f(&e["position"][1]), f(&e["position"][2])], f(&e["topY"])));
        let depth = truthy(data.get("HasReturnPitDepth")).then(|| f(&data["ReturnPitDepth"]));
        out["placed"] = match ocean_place(true, surface, entrance, depth, || (1234.5, -77.25)) {
            OceanPlace::Feet(p) => json!([["feet", p.map(num)]]),
            OceanPlace::CentreY(y) => json!([["centre", num(y)]]),
            OceanPlace::Stay => json!([]),
        };
    }
    out
}

#[test]
fn scenes_ocean_matches_js() {
    check("scenes_ocean.json", 50, |name, a| match name {
        "newAbyssSaveData" => new_abyss_save_data(),
        "matchesRecallAnchor" => {
            let o = |v: &Value| {
                Some(v).filter(|v| !v.is_null()).map(|v| {
                    let mut v = v.clone();
                    // the fixture tags a NaN coordinate: read it back as a number
                    if let Some(p) = v.get_mut("position").and_then(Value::as_array_mut) {
                        for x in p.iter_mut() {
                            if x.is_string() {
                                *x = json!("NaN");
                            }
                        }
                    }
                    v
                })
            };
            json!(matches_recall_anchor(o(&a[0]).as_ref(), o(&a[1]).as_ref()))
        }
        "oceanAbyss" => abyss(&a[0], &a[1]),
        _ => panic!("no case {name}"),
    });
}
