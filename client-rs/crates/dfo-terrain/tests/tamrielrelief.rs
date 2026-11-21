//! The relief (`dfo_terrain::tamriel_relief`) against conformance/assets/tamrielrelief.mjs: the shipped cells masked by
//! the made trace, the relief between cells, the peaks lines and the summits near made spines.

use dfo_terrain::tamriel_land::*;
use dfo_terrain::tamriel_relief::*;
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
fn the_relief_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/tamrielrelief.json");
    let Ok(text) = std::fs::read_to_string(p) else { return };
    let want: Value = serde_json::from_str(&text).unwrap();
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../src/world/tamriel/tamrielReliefData.js");
    let data = std::fs::read_to_string(data).unwrap();
    let cells = data.split("cells: '").nth(1).unwrap().split('\'').next().unwrap();
    let trace = made_trace();
    let relief = Relief::load(&trace, 640, 400, 2, cells).unwrap();
    assert_eq!(want["cells"], fnv(&relief.cells));
    let (xs, ys) = (step(-1.0, 321.0, 0.83), step(-1.0, 201.0, 0.83));
    let at: Vec<f64> = ys.iter().flat_map(|&y| xs.iter().map(move |&x| (x, y))).map(|(x, y)| relief.at(x, y)).collect();
    assert_eq!(want["at"], f64s(&at));
    // the made trace's canal is none (the JS says so), so the province is the smooth law's
    assert_eq!(want["canal"], Value::Null);
    let law = LandLaw::new(&trace);
    let key = |x, y| law.province_key_at(x, y);
    let fit = Fit { ox: 46.0 * 15.5, oy: 52.0 * 15.5, ppu: 15.5 };
    let lines = relief.peaks_lines(&fit, key);
    for k in &PROVINCE_OF_ID[1..] {
        assert_eq!(want["peaks"][k], peaks_line(&lines, k), "{k}");
    }
    let spines: [(&str, Vec<(f64, f64)>); 4] = [
        ("Imperial", vec![(160.0, 100.0)]),
        ("Skyrim", vec![(60.0, 40.0), (80.0, 45.0)]),
        ("Morrowind", vec![(300.0, 190.0)]),
        ("Elsweyr", vec![(200.0, 150.0), (230.0, 160.0)]),
    ];
    for (i, (p, pts)) in spines.iter().enumerate() {
        let got = relief.named_summit(p, pts, key).map(|(x, y)| json!([x, y])).unwrap_or(Value::Null);
        assert_eq!(want["summits"][i], got, "{p}");
    }
}
