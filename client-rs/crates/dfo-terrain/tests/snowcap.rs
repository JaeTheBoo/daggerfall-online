//! The perennial snowline against the JS's (conformance/assets/snowcap.mjs): the same corners with the same land
//! handed in, and the laws over heights, faces and days, hash for hash. Skips without the fixture.

use dfo_terrain::snowcap::*;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn stub_climate(px: i32, py: i32) -> i32 {
    223 + ((px * 7 + py * 3) & 15) % 10
}

/// A pixel's land as the JS read it: its row's climate, its zone and Red Mountain's lift.
type LandAt = (Option<i32>, Option<(String, i32)>, f64);
struct Land(HashMap<(i32, i32), LandAt>);
impl CapLand for Land {
    fn row_climate(&self, px: i32, py: i32) -> Option<i32> {
        self.0.get(&(px, py)).and_then(|l| l.0)
    }
    fn zone(&self, px: i32, py: i32) -> Option<(&str, i32)> {
        self.0.get(&(px, py)).and_then(|l| l.1.as_ref().map(|(k, c)| (k.as_str(), *c)))
    }
    fn red_mountain_lift(&self, px: i32, py: i32) -> f64 {
        self.0.get(&(px, py)).map_or(0.0, |l| l.2)
    }
}

#[test]
fn the_snowline_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/snowcap.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("snowcap: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let mut land = HashMap::new();
    for (k, v) in fx["land"].as_object().unwrap() {
        let (x, y) = k.split_once(',').unwrap();
        let zone = v["zone"].as_array().map(|z| (z[0].as_str().unwrap().to_string(), z[1].as_i64().unwrap() as i32));
        let lift = f64::from_bits(u64::from_str_radix(v["lift"].as_str().unwrap(), 16).unwrap());
        land.insert((x.parse().unwrap(), y.parse().unwrap()), (v["row"].as_i64().map(|r| r as i32), zone, lift));
    }
    let land = Land(land);
    let red = [fx["red"][0].as_i64().unwrap() as i32, fx["red"][1].as_i64().unwrap() as i32];
    let mut corners = Vec::new();
    for y in (-1500..=1500).step_by(89) {
        for x in (-1500..=2500).step_by(97) {
            corners.push((x, y));
        }
    }
    for y in (0..500).step_by(37) {
        for x in (0..1000).step_by(71) {
            corners.push((x, y));
        }
    }
    for dy in (-12..=12).step_by(3) {
        for dx in (-12..=12).step_by(3) {
            corners.push((red[0] + dx, red[1] + dy));
        }
    }
    let (mut lines, mut ash) = (Vec::new(), Vec::new());
    for &(cx, cy) in &corners {
        lines.push(cap_line_at(cx, cy, &stub_climate, &land));
        lines.push(cap_line_of_pixel(cx, cy, &stub_climate, &land));
        ash.push(ash_share_at(cx, cy, &land));
    }
    assert_eq!(json!(lines.len()), fx["count"]);
    assert_eq!(json!(f64s(&ash)), fx["ash"], "ash");
    assert_eq!(json!(f64s(&lines)), fx["lines"], "lines");
    let (mut laws, mut packs, mut white) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..40 {
        let fi = i as f64;
        let line = if i % 7 == 0 { CAP_NONE } else { 600.0 + fi * 61.3 };
        let (h, ny, day) = (300.0 + fi * 97.1, (i % 11) as f64 / 10.0, fi * 9.25);
        laws.extend([
            cap_cover(h, line),
            face_rock(h, ny, line),
            cap_share(h, ny, line),
            winterness(day),
            seasonal_line(line, day),
        ]);
        let mut p = [line - 100.0 + fi, line + fi * 3.0, line + 400.0];
        merge_cap_line(&mut p, line - 50.0);
        bare_line(&mut p, (i % 5) as f64 / 4.0, CAP_NONE);
        packs.extend(p);
        packs.extend(cap_snowline(line));
        let mut c = [(i * 6) as u8, (255 - i * 5) as u8, 128];
        whiten(&mut c, 0, (i % 9) as f64 / 8.0);
        white.extend(c);
    }
    assert_eq!(json!(f64s(&laws)), fx["laws"], "laws");
    assert_eq!(json!(f64s(&packs)), fx["packs"], "packs");
    assert_eq!(json!(fnv(&white)), fx["white"], "white");
}
