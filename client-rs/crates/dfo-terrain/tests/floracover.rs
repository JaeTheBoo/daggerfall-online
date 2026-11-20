//! The woods past the streamed grid against the JS's (conformance/assets/floracover.mjs): the forest field, the middle
//! ring's flora and cover, the near law's trees, the canopy, and a Bay pixel's band trees. Skips without the fixture
//! (and the band trees without ARENA2).

use dfo_assets::woods::WoodsFile;
use dfo_terrain::floracover::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn le<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| f(x)).collect::<Vec<u8>>())
}
const PIXELS: [[i32; 2]; 5] = [[100, 200], [640, 330], [1200, 300], [-50, -40], [400, 900]];
/// floracover.mjs `heightsOf`.
fn heights_of(px: i32, py: i32) -> Vec<f64> {
    let mut h = Vec::new();
    for j in 0..9i32 {
        for i in 0..9i32 {
            let base = ((i * 37 + j * 91 + px * 3 + py * 7) % 61) as f64 * 7.3;
            h.push(base + if i > 6 { 900.0 * (i - 6) as f64 } else { 0.0 });
        }
    }
    h
}
fn specs() -> Vec<FloraSpec> {
    let mut out = Vec::new();
    for a in [500, 503, 504, 510, 302] {
        for desert in [false, true] {
            for forests in [false, true] {
                out.push(flora_spec(a, desert, forests));
            }
        }
    }
    out
}

#[test]
fn flora_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/floracover.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("floracover: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let sp = specs();
    let got: Vec<Value> = sp.iter().map(|s| json!([s.forests, s.desert, s.tree_share.to_string()])).collect();
    assert_eq!(fx["specs"], json!(got));
    let mut field = Vec::new();
    for [px, py] in PIXELS {
        for k in 0..40 {
            let (tx, tz) = (px as f64 * 128.0 + k as f64 * 9.5, -(py as f64) * 128.0 + k as f64 * 3.25);
            field.extend([forest_cover(tx, tz), forest_at(tx, tz)]);
        }
    }
    assert_eq!(fx["field"], le(&field, f64::to_le_bytes));
    for [px, py] in PIXELS {
        let key = format!("{px},{py}");
        assert_eq!(
            fx["ring"][&key],
            le(&mid_ring_flora_pixel(&heights_of(px, py), px, py, 8), u32::to_le_bytes),
            "{key}"
        );
        assert_eq!(fx["cover"][&key], fnv(&mid_ring_cover_pixel(px, py, 8)), "{key}");
    }
    let mut trees = Vec::new();
    for s in &sp {
        for wood in [0.0, 0.3, 1.0] {
            for [d, g, st] in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.25, 0.5, 0.25]] {
                for byte in [20.0, 128.0, 200.0] {
                    trees.push(trees_per_tile(wood, d, g, st, s, byte));
                }
            }
        }
    }
    trees.extend(sp.iter().map(|s| expected_trees(s, 90.0)));
    assert_eq!(fx["trees"], le(&trees, f64::to_le_bytes));
    let mut canopy = Vec::new();
    for t in [0.0, 0.01, 0.2, 0.5, 2.0] {
        for c in [3.0, 6.5, 11.0] {
            canopy.push(canopy_cover(t, c));
        }
    }
    assert_eq!(fx["canopy"], le(&canopy, f64::to_le_bytes));
    let mut stands = String::new();
    for ny in [0.5, 0.6427, 0.643, 0.9] {
        for h in [39.9, 40.0, 300.0] {
            stands.push(if stands_trees(ny, h) { '1' } else { '0' });
        }
    }
    assert_eq!(fx["stands"], stands);
    let packs: Vec<u8> = [0.0, 0.15, 0.4, 0.5123, 0.85, 1.0].into_iter().map(pack_cover).collect();
    assert_eq!(fx["packs"], json!(packs));
    let unpack: Vec<f64> = (0..256).step_by(15).map(|b| unpack_cover(b as u8)).collect();
    assert_eq!(fx["unpack"], le(&unpack, f64::to_le_bytes));
    assert_eq!(band_tree_art(504, 13), [504, 13]);
    assert_eq!(band_tree_art(504, 503 * 256 + 28), [503, 28]);

    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("floracover: no ARENA2, band trees skipped");
        return;
    };
    let hit = std::fs::read_dir(&arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("WOODS.WLD"))
        .expect("ARENA2 has WOODS.WLD");
    let bytes = std::fs::read(hit.path()).unwrap();
    let woods = WoodsFile::new(&bytes).unwrap();
    for (px, py, archive, ct) in [(200, 200, 504, 1), (650, 300, 500, 1), (450, 150, 503, 0), (800, 120, 510, 1)] {
        let key = format!("{px},{py},{archive},{ct}");
        assert_eq!(fx["band"][&key], le(&band_trees_pixel(&woods, px, py, archive, ct), f32::to_le_bytes), "{key}");
    }
}
