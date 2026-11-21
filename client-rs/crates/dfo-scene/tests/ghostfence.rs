//! The Ghostfence's models and pictures against the JS's (conformance/assets/ghostfence.mjs): each model's vertex and
//! index buffers and sub-meshes, and each picture's pixels, hash for hash. Skips without the fixture.

use dfo_scene::ghostfence::model::{
    ghostfence_pictures, ghostgate_model, ghostgate_solid, pylon_footing, pylon_model, pylon_solid, GfModel, Picture,
    GF_ORB, GF_STONE,
};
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

fn geo(g: &GfModel) -> Value {
    json!({
        "vertexCount": g.positions.len() / 3,
        "positions": le(&g.positions, f32::to_le_bytes),
        "normals": le(&g.normals, f32::to_le_bytes),
        "uvs": le(&g.uvs, f32::to_le_bytes),
        "indexCount": g.indices.len(),
        "indices": le(&g.indices, u32::to_le_bytes),
        "subMeshes": g.sub_meshes.iter()
            .map(|s| json!([s.texture_archive, s.texture_record, s.start_index, s.primitive_count]))
            .collect::<Vec<_>>(),
    })
}
fn pic(p: &Picture) -> Value {
    json!({ "width": p.width, "height": p.height, "data": fnv(&p.data) })
}

#[test]
fn the_fence_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/ghostfence.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("ghostfence: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(geo(&pylon_model()), fx["pylonModel"], "pylonModel");
    assert_eq!(geo(&pylon_solid()), fx["pylonSolid"], "pylonSolid");
    let footings: Vec<Value> = [0.0, 0.5, 4.0, 24.0]
        .iter()
        .map(|&d| {
            let (m, s) = pylon_footing(d);
            json!({ "depth": d, "model": geo(&m), "solid": geo(&s) })
        })
        .collect();
    for (got, want) in footings.iter().zip(fx["footings"].as_array().unwrap()) {
        assert_eq!(got["model"], want["model"], "footing {}", want["depth"]);
        assert_eq!(got["solid"], want["solid"], "footing {}", want["depth"]);
    }
    assert_eq!(geo(&ghostgate_model()), fx["ghostgateModel"], "ghostgateModel");
    assert_eq!(geo(&ghostgate_solid()), fx["ghostgateSolid"], "ghostgateSolid");
    let (stone, orb) = ghostfence_pictures();
    assert_eq!(pic(&stone), fx["pictures"]["stone"]);
    assert_eq!(pic(&orb), fx["pictures"]["orb"]);
}

#[test]
fn models_are_whole() {
    for g in [pylon_model(), pylon_solid(), ghostgate_model(), ghostgate_solid(), pylon_footing(2.0).0] {
        assert_eq!(g.indices.len() % 3, 0);
        let n = (g.positions.len() / 3) as u32;
        assert!(g.indices.iter().all(|&i| i < n));
        let tris: u32 = g.sub_meshes.iter().map(|s| s.primitive_count).sum();
        assert_eq!(tris as usize * 3, g.indices.len());
    }
    let recs: Vec<u32> = pylon_model().sub_meshes.iter().map(|s| s.texture_record).collect();
    assert_eq!(recs, [GF_STONE, GF_ORB]);
}
