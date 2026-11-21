//! A road's edge against the JS's (conformance/assets/roadedge.mjs): the wet table, the lattice hash, noise and wander,
//! and the blend over the same synthetic tilemaps, hash for hash. Skips without the fixture.

use dfo_terrain::roadedge::*;
use serde_json::Value;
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
fn bits(v: f64) -> String {
    format!("{:016x}", v.to_bits())
}
fn lcg(s: u32) -> u32 {
    s.wrapping_mul(1664525).wrapping_add(1013904223)
}

#[test]
fn the_road_edge_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roadedge.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: no fixture at {}", p.display());
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let wet = road_edge_wet();
    assert_eq!(fx["wet"], serde_json::json!([wet[0], wet[1]]));
    assert_eq!(fx["reach"], bits(ROAD_EDGE_REACH));

    let mut hashes = Vec::new();
    for s in 0..4 {
        for y in (-3..520).step_by(7) {
            for x in (-5..520).step_by(11) {
                hashes.push(road_edge_hash(x, y, 0x0d5 + s));
            }
        }
    }
    assert_eq!(fx["hashes"], f64s(&hashes));

    let (mut noise, mut wander) = (Vec::new(), Vec::new());
    let mut s = 99u32;
    for _ in 0..4000 {
        s = lcg(s);
        let x = (s >> 12) as f64 / 4096.0 - 0.5;
        s = lcg(s);
        let y = (s >> 12) as f64 / 4096.0 - 0.5;
        for n in [32, 128, 512] {
            noise.push(road_edge_noise(x, y, n, 0x0d5));
        }
        wander.push(road_edge_wander(x, y));
    }
    assert_eq!(fx["noise"], f64s(&noise));
    assert_eq!(fx["wander"], f64s(&wander));
    let near: Vec<f64> = (0..=200).map(|i| near_weight(i as f64 / 256.0)).collect();
    assert_eq!(fx["near"], f64s(&near));

    for (g, e) in fx["edges"].as_array().unwrap().iter().enumerate() {
        let b: Vec<u8> = e["bytes"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u8).collect();
        let at = |cx: i32, cy: i32| b[(cy.clamp(0, 127) * 128 + cx.clamp(0, 127)) as usize];
        let (mut flat, mut first) = (Vec::new(), Vec::new());
        let mut q = 1234 + g as u32;
        for i in 0..20000 {
            q = lcg(q);
            let x = (q >> 12) as f64 / 7680.0 - 0.25;
            q = lcg(q);
            let y = (q >> 12) as f64 / 7680.0 - 0.25;
            let r = road_edge_at(at, x, y);
            flat.extend([r.rho, r.draw.len() as f64]);
            for &(cx, cy, w) in &r.draw {
                flat.extend([cx as f64, cy as f64, w]);
            }
            let last = r.draw[r.draw.len() - 1];
            flat.extend(mirrored_local(last.0 as f64, last.1 as f64, x, y));
            if i < 40 && r.draw.len() > 1 {
                let draw: Vec<Value> = r.draw.iter().map(|d| serde_json::json!([d.0, d.1, bits(d.2)])).collect();
                first.push(serde_json::json!({ "x": bits(x), "y": bits(y), "rho": bits(r.rho), "draw": draw }));
            }
        }
        assert_eq!(e["first"], Value::Array(first), "grid {g}: the first blends");
        assert_eq!(e["hash"], f64s(&flat), "grid {g}");
    }
}
