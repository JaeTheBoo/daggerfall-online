//! The owner's chest against the JS's (conformance/assets/chest.mjs): the three classic chests and the Aurum coffer
//! shut and open, buffer for buffer. Skips without the fixture.

use dfo_scene::makers::chest::{model, AURUM_COFFER_OPEN, AURUM_COFFER_SHUT, CHEST_MODELS};
use dfo_scene::makers::meshkit::Model;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn le<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| f(x)).collect::<Vec<u8>>())
}
fn geo(g: &Model) -> Value {
    json!({
        "vertexCount": g.positions.len() / 3,
        "positions": le(&g.positions, f32::to_le_bytes),
        "normals": le(&g.normals, f32::to_le_bytes),
        "uvs": le(&g.uvs, f32::to_le_bytes),
        "indices": le(&g.indices, u32::to_le_bytes),
        "subMeshes": g.sub_meshes.iter()
            .map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count]))
            .collect::<Vec<_>>(),
    })
}

#[test]
fn chests_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/chest.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("chest: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for id in CHEST_MODELS.into_iter().chain([AURUM_COFFER_SHUT, AURUM_COFFER_OPEN]) {
        assert_eq!(geo(&model(id).expect("a chest")), fx["models"][id.to_string()], "{id}");
    }
    assert!(model(41810).is_none());
}

#[test]
fn the_open_coffer_differs_from_the_shut() {
    let (shut, open) = (model(AURUM_COFFER_SHUT).unwrap(), model(AURUM_COFFER_OPEN).unwrap());
    assert_eq!(shut.indices.len(), open.indices.len());
    assert_ne!(shut.positions, open.positions);
}
