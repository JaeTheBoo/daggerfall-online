//! The merchant yards' pictures and models against the JS (conformance/assets/merchantyards.mjs): every picture's
//! RGBA and every yard's buffers, sub-meshes and sight marks, hash for hash. Skips without the fixture.

use dfo_scene::merchant::{art, kit::YardModel, models};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn bytes<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| f(x)).collect::<Vec<u8>>())
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/merchantyards.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn model(m: &YardModel) -> Value {
    let g = &m.mesh;
    json!({
        "vertexCount": g.positions.len() / 3,
        "positions": bytes(&g.positions, f32::to_le_bytes),
        "normals": bytes(&g.normals, f32::to_le_bytes),
        "uvs": bytes(&g.uvs, f32::to_le_bytes),
        "indices": bytes(&g.indices, u32::to_le_bytes),
        "sight": fnv(&m.sight),
        "subMeshes": g.draws.iter().map(|d| json!([d.archive, d.record, d.start_index, d.index_count / 3])).collect::<Vec<_>>(),
    })
}

#[test]
fn the_yards_art_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("merchantyards: no fixture, skipped");
        return;
    };
    let got: Vec<Value> = art::yard_art().iter().map(|(r, p)| json!([r, p.width, p.height, fnv(&p.rgba)])).collect();
    let want = fx["art"].as_array().expect("art");
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert_eq!(g, w, "picture {}", w[0]);
    }
}

#[test]
fn the_yards_models_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("merchantyards: no fixture, skipped");
        return;
    };
    for kind in ["stable", "transport", "carpenter"] {
        assert_eq!(model(&models::build_yard_model(kind)), fx["models"][kind], "{kind}");
        assert_eq!(json!(bytes(&models::sign_box_of(kind), f64::to_le_bytes)), fx["signBoxes"][kind], "{kind} sign");
    }
    assert_eq!(json!(bytes(&models::bench_box_of(), f64::to_le_bytes)), fx["bench"]);
}
