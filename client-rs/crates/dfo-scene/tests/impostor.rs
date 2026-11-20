//! The Imperial City's far silhouette against the JS's (conformance/assets/impostor.mjs): the whole set of landmark
//! quads, every slice's streets' masses and every slice's landmark mesh, hash for hash. Skips without the fixture.

use dfo_scene::impostor::{imperial_landmark_mesh, impostor_quads, impostor_slice_at, Quad};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn quads(qs: &[Quad]) -> Value {
    let mut b = Vec::new();
    for q in qs {
        let flags = [q.s as f64, q.sea as u8 as f64, q.ground as u8 as f64];
        let c = q.c.map(f64::from);
        for x in q.v.iter().flatten().chain(&q.n).chain(&q.mid).chain(&flags).chain(&c) {
            b.extend((*x as f32).to_le_bytes());
        }
    }
    json!([qs.len(), fnv(&b)])
}

#[test]
fn the_silhouette_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/impostor.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("impostor: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(quads(&impostor_quads(None)), fx["whole"], "whole");
    let at: Vec<i32> = [[0.0, 0.0], [-1e5, 0.0], [5000.0, -3000.0], [-20479.0, 20479.0], [20480.0, 0.0]]
        .iter()
        .map(|&[x, z]| impostor_slice_at(x, z))
        .collect();
    assert_eq!(json!(at), fx["sliceAt"]);
    let slices = fx["slices"].as_array().unwrap();
    assert_eq!(slices.len(), 625);
    for (s, want) in slices.iter().enumerate() {
        let s = s as i32;
        assert_eq!(quads(&impostor_quads(Some(s))), want["quads"], "slice {s} quads");
        let mesh = imperial_landmark_mesh(s).map(|m| {
            let bytes = |v: &[f32]| v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>();
            // the JS's index array is 16-bit while its vertices fit
            let (w, idx): (u32, Vec<u8>) = if m.positions.len() / 3 <= 65536 {
                (2, m.indices.iter().flat_map(|&i| (i as u16).to_le_bytes()).collect())
            } else {
                (4, m.indices.iter().flat_map(|i| i.to_le_bytes()).collect())
            };
            json!([
                m.positions.len() / 3,
                fnv(&bytes(&m.positions)),
                fnv(&bytes(&m.normals)),
                fnv(&m.colors),
                w,
                fnv(&idx)
            ])
        });
        assert_eq!(mesh.unwrap_or(Value::Null), want["mesh"], "slice {s} mesh");
    }
}
