//! A POI material's pictures baked, against the JS (conformance/dfo-rulesn/d_poi.mjs).
mod common;

use common::{check, f};
use dfo_rulesn::poi_bakes::{bake_albedo, bake_emission, emits, Picture, PoiMaterial};
use serde_json::{json, Value};

fn list(v: &Value) -> Option<Vec<f64>> {
    v.as_array().map(|a| a.iter().map(f).collect())
}

fn out(r: Option<(usize, usize, Vec<u8>)>) -> Value {
    r.map_or(Value::Null, |(w, h, c)| json!([w, h, c]))
}

#[test]
fn poi_bakes_match_js() {
    check("d_poi.json", 150, |_, a| {
        let pic = a[0].as_object().map(|p| Picture {
            width: p["width"].as_u64().unwrap() as usize,
            height: p["height"].as_u64().unwrap() as usize,
            data: p["data"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect(),
        });
        let m = &a[1];
        let mat = PoiMaterial {
            color: list(&m["color"]),
            alpha: m["alpha"].as_str().map(String::from),
            cutoff: m["cutoff"].as_f64(),
            emissive: m["emissive"] == true,
            emissive_color: list(&m["emissiveColor"]),
        };
        let size = (a[2]["width"].as_u64().unwrap() as usize, a[2]["height"].as_u64().unwrap() as usize);
        let albedo = match bake_albedo(pic.as_ref(), &mat) {
            None => json!("throws"),
            r => out(r),
        };
        json!([albedo, emits(&mat), out(bake_emission(pic.as_ref(), &mat, size))])
    });
}
