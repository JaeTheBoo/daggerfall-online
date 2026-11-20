//! The landmarks against the JS's maker (conformance/assets/landprops.mjs): every kind, variant and LOD, its vertex
//! buffers, submeshes and measures hash for hash. Skips without the fixture.

use dfo_scene::lands::mesh::{land_prop_mesh, LandMesh, LAND_KINDS, LAND_LODS, LAND_VARIANTS};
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
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn row(kind: &str, variant: u32, lod: usize, g: &LandMesh) -> Value {
    let parts: Vec<f64> = g.parts.iter().flat_map(|p| [p.x, p.z, p.r, p.h]).collect();
    json!({
        "kind": kind, "variant": variant, "lod": lod,
        "vertexCount": g.positions.len() / 3,
        "positions": f32s(&g.positions),
        "normals": f32s(&g.normals),
        "uvs": f32s(&g.uvs),
        "subs": g.subs,
        "measures": f64s(&[g.top, g.reach, g.stalk, g.foot]),
        "parts": f64s(&parts),
    })
}

#[test]
fn every_landmark_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/landprops.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("landprops: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(fx["kinds"], json!(LAND_KINDS));
    let want = fx["meshes"].as_array().expect("meshes");
    let mut at = 0;
    for (k, kind) in LAND_KINDS.iter().enumerate() {
        for variant in 0..LAND_VARIANTS[k] {
            for lod in 0..LAND_LODS as usize {
                let g = land_prop_mesh(k, variant, lod).expect("a listed kind");
                assert_eq!(row(kind, variant, lod, &g), want[at], "{kind} {variant} lod {lod}");
                at += 1;
            }
        }
    }
    assert_eq!(at, want.len());
}

#[test]
fn faces_are_whole_and_parts_stand() {
    for (k, _) in LAND_KINDS.iter().enumerate() {
        for variant in 0..LAND_VARIANTS[k] {
            for lod in 0..LAND_LODS as usize {
                let g = land_prop_mesh(k, variant, lod).unwrap();
                assert_eq!(g.positions.len() % 9, 0);
                assert_eq!(g.normals.len(), g.positions.len());
                assert_eq!(g.uvs.len() / 2, g.positions.len() / 3);
                let total: u32 = g.subs.iter().map(|s| s[1]).sum();
                assert_eq!(total as usize, g.positions.len() / 3);
                assert!(g.top > 0.0 && g.reach > 0.0);
                assert!(g.parts.iter().all(|p| p.h > 0.0));
            }
        }
    }
    assert!(land_prop_mesh(6, 0, 0).is_none());
    assert!(land_prop_mesh(5, 3, 0).is_none());
}
