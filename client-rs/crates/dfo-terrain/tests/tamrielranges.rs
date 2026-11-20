//! Matches conformance/assets/tamrielranges.mjs: the ranges past the Bay against src/world/tamriel/tamrielRanges.js at
//! the made fit. Skips without the fixture (`node conformance/run-all.mjs` writes it).
use std::path::PathBuf;

use dfo_terrain::tamriel_land::Fit;
use dfo_terrain::tamriel_ranges::{range_ceiling, range_centre, range_swing, range_up, ridges, Ranges};
use serde_json::Value;

fn close(want: &Value, got: f64, what: &str) {
    let w = want.as_f64().unwrap_or_else(|| panic!("{what}: {want}"));
    assert!((w - got).abs() <= 1e-9 * w.abs().max(1.0), "{what}: want {w} got {got}");
}

#[test]
fn ranges_match_the_js() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/tamrielranges.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("no fixture {}, skipped", path.display());
        return;
    };
    let want: Value = serde_json::from_str(&text).unwrap();
    let stands = want["stands"].as_bool().unwrap();
    let ranges = Ranges::new(Some(Fit { ox: 46.0 * 15.5, oy: 52.0 * 15.5, ppu: 15.5 }), stands);
    close(&want["ceiling"], range_ceiling(), "ceiling");
    close(&want["up"], range_up(), "up");
    for (i, s) in want["samples"].as_array().unwrap().iter().enumerate() {
        let s: Vec<f64> = s.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let (gx, gy, h, px, py) = (s[0], s[1], s[2], s[3], s[4]);
        close(&want["ridges"][i], ridges(gx, gy), "ridges");
        close(&want["swing"][i][0], range_swing(h), "swing");
        close(&want["swing"][i][1], range_centre(h), "centre");
        close(&want["dist"][i], ranges.water_distance(px, py), "dist");
        close(&want["at"][i], ranges.range_at(gx, gy, h), "at");
        let near = ranges.shaper_near_water(px.floor() as i32, py.floor() as i32).unwrap();
        close(&want["shaped"][i], ranges.range_on(gx, gy, h, near), "shaped");
        close(&want["bound"][i], ranges.range_bound(h), "bound");
    }
}
