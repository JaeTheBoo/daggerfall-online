//! The land as the road router prices it, against the JS's (conformance/assets/roadland.mjs): the grain on the Bay and
//! far past it, and the same synthetic region through landForRoutes, riverFords and landStep. Skips without the fixture.

use dfo_terrain::roadland::*;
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
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn lcg(s: u32) -> u32 {
    s.wrapping_mul(1664525).wrapping_add(1013904223)
}

struct Region {
    heights: Vec<f64>,
    water: Vec<u8>,
    keep: Vec<u8>,
    still: Vec<u8>,
    dir: Vec<u8>,
    width: Vec<f64>,
}

/// The part's region.
fn region(w: i32, h: i32) -> Region {
    let n = (w * h) as usize;
    let mut g = Region {
        heights: vec![0.0; n],
        water: vec![0; n],
        keep: vec![0; n],
        still: vec![0; n],
        dir: vec![0; n],
        width: vec![0.0; n],
    };
    let mut s = 31u32;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            s = lcg(s);
            g.heights[i] = (x % 97) as f64 + (s >> 26) as f64 + if y > 30 { 30.0 } else { 0.0 };
            if x % 41 == 7 || (x % 89 == 3 && x % 2 == 1) || (x % 89 >= 3 && x % 89 < 6 && y % 3 == 0) {
                g.water[i] = 1;
            }
            if x > 900 && y < 8 {
                g.water[i] = 2;
            }
            if x > 600 && x < 612 && y > 10 && y < 20 {
                g.water[i] = 1;
                g.still[i] = 1;
            }
            if (s >> 8).is_multiple_of(37) {
                g.keep[i] = 1;
            }
            if y % 13 == 5 {
                g.dir[i] = 1 + ((s >> 4) & 7) as u8;
                g.width[i] = ((s >> 12) % 300) as f64;
            }
        }
    }
    g
}

#[test]
fn road_land_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/roadland.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("skip: no fixture at {}", p.display());
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let mut grain = Vec::new();
    let mut y = -3000.0;
    while y < 3000.0 {
        let mut x = -3000.0;
        while x < 3000.0 {
            grain.push(land_grain(x, y));
            x += 41.25;
        }
        y += 37.5;
    }
    assert_eq!(fx["grain"], f64s(&grain), "grain");

    let (w, h) = (1000, 40);
    let g = region(w, h);
    let grain_of = |x: i32, y: i32| land_grain(x as f64, y as f64);
    let mut t =
        land_for_routes(&g.heights, &g.water, Some(&g.keep), w, h, VOYAGER_DIALS, Some(&grain_of), Some(&g.still));
    let d3 = VoyagerDials { smooth_r: 3, grade_cost: 0.1, ..VOYAGER_DIALS };
    let t3 = land_for_routes(&g.heights, &g.water, None, w, h, d3, None, None);
    assert_eq!(fx["fords"], json!(t.ford.iter().map(|&b| b as u32).sum::<u32>()));
    assert_eq!(fx["shores"], json!(t.shore.iter().map(|&b| b as u32).sum::<u32>()));
    assert_eq!(fx["height"], f32s(&t.height));
    assert_eq!(fx["shore"], fnv(&t.shore));
    assert_eq!(fx["ford"], fnv(&t.ford));
    assert_eq!(fx["grainGrid"], f32s(t.grain.as_ref().unwrap()));
    assert_eq!(fx["height3"], f32s(&t3.height));
    assert_eq!(fx["ford3"], fnv(&t3.ford));
    let fords = river_fords(&g.dir, &g.width);
    assert_eq!(fx["riverFords"], f32s(&fords));

    let (mut plain, mut rivered) = (Vec::new(), Vec::new());
    let delta = [(0, -1), (1, -1), (1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1)];
    let mut s = 5u32;
    for _ in 0..20000 {
        s = lcg(s);
        let cx = 1 + ((s >> 8) % (w as u32 - 2)) as i32;
        let cy = 1 + ((s >> 20) % (h as u32 - 2)) as i32;
        let (dx, dy) = delta[(s & 7) as usize];
        let len = if dx != 0 && dy != 0 { std::f64::consts::SQRT_2 } else { 1.0 };
        plain.push(land_step(&t, cx, cy, cx + dx, cy + dy, len));
        plain.push(land_step(&t3, cx, cy, cx + dx, cy + dy, len));
        t.river = Some(fords.clone());
        rivered.push(land_step(&t, cx, cy, cx + dx, cy + dy, len));
        t.river = None;
    }
    assert_eq!(fx["plain"], f64s(&plain), "steps");
    assert_eq!(fx["rivered"], f64s(&rivered), "steps over rivers");
}
