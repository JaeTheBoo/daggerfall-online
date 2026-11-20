//! Shared by the conformance tests: find ARENA2 and the JS fixtures, read files case-insensitively, hash like the JS.
#![allow(dead_code)]
use std::path::PathBuf;

/// The fixture `fixtures/assets/<part>.json`, or `None` (test skips) when ARENA2 or the fixture is missing.
/// Write the fixtures with `node conformance/run-all.mjs`.
pub fn fixture(part: &str) -> Option<(PathBuf, serde_json::Value)> {
    let arena2 = dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets")
        .join(format!("{part}.json"));
    let text = std::fs::read_to_string(&p).ok()?;
    Some((arena2, serde_json::from_str(&text).expect("fixture is JSON")))
}

/// Reads an ARENA2 file by name, case-insensitively.
pub fn read_arena2(arena2: &std::path::Path, name: &str) -> Vec<u8> {
    let hit = std::fs::read_dir(arena2)
        .unwrap()
        .filter_map(|e| e.ok())
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .unwrap_or_else(|| panic!("ARENA2 has no {name}"));
    std::fs::read(hit.path()).unwrap()
}

/// 32-bit FNV-1a as an 8-digit hex string, the same as conformance/assets/_util.mjs.
pub fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
