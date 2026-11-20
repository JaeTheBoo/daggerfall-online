//! The middle ring and the far field (`dfo_terrain::midring`) against conformance/assets/midring.mjs: pixels' samples,
//! rings, a band, normals and far fields, hash for hash. Skips without ARENA2 or the fixture.

use dfo_assets::woods::WoodsFile;
use dfo_terrain::midring::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn climate(x: i32, y: i32) -> Option<u8> {
    ((x * 7 + y * 3) % 5 != 0).then(|| (220 + ((x + y) & 15)) as u8)
}

#[test]
fn the_mid_ring_matches_the_js() {
    let Some(arena2) = dfo_assets::arena2_path() else { return };
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/midring.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    let file = std::fs::read_dir(&arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("WOODS.WLD"))
        .unwrap();
    let bytes = std::fs::read(file.path()).unwrap();
    let woods = WoodsFile::new(&bytes).unwrap();

    let pixels: Vec<String> = [(207, 213), (110, 160), (-30, 100), (1100, -40)]
        .iter()
        .map(|&(px, py)| f32s(&mid_ring_pixel(&woods, px, py, MID_SUB)))
        .collect();
    assert_eq!(json!(pixels), want["pixels"]);

    let rings: Vec<Value> = [(207, 213, 14, 8), (500, 250, 2, 4), (995, 10, 3, 8)]
        .iter()
        .map(|&(bx, by, radius, sub)| {
            let px = |x, y| mid_ring_pixel(&woods, x, y, sub);
            let h = build_mid_ring(bx, by, radius, sub, None, px);
            let side = mid_ring_side(radius, sub);
            let band = build_mid_ring(bx, by, radius, sub, Some((1, 2 * radius + 1)), px);
            let mut n = vec![0f32; side * side * 3];
            mid_ring_normals(&h, side, sub, &mut n, 0, side);
            json!({ "side": side, "heights": f32s(&h), "band": f32s(&band), "normals": f32s(&n) })
        })
        .collect();
    assert_eq!(json!(rings), want["rings"]);

    let mut fields = Vec::new();
    for (cx, cy, radius) in [(25, 26, 4), (0, 0, 3), (124, 62, 2)] {
        for with in [false, true] {
            let c: &dyn Fn(i32, i32) -> Option<u8> = &climate;
            let f = build_far_field(cx, cy, radius, None, |x, y| {
                far_field_cell(&woods, x, y, FAR_CELL, 3, with.then_some(c))
            });
            fields.push(json!([fnv(&f.high), fnv(&f.low), fnv(&f.clim), f32s(&f.ground)]));
        }
    }
    assert_eq!(json!(fields), want["fields"]);
}

#[test]
fn a_band_is_its_rows_of_the_whole() {
    let flat = |_: i32, _: i32| (0..81).map(|v| v as f32).collect::<Vec<f32>>();
    let whole = build_mid_ring(0, 0, 2, 8, None, flat);
    let band = build_mid_ring(0, 0, 2, 8, Some((3, 5)), flat);
    let side = mid_ring_side(2, 8);
    assert_eq!(band.len(), mid_ring_band_rows(3, 5, 2, 8) * side);
    assert_eq!(&whole[3 * 8 * side..], &band[..]);
}
