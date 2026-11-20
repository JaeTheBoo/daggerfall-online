//! Bridges against the JS's builder (conformance/assets/bridges.mjs): each made-up crossing is read back and its bridge
//! built here, hash for hash with the mesh, its box and its openings. Skips without the fixture.

use dfo_scene::bridge::{build_bridge_mesh, openings, Bridge, Crossing};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn hash<T: Copy, const N: usize>(v: &[T], le: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| le(x)).collect::<Vec<u8>>())
}

#[test]
fn the_bridges_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/bridges.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("bridges: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for row in fx["bridges"].as_array().unwrap() {
        let c = &row["crossing"];
        let n = |k: &str| c[k].as_f64().unwrap();
        let b = Bridge::new(Crossing {
            road: c["kind"] == "road",
            x: n("x"),
            y: n("y"),
            ux: n("ux"),
            uy: n("uy"),
            sin: n("sin"),
            width: n("width"),
            level: n("level"),
        });
        let (m, bx) = build_bridge_mesh(&b, row["px"].as_f64().unwrap(), row["py"].as_f64().unwrap());
        assert_eq!(Value::from(hash(&openings(&b).concat(), f64::to_le_bytes)), row["openings"], "{c}");
        assert_eq!(Value::from(hash(&bx, f64::to_le_bytes)), row["box"], "{c}");
        let mesh = json!({
            "positions": hash(&m.positions, f32::to_le_bytes),
            "normals": hash(&m.normals, f32::to_le_bytes),
            "uvs": hash(&m.uvs, f32::to_le_bytes),
            "indices": hash(&m.indices, u32::to_le_bytes),
            "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
        });
        assert_eq!(mesh, row["mesh"], "{c}");
    }
}
