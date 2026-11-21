//! Matches conformance/portb-terrain/curves.mjs: roads and tracks past the Bay painted as curves on made-up ground, the
//! rivers' painter after them, then the heights under the paving smoothed, against the JS. Skips without the fixture
//! (`node conformance/run-all.mjs` writes it).
use std::path::PathBuf;

use dfo_terrain::location::LocationRect;
use dfo_terrain::roadcurves::paint_curved_paths;
use dfo_terrain::roads::{paint_roads, smooth_road_heights, PixelPaths, Place};
use serde_json::Value;

const D: usize = 128;
const TD: usize = 129;
const PX: i32 = 1400;
const PY: i32 = 300;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// The fixture's LCG.
fn rng(seed: u32) -> impl FnMut() -> u32 {
    let mut s = seed;
    move || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s
    }
}

fn ground(seed: u32) -> (Vec<u8>, Vec<f32>) {
    let mut r = rng(seed);
    let tile_data = (0..TD * TD)
        .map(|_| match r() % 100 {
            v if v < 3 => 0,
            v if v < 15 => 1,
            v if v < 90 => 2,
            _ => 3,
        })
        .collect();
    let samples = (0..TD * TD).map(|_| (f64::from(r() % 100000) / 1000.0) as f32).collect();
    (tile_data, samples)
}

fn ring(r: &LocationRect) -> Vec<u8> {
    let mut a = vec![0u8; D * D];
    for y in r.y_min..=r.y_max {
        for x in r.x_min..=r.x_max {
            if !(x == r.x_min || x == r.x_max || y == r.y_min || y == r.y_max) {
                continue;
            }
            let cx = if x == r.x_min {
                0
            } else if x == r.x_max {
                1
            } else {
                -1
            };
            let cy = if y == r.y_min {
                0
            } else if y == r.y_max {
                1
            } else {
                -1
            };
            a[y as usize * D + x as usize] = if cx < 0 || cy < 0 { 1 } else { (2 + cy * 2 + cx) as u8 };
        }
    }
    a
}

#[allow(clippy::type_complexity)]
fn cases() -> Vec<(&'static str, u32, [u8; 9], [u8; 9], Option<LocationRect>, bool)> {
    let rect = LocationRect { x_min: 40, x_max: 88, y_min: 40, y_max: 88 };
    let ns = [0, 8, 0, 0, 136, 0, 0, 128, 0];
    let ew = [0, 0, 0, 2, 34, 32, 0, 0, 0];
    vec![
        ("ns", 1, ns, [0; 9], None, false),
        ("ew", 2, ew, [0; 9], None, false),
        ("diag", 3, [1, 0, 0, 0, 17, 0, 0, 0, 16], [0; 9], None, false),
        ("bend", 4, [0, 8, 0, 0, 160, 2, 0, 0, 0], [0; 9], None, false),
        ("junction", 5, [0, 8, 0, 2, 168, 32, 0, 128, 0], [0; 9], None, false),
        ("track", 6, [0; 9], [0, 8, 0, 0, 72, 0, 4, 0, 0], None, false),
        ("both", 7, ew, ns, None, false),
        ("neighbours", 8, [0, 8, 0, 32, 0, 2, 0, 128, 0], [0; 9], None, false),
        ("rect", 9, ns, [0; 9], Some(rect), false),
        ("ring", 10, ew, [0; 9], Some(rect), true),
    ]
}

#[test]
fn matches_the_js_curves() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-terrain/curves.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("curves: no fixture, skipped (node conformance/run-all.mjs)");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let want = fx["cases"].as_array().unwrap();
    let cases = cases();
    assert_eq!(want.len(), cases.len());
    for ((name, seed, roads, tracks, rect, with_ring), w) in cases.iter().zip(want) {
        assert_eq!(w["name"], *name);
        let (mut tile_data, mut samples) = ground(*seed);
        let (mut tilemap, mut paths) = (vec![0u8; D * D], vec![0u8; D * D]);
        let ring = with_ring.then(|| ring(rect.as_ref().unwrap()));
        let place = rect.as_ref().map(|rect| Place { rect, ring: ring.as_deref() });
        let at = |is_road: bool, x: i32, y: i32| {
            let (dx, dy) = (x - PX, y - PY);
            let grid = if is_road { roads } else { tracks };
            if dx.abs() <= 1 && dy.abs() <= 1 {
                grid[((dy + 1) * 3 + dx + 1) as usize]
            } else {
                0
            }
        };
        let mut painted =
            paint_curved_paths(&mut tile_data, &mut tilemap, (PX, PY), roads[4], tracks[4], at, place, &mut paths);
        painted += paint_roads(&tile_data, &mut tilemap, &PixelPaths::default(), place, false, &mut paths);
        let smoothed = smooth_road_heights(&mut samples, &tilemap, place);
        let s: Vec<u8> = samples.iter().flat_map(|f| f.to_le_bytes()).collect();
        assert_eq!(painted as u64, w["painted"].as_u64().unwrap(), "{name}: painted");
        assert_eq!(smoothed as u64, w["smoothed"].as_u64().unwrap(), "{name}: smoothed");
        assert_eq!(fnv(&tilemap), w["tilemap"], "{name}: tilemap");
        assert_eq!(fnv(&tile_data), w["tileData"], "{name}: worn corners");
        assert_eq!(fnv(&paths), w["paths"], "{name}: paths");
        assert_eq!(fnv(&s), w["samples"], "{name}: heights");
    }
}
