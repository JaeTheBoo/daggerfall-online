//! A harbour town's keep against the JS: conformance/fixtures/sysb/naval_keep.json.

mod common;

use common::{check, f};
use dfo_sysb::naval::harbour_keep::*;
use serde_json::{json, Value};

fn walls(v: &Value) -> CapitalWalls {
    CapitalWalls {
        x0: f(&v["x0"]),
        x1: f(&v["x1"]),
        z0: f(&v["z0"]),
        z1: f(&v["z1"]),
        band: f(&v["band"]),
        open_south: v["open"].as_str() == Some("S"),
    }
}

#[test]
fn naval_keep_matches_js() {
    check("naval_keep.json", 130, |name, a| match name {
        "inCapitalWalls" => json!(in_capital_walls(&walls(&a[1]), f(&a[2]), f(&a[3]))),
        "townKeepField" => {
            let line: Vec<[f64; 2]> = a[0].as_array().unwrap().iter().map(|p| [f(&p[0]), f(&p[1])]).collect();
            let k = town_keep_field(&line, f(&a[1]), f(&a[2]));
            let (mut ones, mut hash) = (0u32, 0u32);
            for (i, _) in k.cells.iter().enumerate().filter(|(_, c)| **c == 1) {
                ones += 1;
                hash = hash.wrapping_mul(31).wrapping_add(i as u32);
            }
            json!([k.w, k.h, ones, hash])
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn town_kept_reads_the_field_off_the_corner() {
    let k = town_keep_field(&[[0.0, 0.0], [100.0, 0.0], [100.0, 80.0], [0.0, 80.0]], 1.0, 1.0);
    // Past the Bay: a footprint far out in the world's metres.
    let (mx, mz) = (3.0e6, -1.2e6);
    assert!(town_kept(&k, mx, mz, mx + 50.0, mz + 40.0));
    assert!(town_kept(&k, mx, mz, mx - 6.0, mz + 40.0));
    assert!(!town_kept(&k, mx, mz, mx - 20.0, mz + 40.0));
    assert!(!town_kept(&k, mx, mz, mx - 1.0e4, mz));
    assert!(!town_kept(&k, mx, mz, f64::NAN, mz));
}
