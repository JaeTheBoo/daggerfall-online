//! src/scenes/bootStartHost.js createBootStart's start past the Bay (farStartOf, bayGuardOf) against the JS
//! (conformance/dfo-ruleso/g_boot.mjs). The made host is the fixture's: the default start answers only for
//! Daggerfall/Daggerfall, the registry is the case's places.
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesj::boot_start::{far_pixel_of, FarPlace};
use dfo_ruleso::boot_guard::{bay_guard_of, far_start_of, BAY_DEFAULT_START};
use dfo_sysa::death_respawn::Place;

fn pixel(v: &Value) -> Option<(i64, i64)> {
    v.as_object().map(|p| (p["x"].as_i64().unwrap(), p["y"].as_i64().unwrap()))
}

#[test]
fn boot_start() {
    check("g_boot.json", 150, |name, a| match name {
        "bootStart" => {
            let (region, loc) = (a[1].as_str().unwrap(), a[2].as_str().unwrap());
            let rows = a[3].as_array().unwrap();
            let index: Vec<&str> = a[4].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect();
            let default_on = a[5] == json!(true);
            let by_name = |r: &str, l: &str| (default_on && (r, l) == BAY_DEFAULT_START).then(|| "DEFAULT".to_string());
            if let Some(s) = by_name(region, loc) {
                return json!(s);
            }
            let Some(far) = far_start_of(a[0].as_str(), region, loc) else { return json!(false) };
            let places: Vec<FarPlace> = rows
                .iter()
                .map(|p| FarPlace {
                    map_id: p["mapId"].as_i64().unwrap(),
                    px: p["px"].as_i64().unwrap(),
                    py: p["py"].as_i64().unwrap(),
                    name: p["name"].as_str().unwrap().into(),
                    region: p["region"].as_u64().unwrap() as usize,
                })
                .collect();
            let at = far_pixel_of(far.id, &far.region, &far.loc, Some(&places), |_| pixel(&a[6]), |_| pixel(&a[7]));
            let bay: Vec<Place> = rows
                .iter()
                .filter(|p| dfo_terrain::in_bay(f(&p["px"]) as i32, f(&p["py"]) as i32))
                .map(|p| Place {
                    location_type: p["type"].as_f64(),
                    dungeon_type: p["dungeonType"].as_f64(),
                    px: f(&p["px"]),
                    py: f(&p["py"]),
                })
                .collect();
            let got = bay_guard_of(
                at,
                &bay,
                |k| index.contains(&k).then(|| format!("at {k}")),
                || by_name(BAY_DEFAULT_START.0, BAY_DEFAULT_START.1),
            );
            got.map_or(json!(false), Value::from)
        }
        other => panic!("no case {other}"),
    });
}
