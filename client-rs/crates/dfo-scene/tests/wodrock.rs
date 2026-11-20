//! World of Daggerfall's stretched pieces against the JS's re-map (conformance/assets/wodrock.mjs): each model under
//! each matrix, its arrays hash for hash or the same model back. Skips without the fixture or ARENA2.

use dfo_assets::arch3d::Arch3dFile;
use dfo_scene::build::read_arena2;
use dfo_scene::mesh::model_mesh;
use dfo_scene::wod::rock_uv::{piece_stretch, wod_rock_uvs};
use serde_json::{json, Value};
use std::path::PathBuf;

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

/// wodrock.mjs matrixOf: T * R * S, column-major, as a float32 matrix.
fn matrix_of(s: [f64; 3]) -> [f64; 16] {
    let m = [
        0.6 * s[0],
        0.0,
        -0.8 * s[0],
        0.0,
        0.0,
        s[1],
        0.0,
        0.0,
        0.8 * s[2],
        0.0,
        0.6 * s[2],
        0.0,
        12.5,
        -3.0,
        40.0,
        1.0,
    ];
    m.map(|v| v as f32 as f64)
}

#[test]
fn stretched_pieces_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/wodrock.json");
    let (Ok(text), Some(arena2)) = (std::fs::read_to_string(p), dfo_assets::arena2_path()) else {
        eprintln!("wodrock: no fixture or ARENA2, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let arch_bytes = read_arena2(&arena2, "ARCH3D.BSA").unwrap();
    let mut arch = Arch3dFile::new(&arch_bytes).unwrap();
    let cases = fx["cases"].as_array().unwrap();
    assert!(!cases.is_empty());
    for c in cases {
        let id = c["id"].as_u64().unwrap() as u32;
        let Some(i) = arch.record_index(id) else {
            assert_eq!(c["missing"], json!(true), "{id}");
            continue;
        };
        let cpu = model_mesh(&arch.mesh(i).unwrap(), |_, _| (64.0, 64.0));
        let s: Vec<f64> = c["scale"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let m = matrix_of([s[0], s[1], s[2]]);
        assert_eq!(json!(fnv(&piece_stretch(&m).to_le_bytes())), c["stretch"], "{id} {s:?} stretch");
        let got = match wod_rock_uvs(&cpu, &m, Some(id)) {
            None => json!("same"),
            Some(o) => json!({
                "vertexCount": o.positions.len() / 3,
                "positions": fnv(&bytes(&o.positions, f32::to_le_bytes)),
                "normals": fnv(&bytes(&o.normals, f32::to_le_bytes)),
                "uvs": fnv(&bytes(&o.uvs, f32::to_le_bytes)),
                "indices": fnv(&bytes(&o.indices, u32::to_le_bytes)),
            }),
        };
        assert_eq!(got, c["out"], "{id} {s:?}");
    }
}
