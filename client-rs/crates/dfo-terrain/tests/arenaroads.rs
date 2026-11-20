//! The roads past the Bay's table (`dfo_terrain::arena_roads`) against conformance/assets/arenaroads.mjs over the same
//! made road table: the joins, their runs, the merged layer's bytes, its packing and its tiles.

use dfo_terrain::arena_roads::*;
use serde_json::{json, Value};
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

fn made_roads() -> Vec<u8> {
    let mut roads = vec![0u8; 1000 * 500];
    let mut put = |x: i32, y: i32| roads[(y * 1000 + x) as usize] = 1;
    for x in [40, 47, 52, 300, 640, 641, 995] {
        put(x, (x * 7) % 9);
    }
    for x in [10, 120, 125, 700] {
        put(x, 499 - (x * 3) % 8);
    }
    for y in [5, 200, 207, 450] {
        put((y * 5) % 10, y);
    }
    for y in [60, 61, 62, 300, 494] {
        put(999 - (y * 11) % 8, y);
    }
    roads
}
fn made_land(x: i32, y: i32) -> bool {
    !(y < -4 && x > 290 && x < 310)
}
const PROBES: [(i32, i32); 9] =
    [(-1, 3), (40, -3), (300, -2), (1003, 61), (5, 503), (-5, 200), (999, 61), (41, 0), (120, 505)];

#[test]
fn the_roads_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/arenaroads.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    let joins = arena_joins(&made_roads(), made_land);
    let got: Vec<Value> = joins
        .iter()
        .map(|j| {
            let run: Vec<Value> = j.run.iter().map(|&(x, y)| json!([x, y])).collect();
            json!({ "side": j.side.to_string(), "gate": [j.gate.0, j.gate.1], "meet": [j.meet.0, j.meet.1], "run": run })
        })
        .collect();
    assert_eq!(want["joins"], Value::Array(got));
    let runs: Vec<Value> = join_run_pixels(&joins).iter().map(|&(x, y)| json!([x, y])).collect();
    assert_eq!(want["runs"], Value::Array(runs));
    let mut layer = join_layer(&joins);
    let mut extra = ArenaLayer::default();
    extra.roads.set(beyond_key(-1, 3), 0x22);
    extra.roads.set(beyond_key(40, -3), 0x01);
    extra.tracks.set(beyond_key(-5, 200), 0x88);
    extra.tracks.set(beyond_key(40, -3), 0x10);
    merge_arena_roads(&mut layer, &extra);
    let bytes: Vec<u8> = PROBES
        .iter()
        .flat_map(|&(x, y)| {
            [
                layer.byte(PathKind::Roads, x, y),
                layer.byte(PathKind::Tracks, x, y),
                layer.byte(PathKind::Join, x, y),
                layer.corners(PathKind::Roads, x, y),
                layer.touches(x, y) as u8,
            ]
        })
        .collect();
    assert_eq!(want["bytes"], fnv(&bytes));
    let p = pack_arena_roads(&layer);
    assert_eq!(want["keys"], f64s(&p.keys));
    assert_eq!(want["roads"], fnv(&p.roads));
    assert_eq!(want["tracks"], fnv(&p.tracks));
    assert_eq!(want["joinKeys"], f64s(&p.join_keys));
    assert_eq!(want["join"], fnv(&p.join));
    let b = pack_arena_roads(&unpack_arena_roads(&p));
    let back = f64s(&b.keys) + &fnv(&b.roads) + &fnv(&b.tracks) + &f64s(&b.join_keys) + &fnv(&b.join);
    assert_eq!(want["back"], back);
    let tiles = road_tiles(&layer);
    let mut keys: Vec<i64> = tiles.keys().copied().collect();
    keys.sort();
    assert_eq!(want["tiles"], json!(keys));
    assert_eq!(tiles.values().map(Vec::len).sum::<usize>(), p.keys.len());
    let (x, y) = beyond_pixel(beyond_key(-77, 12345));
    assert_eq!(want["pixel"], json!([x, y]));
}
