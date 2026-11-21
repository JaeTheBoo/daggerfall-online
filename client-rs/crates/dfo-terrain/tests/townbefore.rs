//! A town's ground and blend before the edge band (dfo_terrain::town_before) against src/world/terrain/townBlendBefore.js
//! (conformance/assets/townbefore.mjs) over the same made inputs. Skips without the fixture.

use dfo_terrain::town_before::{blend_shaped_before, town_ground_mask_before};
use serde_json::{json, Value};
use std::path::PathBuf;

const H: usize = 129;
const D: usize = 128;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn inputs(k: usize) -> (Vec<u8>, Vec<f32>) {
    let (mut shape, mut ground) = (vec![0u8; D * D], vec![0f32; H * H]);
    for y in 0..D {
        for x in 0..D {
            if x >= 6 + k * 20 && x < 70 + k * 20 && (30..90).contains(&y) {
                shape[x + y * D] = (1 + (x * 7 + y * 13) % (40 + k)) as u8;
            }
        }
    }
    for x in 0..H {
        for y in 0..H {
            ground[y + x * H] = (x as f64 / 1600.0 + ((x * 31 + y * 17) % 100) as f64 / 40000.0) as f32;
        }
    }
    (shape, ground)
}

#[test]
fn town_before_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/townbefore.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("no fixture townbefore.json; skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    for k in 0..3 {
        let (shape, ground) = inputs(k);
        let mut samples: Vec<f32> =
            ground.iter().enumerate().map(|(i, &v)| (v as f64 * 1.02 + (i % 7) as f64 / 9000.0) as f32).collect();
        let mask = town_ground_mask_before(&shape, &ground, H);
        let height = blend_shaped_before(&mut samples, &shape, &ground, H);
        let bytes: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
        let want = &fx[k];
        assert!(want["wet"].as_u64().unwrap() > 0, "the made ground holds no sea");
        assert_eq!(json!(fnv(&mask)), want["mask"], "mask {k}");
        assert_eq!(json!(fnv(&bytes)), want["samples"], "samples {k}");
        assert_eq!(height.map(|h| h as f64), want["height"].as_f64(), "height {k}");
    }
}
