//! Falinesti's and Helstrom's landmarks against the JS's (conformance/assets/capitaltrees.mjs): each model as the model
//! door serves it, its vertex and index buffers and its sub-meshes, hash for hash. Skips without the fixture.

use dfo_scene::makers::capital_model;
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
        "indexCount": g.indices.len(),
        "indices": le(&g.indices, u32::to_le_bytes),
        "subMeshes": g.sub_meshes.iter()
            .map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count]))
            .collect::<Vec<_>>(),
    })
}

const IDS: [u32; 5] = [910140, 910160, 910161, 910162, 910163];

#[test]
fn falinesti_and_helstrom_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/capitaltrees.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("capitaltrees: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for id in IDS {
        let m = capital_model(id).unwrap_or_else(|| panic!("{id}: no native maker"));
        assert_eq!(geo(&m), fx["models"][id.to_string()], "{id}");
    }
}

#[test]
fn landmarks_are_whole() {
    for id in IDS {
        let m = capital_model(id).expect("native");
        assert_eq!(m.indices.len() % 3, 0);
        let n = (m.positions.len() / 3) as u32;
        assert!(m.indices.iter().all(|&i| i < n), "{id}");
        let tris: u32 = m.sub_meshes.iter().map(|s| s.primitive_count).sum();
        assert_eq!(tris as usize * 3, m.indices.len(), "{id}");
        assert!(m.positions.iter().all(|v| v.is_finite()), "{id}");
    }
}
