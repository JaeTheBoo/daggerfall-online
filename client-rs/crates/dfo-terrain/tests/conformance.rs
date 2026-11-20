//! Matches conformance/assets/terrain.mjs: the JS's generatePixelTerrain (no location, roads or landforms) for pixels
//! inside the Bay and past each side of it. Skips without ARENA2 or the fixture (`node conformance/run-all.mjs`).
use std::path::PathBuf;

use dfo_assets::woods::WoodsFile;
use dfo_terrain::{build_grid, build_indices, build_pixel};

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn fnv_f32(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}

fn fnv_u32(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}

fn read_arena2(arena2: &std::path::Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

#[test]
fn matches_the_js_terrain_builder() {
    let Some(arena2) = dfo_assets::arena2_path() else {
        eprintln!("terrain: no ARENA2, skipped");
        return;
    };
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets/terrain.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("terrain: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let fx: serde_json::Value = serde_json::from_str(&text).unwrap();
    let bytes = read_arena2(&arena2, "WOODS.WLD");
    let woods = WoodsFile::new(&bytes).unwrap();

    let pixels = fx["pixels"].as_array().unwrap();
    assert!(pixels.len() >= 16);
    for want in pixels {
        let (px, py, stride) = (
            want["px"].as_i64().unwrap() as i32,
            want["py"].as_i64().unwrap() as i32,
            want["stride"].as_u64().unwrap() as usize,
        );
        let t = build_pixel(&woods, px, py).unwrap();
        let grid = build_grid(&woods, px, py, &t.samples, stride);
        let at = format!("pixel ({px}, {py}) stride {stride}");
        assert_eq!(fnv_f32(&t.samples), want["samples"], "{at}: samples");
        assert_eq!(fnv(&t.tilemap), want["tilemap"], "{at}: tilemap");
        assert_eq!(
            fnv(&t.tilemap_bytes),
            want["tilemapBytes"],
            "{at}: tilemap bytes"
        );
        assert_eq!(
            grid.positions.len() / 3,
            want["vertices"].as_u64().unwrap() as usize,
            "{at}: vertices"
        );
        assert_eq!(
            fnv_f32(&grid.positions),
            want["positions"],
            "{at}: positions"
        );
        assert_eq!(fnv_f32(&grid.normals), want["normals"], "{at}: normals");
    }
    for want in fx["indices"].as_array().unwrap() {
        let stride = want["stride"].as_u64().unwrap() as usize;
        let idx = build_indices(stride);
        assert_eq!(
            idx.len() as u64,
            want["count"].as_u64().unwrap(),
            "stride {stride}: index count"
        );
        assert_eq!(fnv_u32(&idx), want["hash"], "stride {stride}: indices");
    }
}
