//! Matches conformance/assets/farfield.mjs: the far field's vertices and order against src/render/farField.js with the
//! same made answers. Skips without the fixture (`node conformance/run-all.mjs` writes it).
use std::path::PathBuf;

use dfo_terrain::far_field::{
    cell_offsets, far_field_order, far_field_vertices, Covered, FarSource, Flora, FloraArt, GroundArt, FAR_LENS_FAR,
    FAR_RIM_END, FAR_RIM_START,
};
use dfo_terrain::floracover::FloraSpec;
use dfo_terrain::midring::{far_field_side, FAR_CELL};
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f32h(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

/// farfield.mjs `made`.
struct Made;
impl FarSource for Made {
    fn height_of(&mut self, b: u8, px: i32, py: i32, _v: usize) -> f64 {
        b as f64 * 8.0 + ((px * 7 + py * 3).rem_euclid(11)) as f64 * 1.5
    }
    fn tint_at(&mut self, px: i32, py: i32, b: u8, v: usize) -> [u8; 3] {
        [((px * 3 + b as i32) & 255) as u8, ((py * 5) & 255) as u8, ((v as i32 * 7 + b as i32) & 255) as u8]
    }
    fn ocean_at(&mut self, px: i32, py: i32, _v: usize) -> bool {
        (px + py * 3).rem_euclid(17) == 0
    }
    fn snow_at(&mut self, px: i32, _py: i32, _v: usize) -> f64 {
        900.0 + px.rem_euclid(5) as f64 * 100.0
    }
    fn has_flora(&self) -> bool {
        true
    }
    fn flora_at(&mut self, _px: i32, _py: i32, _b: u8, v: usize) -> Option<Flora> {
        (!v.is_multiple_of(3)).then(|| Flora {
            spec: FloraSpec { forests: v.is_multiple_of(2), desert: false, tree_share: 0.5 },
            art: (!v.is_multiple_of(5)).then_some(FloraArt { w: 6.0, h: 12.0, rgb: [40.4, 80.6, 30.5] }),
            ground: (!v.is_multiple_of(4)).then_some(GroundArt {
                dirt: [100.0, 80.0, 60.0],
                grass: [60.0, 120.0, 40.0],
                stone: [128.0, 128.0, 128.0],
            }),
        })
    }
}
struct Bare;
impl FarSource for Bare {
    fn height_of(&mut self, b: u8, px: i32, py: i32, v: usize) -> f64 {
        Made.height_of(b, px, py, v)
    }
    fn tint_at(&mut self, px: i32, py: i32, b: u8, v: usize) -> [u8; 3] {
        Made.tint_at(px, py, b, v)
    }
    fn ocean_at(&mut self, px: i32, py: i32, v: usize) -> bool {
        Made.ocean_at(px, py, v)
    }
}

fn bytes(n: usize, k: usize) -> Vec<u8> {
    (0..n).map(|i| ((i * k + (i >> 3)) % 251) as u8).collect()
}

#[test]
fn far_field_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/farfield.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("farfield: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    for (i, c) in [FAR_RIM_END, FAR_RIM_START, FAR_LENS_FAR].iter().enumerate() {
        assert!((fx["consts"][i].as_f64().unwrap() - c).abs() < 1e-6);
    }
    for b in fx["builds"].as_array().unwrap() {
        let radius = b["radius"].as_i64().unwrap() as i32;
        let (cx, cy) = (b["cx"].as_i64().unwrap() as i32, b["cy"].as_i64().unwrap() as i32);
        let n = far_field_side(radius).pow(2);
        let high = bytes(n, 37);
        let low: Vec<u8> = bytes(n, 13).iter().map(|b| b % 10).collect();
        let snow = b["snow"].as_bool().unwrap();
        let v = if b["flora"].as_bool().unwrap() {
            far_field_vertices(&high, &low, cx, cy, radius, FAR_CELL, 42.5, snow, &mut Made)
        } else {
            far_field_vertices(&high, &low, cx, cy, radius, FAR_CELL, 42.5, snow, &mut Bare)
        };
        assert_eq!(b["positions"], f32h(&v.positions), "positions r{radius}");
        assert_eq!(b["normals"], f32h(&v.normals), "normals r{radius}");
        assert_eq!(b["colors"], fnv(&v.colors), "colors r{radius}");
        assert_eq!(b["sea"], fnv(&v.sea));
        assert_eq!(b["side"], v.side);
        assert_eq!(b["floraBytes"], v.flora.as_ref().map(|f| fnv(f)).map_or(Value::Null, Value::from));
    }
    for o in fx["orders"].as_array().unwrap() {
        let g = |k: &str| o[k].as_i64().unwrap() as i32;
        let c = &o["covered"];
        let cov = Covered {
            x0: c["x0"].as_f64().unwrap(),
            x1: c["x1"].as_f64().unwrap(),
            y0: c["y0"].as_f64().unwrap(),
            y1: c["y1"].as_f64().unwrap(),
        };
        let cur = (o["cur"][0].as_i64().unwrap() as i32, o["cur"][1].as_i64().unwrap() as i32);
        let idx = far_field_order(g("cx"), g("cy"), cur.0, cur.1, 60, FAR_CELL, cov);
        assert_eq!(o["n"], idx.len());
        assert_eq!(o["hash"], fnv(&idx.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()));
    }
    let offs: Vec<u8> =
        cell_offsets(5).iter().flat_map(|[a, b]| [a.to_le_bytes(), b.to_le_bytes()]).flatten().collect();
    assert_eq!(fx["offsets"], fnv(&offs));
}
