//! The ketch's scene rules against the JS: conformance/fixtures/scenerules/scenes_ketch.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::ketch::*;
use serde_json::{json, Value};

fn pair(v: &Value) -> Option<[f64; 2]> {
    v.as_object().map(|o| [f(&o["x"]), f(&o["y"])])
}

#[test]
fn ketch_matches_js() {
    check("scenes_ketch.json", 150, |name, a| match name {
        "ketchPressSpot" => ketch_press_spot(a[0].as_str().unwrap(), Some(&a[1]).filter(|v| !v.is_null()))
            .map_or(Value::Null, |p| json!([num(p[0]), num(p[1])])),
        "ketchStationPixel" => {
            ketch_station_pixel(f(&a[0]), |_| None).map_or(Value::Null, |p| json!({ "x": num(p[0]), "y": num(p[1]) }))
        }
        "ketchStationNear" => json!(ketch_station_near(pair(&a[0]), f(&a[1]), f(&a[2]))),
        _ => panic!("unknown case {name}"),
    });
}
