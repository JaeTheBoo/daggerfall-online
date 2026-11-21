//! The lighthouse and the shipyard against the JS's builders (conformance/assets/portplaces.mjs): each model's buffers,
//! sub-meshes and sight marks, the guard, and the boxes the host presses, hash for hash. Skips without the fixture.

use dfo_scene::merchant::kit::YardModel;
use dfo_scene::port::art::{port_art, port_how};
use dfo_scene::port::{lighthouse as l, shipyard as s};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn u32s(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn model(b: &YardModel) -> Value {
    let m = &b.mesh;
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": u32s(&m.indices),
        "sight": fnv(&b.sight),
        "vertices": m.positions.len() / 3,
        "subMeshes": m.draws.iter().map(|s| json!([s.archive, s.record, s.start_index, s.index_count / 3])).collect::<Vec<_>>(),
    })
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/portplaces.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

#[test]
fn the_lighthouse_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("portplaces: no fixture, skipped");
        return;
    };
    assert_eq!(model(&l::build_lighthouse_model()), fx["lighthouse"]);
    assert_eq!(model(&l::build_lighthouse_fire()), fx["fire"]);
    let (p, i) = l::guard_band();
    assert_eq!(json!({ "positions": f32s(&p), "indices": u32s(&i) }), fx["guard"]);
    let mut boxes: Vec<f64> = [l::door_box(), l::hatch_box(), l::lantern_box(), l::STEP_BOX].concat();
    for p in [l::LAMP, l::KEEPER, l::FOOT, l::GALLERY, l::HATCH] {
        boxes.extend(p);
    }
    assert_eq!(Value::from(f64s(&boxes)), fx["lighthouseBoxes"]);
}

#[test]
fn the_shipyard_matches_the_js() {
    let Some(fx) = fixture() else { return };
    assert_eq!(model(&s::build_shipyard_model()), fx["shipyard"]);
    let boxes: Vec<f64> =
        [&s::ships_sign_box()[..], &s::hull_box(), &s::notices_box(), &s::crew_sign_box(), &s::hull_stations()]
            .concat();
    assert_eq!(Value::from(f64s(&boxes)), fx["shipyardBoxes"]);
}

#[test]
fn the_pictures_match_the_js() {
    let Some(fx) = fixture() else { return };
    for (k, (rec, img)) in port_art().iter().enumerate() {
        assert_eq!(json!([rec, img.width, img.height, fnv(&img.rgba)]), fx["art"][k], "record {rec}");
    }
    for row in fx["how"].as_array().unwrap() {
        let (c, g) = port_how(row[0].as_u64().unwrap() as u32);
        assert_eq!(json!([row[0], c, g]), *row);
    }
}
