//! The quay and the gangway against the JS's builders (conformance/assets/quay.mjs): each plan the JS lays is read
//! back and built here, hash for hash with its model, the collider's share too. Skips without the fixture.

use dfo_scene::makers::meshkit::Model;
use dfo_scene::port::quay::{build_gangway_model, build_quay_model, QuayPlan};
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

fn model(m: &Model, collider: Value) -> Value {
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": u32s(&m.indices),
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
        "collider": collider,
    })
}

#[test]
fn the_quays_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/quay.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("quay: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for (k, q) in fx["quays"].as_array().unwrap().iter().enumerate() {
        let plan: QuayPlan = serde_json::from_value(q["plan"].clone()).expect("a plan");
        let b = build_quay_model(&plan);
        assert_eq!(model(&b.model, json!([b.solid_vertices, b.solid_indices])), q["model"], "quay {k}");
    }
    assert_eq!(model(&build_gangway_model(), Value::Null), fx["gangway"]);
}
