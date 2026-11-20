//! The law's lines (`dfo_terrain::tamriel_lines`) against conformance/assets/tamriellines.mjs over the made trace of
//! tamrielland.mjs at a made fit: the whole walk's squares and pieces, the ends' places and the linked chains.

use dfo_terrain::tamriel_land::{Fit, LandLaw, Trace};
use dfo_terrain::tamriel_lines::*;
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

#[test]
fn the_lines_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/tamriellines.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    let trace = made_trace();
    let law = LandLaw::new(&trace);
    let mut lines = LawLines::new(&law, &trace, Fit { ox: 46.0 * 4.0, oy: 52.0 * 4.0, ppu: 4.0 });
    let (squares, segs) = lines.all();
    let chains = link_pieces(&segs, &lines.points);
    assert_eq!(want["squares"], squares.len());
    assert_eq!(want["segs"], segs.len());
    let sq: Vec<f64> = squares
        .iter()
        .flat_map(|s| {
            [s.bx as f64, s.by as f64].into_iter().chain(s.l.iter().map(|&l| l as f64)).chain([s.segs.len() as f64])
        })
        .collect();
    assert_eq!(want["sq"], f64s(&sq));
    let seg: Vec<f64> = segs
        .iter()
        .flat_map(|s| {
            let kind = if s.kind == Kind::Coast { 0.0 } else { 1.0 };
            [s.a as f64, s.b as f64, kind, s.pair as f64].into_iter().chain(s.side.iter().map(|&v| v as f64))
        })
        .collect();
    assert_eq!(want["seg"], f64s(&seg));
    let ends: Vec<f64> = segs
        .iter()
        .flat_map(|s| [s.a, s.b])
        .flat_map(|id| {
            let p = lines.points[&id];
            [p.0, p.1]
        })
        .collect();
    assert_eq!(want["ends"], f64s(&ends));
    assert_eq!(want["chains"], chains.len());
    let links: Vec<f64> =
        chains.iter().flat_map(|c| [c.len() as f64].into_iter().chain(c.iter().flat_map(|p| [p.0, p.1]))).collect();
    assert_eq!(want["links"], f64s(&links));
    let mut labels = Vec::new();
    for y in [-3, 0, 400, 700] {
        for x in [-3, 0, 500, 900] {
            labels.push(lines.label(x, y));
        }
    }
    assert_eq!(want["label"], fnv(&labels));
}
