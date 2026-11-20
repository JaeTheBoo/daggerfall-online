//! The land past the Bay (`dfo_terrain::tamriel_land`) against conformance/assets/tamrielland.mjs over the same made
//! trace: the sea distance, the smooth law, the coast's depth and distance, the lakes, provinces and the fit.

use dfo_terrain::tamriel_land::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32s(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

fn made_trace() -> Trace {
    let (w, h) = (320usize, 200usize);
    let (mut land, mut province) = (vec![0u8; w * h], vec![0u8; w * h]);
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let (dx, dy, i) = (x - 160, y - 100, (y * w as i64 + x) as usize);
            let lake = (x - 100).pow(2) + (y - 90).pow(2) < 36;
            land[i] = (!lake && dx * dx * 4 + dy * dy * 9 + ((x * 37 + y * 91) % 23) * 40 < 80000) as u8;
            province[i] = if x > 250 && y < 70 { 0 } else { (1 + (x / 37 + (y / 29) * 3) % 9) as u8 };
        }
    }
    Trace { w, h, land, province }
}

fn step(a: f64, b: f64, s: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut v = a;
    while v < b {
        out.push(v);
        v += s;
    }
    out
}

#[test]
fn the_land_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/tamrielland.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    let trace = made_trace();
    let law = LandLaw::new(&trace);
    let dist = sea_distance_field(&trace.land, 320, 200);
    assert_eq!(json!(f32s(&dist)), want["dist"]);
    let (xs, ys) = (step(-1.0, 321.0, 0.37), step(-1.0, 201.0, 0.37));
    let labels: Vec<u8> =
        ys.iter().flat_map(|&y| xs.iter().map(move |&x| (x, y))).map(|(x, y)| law.label_at(x, y)).collect();
    assert_eq!(json!(fnv(&labels)), want["labels"]);
    let sides: Vec<u8> =
        ys.iter().flat_map(|&y| xs.iter().map(move |&x| (x, y))).map(|(x, y)| law.land_side_at(x, y) as u8).collect();
    assert_eq!(json!(fnv(&sides)), want["sides"]);
    let (cx, cy) = (step(0.3, 319.0, 1.7), step(0.3, 199.0, 1.7));
    let pts: Vec<(f64, f64)> = cy.iter().flat_map(|&y| cx.iter().map(move |&x| (x, y))).collect();
    let leads: Vec<u8> = pts.iter().map(|&(x, y)| law.province_lead_at(x, y, 1, 2) as u8).collect();
    assert_eq!(json!(fnv(&leads)), want["leads"]);
    let depth: Vec<f64> = pts.iter().map(|&(x, y)| law.coast_depth_at(x, y)).collect();
    assert_eq!(json!(f64s(&depth)), want["depth"]);
    let coast: Vec<f64> = pts.iter().map(|&(x, y)| coast_distance_at(&dist, 320, 200, x, y)).collect();
    assert_eq!(json!(f64s(&coast)), want["coast"]);
    let fit = Fit { ox: 46.0 * 15.5, oy: 52.0 * 15.5, ppu: 15.5 };
    let beyond: Vec<Option<&str>> = [(-5, 10), (-300, 200), (1200, 300), (500, 700), (500, 250), (-100, -100)]
        .iter()
        .map(|&(x, y)| law.province_key_beyond_bay(&fit, x, y))
        .collect();
    assert_eq!(json!(beyond), want["beyond"]);
    assert_eq!(json!(fnv(&picture_lakes(&trace))), want["lakes"]);
    let bay_land = |x: i32, y: i32| {
        let (px, py) = (((x as f64 + 46.0 * 15.5) / 15.5).floor(), ((y as f64 + 52.0 * 15.5) / 15.5).floor());
        trace.land[(py as usize) * 320 + px as usize] == 1
    };
    let f = fit_bay_to_picture(bay_land, &trace, (44, 53), 3, &[15.0, 15.5, 16.0]).unwrap();
    let w = &want["fit"];
    assert_eq!(w["ppu"].as_f64(), Some(f.ppu));
    let got = json!({ "ox": f.ox, "oy": f.oy, "score": f.score, "cells": f.cells, "seam": f.seam, "edge": f.edge });
    for k in ["ox", "oy", "score", "cells", "seam", "edge"] {
        assert_eq!(got[k], w[k], "{k}");
    }
}

#[test]
fn a_lake_is_enclosed_water_alone() {
    let lakes = picture_lakes(&made_trace());
    assert_eq!(lakes[90 * 320 + 100], 1);
    assert_eq!(lakes[0], 0);
}
