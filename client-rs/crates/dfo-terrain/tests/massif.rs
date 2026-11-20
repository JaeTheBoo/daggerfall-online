//! A range's relief against the JS's (conformance/assets/massif.mjs): the same sweep, hash for hash. Skips without
//! the fixture.

use dfo_terrain::massif::{massif_amp, massif_at, massif_shape, orient, signed};
use serde_json::{json, Value};
use std::path::PathBuf;

fn f64s(v: &[f64]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for b in v.iter().flat_map(|x| x.to_le_bytes()) {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

#[test]
fn the_massif_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/massif.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("massif: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let (mut at, mut shape, mut amp, mut frames) = (vec![], vec![], vec![], vec![]);
    for i in 0..24 {
        for j in 0..24 {
            let t = ((i * 24 + j) % 41) as f64 / 10.0 - 2.0;
            let (c2, s2) = ((1.0 - t * t) / (1.0 + t * t), (2.0 * t) / (1.0 + t * t));
            let (wx, wy) = (-90000.0 + i as f64 * 7919.3, -40000.0 + j as f64 * 5021.7);
            let grade = ((i + j) % 9) as f64 * 0.015;
            let e = ((i * 7 + j) % 13) as f64 * 140.0;
            at.push(massif_at(wx, wy, c2, s2, grade, e, &signed));
            shape.push(massif_shape(wx, wy, c2, s2, grade, &signed));
            amp.push(massif_amp(e));
            let (k0, w0, k1, w1) = orient(c2, s2);
            frames.extend([k0 as f64, w0, k1 as f64, w1]);
        }
    }
    assert_eq!(json!(at.len()), fx["count"]);
    assert_eq!(json!(f64s(&amp)), fx["amp"], "amp");
    assert_eq!(json!(f64s(&frames)), fx["orient"], "orient");
    assert_eq!(json!(f64s(&shape)), fx["shape"], "shape");
    assert_eq!(json!(f64s(&at)), fx["at"], "at");
}
