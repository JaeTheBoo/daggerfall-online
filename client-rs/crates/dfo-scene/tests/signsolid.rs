//! What a body passes against the JS's (conformance/assets/signsolid.mjs): every ARCH3D shop sign's hung triangles and
//! the Great Graht-Oak's flats. Skips without the fixture or ARENA2.

use dfo_assets::arch3d::Arch3dFile;
use dfo_scene::build::read_arena2;
use dfo_scene::makers::capital_model;
use dfo_scene::mesh::{model_mesh, ModelMesh};
use dfo_scene::sign_solid::sight_marks_of;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn out(id: u32, m: &ModelMesh) -> Value {
    let tris = m.indices.len() / 3;
    match sight_marks_of(id, m) {
        Some(k) => json!({ "tris": tris, "passed": k.iter().map(|&b| b as u32).sum::<u32>(), "marks": fnv(&k) }),
        None => json!({ "tris": tris, "marks": null }),
    }
}

#[test]
fn sight_marks_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/signsolid.json");
    let (Ok(text), Some(arena2)) = (std::fs::read_to_string(p), dfo_assets::arena2_path()) else {
        eprintln!("signsolid: no fixture or ARENA2, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let bytes = read_arena2(&arena2, "ARCH3D.BSA").unwrap();
    let mut arch = Arch3dFile::new(&bytes).unwrap();
    let models = fx["models"].as_object().unwrap();
    let mut signs = 0;
    for id in 43690..=43800u32 {
        let Some(i) = arch.record_index(id) else {
            assert!(!models.contains_key(&id.to_string()), "{id}");
            continue;
        };
        let m = model_mesh(&arch.mesh(i).unwrap(), |_, _| (64.0, 64.0));
        assert_eq!(out(id, &m), models[&id.to_string()], "{id}");
        signs += 1;
    }
    assert!(signs >= 56, "{signs} signs");
    let oak = capital_model(910140).expect("the Graht-Oak").into_mesh();
    assert_eq!(out(910140, &oak), models["910140"], "910140");
}
