//! The ground's soft edges against the JS's (conformance/assets/groundedge.mjs): the kind table, its packed words,
//! groundEdgeAt, the wander and the coast's cut. Skips without the fixture.

use dfo_terrain::groundedge::*;
use serde_json::Value;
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
/// groundedge.mjs `points`.
fn points() -> Vec<[f64; 2]> {
    let mut p = Vec::new();
    for i in 0..23 {
        for j in 0..23 {
            p.push([i as f64 * 5.71 + 0.013, j as f64 * 5.83 + 0.007]);
        }
    }
    p.extend([[0.0, 0.0], [128.0, 128.0], [64.5, 0.5], [127.999, 3.25]]);
    p
}
fn clipped(cx: i32, cy: i32) -> bool {
    (cx * 7 + cy * 13) % 11 < 6 || (cx > 90 && cy < 30)
}

#[test]
fn ground_edges_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/groundedge.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("groundedge: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    assert_eq!(fx["reach"], GROUND_EDGE_REACH.to_string());
    assert_eq!(fx["cutWander"], COAST_CUT_WANDER.to_string());
    let table = ground_kind_table();
    assert_eq!(fx["table"], le(table, u16::to_le_bytes));
    assert_eq!(fx["packed"], le(&pack_ground_kinds(table), u32::to_le_bytes));
    let pts = points();
    let mut edge = Vec::new();
    for b in 0..=255u8 {
        for &[x, y] in &pts[..60] {
            match ground_edge_at(b, x, y) {
                Some((a, k, s)) => edge.extend([a as f64, k as f64, s]),
                None => edge.extend([-1.0; 3]),
            }
        }
    }
    assert_eq!(fx["edge"], le(&edge, f64::to_le_bytes));
    let wander: Vec<f64> = pts.iter().map(|&[x, y]| ground_edge_wander(x, y)).collect();
    assert_eq!(fx["wander"], le(&wander, f64::to_le_bytes));
    let mut cut = Vec::new();
    for &[x, y] in &pts {
        let (c, from) = coast_cut_at(clipped, x, y);
        let [fx0, fy0] = from.unwrap_or([-9999, -9999]);
        cut.extend([c as i32, fx0, fy0]);
    }
    assert_eq!(fx["cut"], le(&cut, i32::to_le_bytes));
}
