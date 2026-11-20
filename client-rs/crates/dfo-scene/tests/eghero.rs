//! The Elite Gates' hero fragments (`dfo_scene::elite::hero`) against the JS's (conformance/assets/eghero.mjs): each
//! repo bake's packed model and its collider laid at an origin. Without the fixture it skips.

use std::path::PathBuf;

use dfo_scene::elite::hero::{hero_frag_collider, hero_frag_model, HeroFragMesh};
use serde_json::{json, Value};

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn bytes<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> Vec<u8> {
    v.iter().flat_map(|&x| f(x)).collect()
}

#[test]
fn hero_frags_match_the_js() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let Ok(text) = std::fs::read_to_string(root.join("../../conformance/fixtures/assets/eghero.json")) else {
        eprintln!("eghero: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let dir = root.join("../../../src/assets/egfrags");
    for want in fx.as_array().unwrap() {
        let id = want["id"].as_str().unwrap();
        let mesh = HeroFragMesh::load(&dir, id).expect("the repo's bake");
        let m = hero_frag_model(&mesh);
        let subs: Vec<Value> =
            m.draws.iter().map(|d| json!([d.archive, d.record, d.start_index, d.index_count / 3])).collect();
        let got = json!({
            "id": id,
            "positions": fnv(&bytes(&m.positions, f32::to_le_bytes)),
            "normals": fnv(&bytes(&m.normals, f32::to_le_bytes)),
            "uvs": fnv(&bytes(&m.uvs, f32::to_le_bytes)),
            "indices": fnv(&bytes(&m.indices, u32::to_le_bytes)),
            "subMeshes": subs,
            "collider": fnv(&bytes(&hero_frag_collider(&mesh, [1.5, -2.0, 3.25]), f32::to_le_bytes)),
        });
        assert_eq!(&got, want, "{id}");
    }
}
