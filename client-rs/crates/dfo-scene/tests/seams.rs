//! The seam rules against the JS's patchSeams (conformance/assets/seams.mjs): each ruled model's corners, patched,
//! hash for hash, and how many moved. Skips without ARENA2 or the fixture.

use dfo_assets::arch3d::Arch3dFile;
use dfo_scene::build::read_arena2;
use dfo_scene::seams::{patch_seams, seam_rules};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

#[test]
fn seams_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/seams.json");
    let (Ok(text), Some(dir)) = (std::fs::read_to_string(p), dfo_assets::arena2_path()) else {
        eprintln!("seams: no fixture or ARENA2, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let bytes = read_arena2(&dir, "ARCH3D.BSA").expect("ARCH3D.BSA");
    let mut arch = Arch3dFile::new(&bytes).expect("ARCH3D loads");
    let mut done = 0;
    for i in 0..arch.count() {
        let id = arch.record_id(i);
        let Ok(raw) = arch.mesh(i) else { continue };
        if seam_rules(id).is_none() {
            continue;
        }
        let mut m = raw.clone();
        patch_seams(id, &mut m);
        let pts = |m: &dfo_assets::arch3d::Mesh| -> Vec<[f32; 3]> {
            m.sub_meshes.iter().flat_map(|s| &s.planes).flat_map(|pl| &pl.points).map(|q| [q.x, q.y, q.z]).collect()
        };
        let (a, b) = (pts(&raw), pts(&m));
        let moved = a.iter().zip(&b).filter(|(x, y)| x != y).count();
        let xyz: Vec<u8> = b.iter().flatten().flat_map(|v| v.to_le_bytes()).collect();
        let got = json!({ "points": b.len(), "moved": moved, "xyz": fnv(&xyz) });
        assert_eq!(got, fx["models"][id.to_string()], "{id}");
        done += 1;
    }
    assert_eq!(done, fx["models"].as_object().unwrap().len());
    assert!(done >= 30, "only {done} ruled models read");
}
