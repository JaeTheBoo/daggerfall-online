//! The carrack's pictures and the port ships' liveries (`dfo_scene::ships::{carrack_art, ship_livery_art}`) against
//! src/world/ships/carrackArt.js and shipLiveryArt.js (conformance/portb-scene/ships.mjs). Skips without the fixture.

mod sdcommon;

use dfo_scene::naval::sail_cloth::{sail_cloth_of, Rgba};
use dfo_scene::sd::pixel_kit::Img;
use dfo_scene::ships::carrack_art::{carrack_art, carrack_glow};
use dfo_scene::ships::ship_livery_art::{livery_art_of, Livery};
use sdcommon::{eq, first_diff, fnv};
use serde_json::{json, Value};
use std::path::PathBuf;

fn pic(p: Option<&Img>) -> Value {
    p.map_or(Value::Null, |p| json!([p.width, p.height, fnv(&p.colors)]))
}
fn same(what: &str, got: &Value, want: &Value) {
    assert!(eq(got, want), "{what}: {}", first_diff(String::new(), got, want).unwrap_or_default());
}

#[test]
fn the_pictures_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-scene/ships.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("no fixture portb-scene/ships.json: run `node conformance/portb-scene.fixture.mjs`; skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let art: Vec<Value> = carrack_art().iter().map(|(r, p)| json!([r, p.width, p.height, fnv(&p.colors)])).collect();
    same("carrack", &json!(art), &fx["carrack"]);
    let glow: Vec<Value> = [0, 6, 21, 106, 121].iter().map(|&r| json!([r, pic(carrack_glow(r).as_ref())])).collect();
    same("glow", &json!(glow), &fx["carrackGlow"]);
    let emblem = Rgba {
        width: 8,
        height: 8,
        data: fx["emblem"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect(),
    };
    let liveries: Vec<Livery> = fx["liveries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| Livery {
            strake: l["strake"].as_i64().unwrap(),
            accent: l["accent"].as_i64().unwrap(),
            sail: l["sail"].as_i64().unwrap(),
            cloth: l["cloth"]
                .as_object()
                .and_then(|c| sail_cloth_of(c["pattern"].as_str(), c["second"].as_i64(), c["arms"].as_bool().unwrap())),
        })
        .collect();
    for case in fx["cases"].as_array().unwrap() {
        let (archive, i, only) =
            (case[0].as_u64().unwrap() as u32, case[1].as_u64().unwrap() as usize, case[2].as_bool().unwrap());
        let got: Vec<Value> = livery_art_of(archive, Some(&liveries[i]), Some(&emblem), only)
            .iter()
            .map(|x| json!([x.record, pic(Some(&x.picture)), pic(x.glow.as_ref()), x.night]))
            .collect();
        same(&format!("livery {archive} {i} {only}"), &json!(got), &case[3]);
    }
}
