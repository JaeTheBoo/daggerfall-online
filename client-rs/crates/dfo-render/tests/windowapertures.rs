//! Matches conformance/assets/windowapertures.mjs: a mesh's apertures against src/render/windowApertures.js over made
//! meshes, record for record. Skips without the fixture (`node conformance/run-all.mjs` writes it).
use std::path::PathBuf;

use dfo_render::window_apertures::window_apertures_of;
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32h(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

#[test]
fn apertures_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/windowapertures.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("windowapertures: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let rows = fx.as_array().unwrap();
    let f = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap() as f32).collect::<Vec<f32>>();
    let mut checked = 0;
    for m in rows.iter().filter(|r| r.get("mesh").is_some()) {
        let mesh = &m["mesh"];
        let (pp, nn, uv) = (f(&mesh["P"]), f(&mesh["N"]), f(&mesh["UV"]));
        let idx: Vec<u32> = mesh["I"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect();
        for w in rows.iter().filter(|r| r.get("recs").is_some() && r["seed"] == m["seed"]) {
            let (start, count) = (w["start"].as_u64().unwrap() as usize, w["count"].as_u64().unwrap() as usize);
            let (recs, cells) = window_apertures_of(&pp, &nn, &uv, &idx, start, count);
            assert_eq!(w["recs"], recs.len(), "seed {} {start}+{count}", m["seed"]);
            assert_eq!(w["cells"], cells.len());
            assert_eq!(w["recsHash"], f32h(&recs));
            assert_eq!(w["cellsHash"], f32h(&cells));
            checked += 1;
        }
    }
    assert_eq!(checked, 9);
}
