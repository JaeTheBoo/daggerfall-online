//! Matches conformance/assets/tamrielwaters.mjs: the rivers and lakes past the Bay compiled over the continent's bake at
//! the world host's fit, and every query, against src/world/tamriel/tamrielWaters.js. Skips without the fixture or the
//! bake (`node conformance/run-all.mjs` writes both).
use std::path::PathBuf;

use dfo_terrain::continent::Continent;
use dfo_terrain::tamriel_land::Fit;
use dfo_terrain::tamriel_waters::{WaterKind, Waters};
use serde_json::Value;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64h(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
fn f32h(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<_>>())
}
fn close(want: &Value, got: f64, what: &str) {
    let w = want.as_f64().unwrap_or_else(|| panic!("{what}: {want}"));
    assert!((w - got).abs() <= 1e-9 * w.abs().max(1.0), "{what}: want {w} got {got}");
}
fn opt_str(v: &Value) -> Option<&str> {
    v.as_str()
}

#[test]
fn waters_match_the_js() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/tamrielwaters.json");
    let Ok(text) = std::fs::read_to_string(&path) else {
        eprintln!("no fixture {}, skipped", path.display());
        return;
    };
    let Ok(continent) = Continent::load_default() else {
        eprintln!("no continent bake, skipped");
        return;
    };
    let want: Value = serde_json::from_str(&text).unwrap();
    let f = &want["fit"];
    let fit = Fit { ox: f["ox"].as_f64().unwrap(), oy: f["oy"].as_f64().unwrap(), ppu: f["ppu"].as_f64().unwrap() };
    assert_eq!(continent.fit, (fit.ox, fit.oy, fit.ppu), "the bake is of another fit: rerun world.mjs");
    let law = Waters::compile(fit, &continent);
    for (r, w) in law.rivers.iter().zip(want["rivers"].as_array().unwrap()) {
        assert_eq!(w["key"], r.key);
        assert_eq!(w["n"], r.n, "{}", r.key);
        assert_eq!(w["pts"], f64h(&r.pts), "{} pts", r.key);
        assert_eq!(w["width"], f32h(&r.width), "{} width", r.key);
        assert_eq!(w["level"], f32h(&r.level), "{} level", r.key);
    }
    for (l, w) in law.lakes.iter().zip(want["lakes"].as_array().unwrap()) {
        assert_eq!(w["ring"], f64h(&l.ring), "{} ring", l.key);
        close(&w["level"], l.level, l.key);
        close(&w["shore"], l.shore, l.key);
    }
    let pts: Vec<(f64, f64)> =
        want["pts"].as_array().unwrap().iter().map(|p| (p[0].as_f64().unwrap(), p[1].as_f64().unwrap())).collect();
    for (i, &(x, y)) in pts.iter().enumerate() {
        let w = &want["water"][i];
        match law.water_at(x, y) {
            None => assert!(w.is_null(), "water {i}: want {w}"),
            Some(h) => {
                let kind = match h.kind {
                    WaterKind::River => "river",
                    WaterKind::Lake => "lake",
                    WaterKind::Sea => "sea",
                };
                assert_eq!(w["kind"], kind, "water {i}");
                assert_eq!(opt_str(&w["key"]), h.key, "water {i}");
                assert_eq!(opt_str(&w["name"]), h.name, "water {i}");
                close(&w["level"], h.level, "water level");
            }
        }
        let w = &want["near"][i];
        match law.river_at(x, y) {
            None => assert!(w.is_null(), "near {i}: want {w}"),
            Some(r) => {
                assert_eq!(w["key"], r.key, "near {i}");
                close(&w["distance"], r.distance, "distance");
                close(&w["half"], r.half, "half");
                close(&w["valley"], r.valley, "valley");
                close(&w["level"], r.level, "near level");
            }
        }
    }
    for (i, run) in want["runs"].as_array().unwrap().iter().enumerate() {
        let r: Vec<f64> = run.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let got = law.river_crossings(r[0], r[1], r[2], r[3]);
        let w = want["crossings"][i].as_array().unwrap();
        assert_eq!(w.len(), got.len(), "crossings {i}");
        for (c, w) in got.iter().zip(w) {
            assert_eq!(w["key"], c.key);
            close(&w["t"], c.t, "t");
            close(&w["width"], c.width, "width");
            close(&w["level"], c.level, "level");
            close(&w["at"][0], c.at.0, "at");
        }
    }
    for (i, k) in want["pixelKeys"].as_array().unwrap().iter().enumerate() {
        let (x, y) = (k[0].as_i64().unwrap() as i32, k[1].as_i64().unwrap() as i32);
        let w = &want["riverPixels"][i];
        let p = law.river_pixel(x, y).expect("a river pixel");
        assert_eq!(w["key"], p.key);
        assert_eq!(w["dir"], p.dir);
        close(&w["width"], p.width, "pixel width");
        close(&w["level"], p.level, "pixel level");
    }
    let r = &want["raster"];
    let (x0, y0) = (r["x0"].as_i64().unwrap() as i32, r["y0"].as_i64().unwrap() as i32);
    let (w, h) = (r["w"].as_u64().unwrap() as usize, r["h"].as_u64().unwrap() as usize);
    let (d, wd) = law.river_raster(x0, y0, w, h);
    assert_eq!(r["dir"], fnv(&d));
    assert_eq!(r["width"], fnv(&wd.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()));
    assert_eq!(r["lake0"], fnv(&law.lake_raster(x0, y0, w, h, 0.0)));
    assert_eq!(r["lake2"], fnv(&law.lake_raster(x0, y0, w, h, 2.0)));
    for (i, b) in want["boxes"].as_array().unwrap().iter().enumerate() {
        let b: Vec<f64> = b.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
        let (rv, lk) = law.waters_in(b[0], b[1], b[2], b[3]);
        assert_eq!(want["within"][i]["rivers"], serde_json::json!(rv), "within {i}");
        assert_eq!(want["within"][i]["lakes"], serde_json::json!(lk), "within {i}");
    }
    for (i, k) in want["carvePixels"].as_array().unwrap().iter().enumerate() {
        let (px, py) = (k[0].as_i64().unwrap() as i32, k[1].as_i64().unwrap() as i32);
        let w = &want["carves"][i];
        let Some(s) = law.shaper(px, py, 128.0) else {
            assert!(w.is_null(), "carve {i}");
            continue;
        };
        let mut out = Vec::new();
        for j in (0..=128).step_by(8) {
            for ii in (0..=128).step_by(8) {
                let (gx, gy) = ((px * 128 + ii) as f64, ((500 - py) * 128 + j) as f64);
                out.push(s.carve(gx, gy, 300.0 + ((ii % 17) * 3) as f64, 40.0 + ((j % 11) * 5) as f64));
            }
        }
        assert_eq!(w["carve"], f64h(&out), "carve {i} at {px},{py}");
        let mut tile = vec![3u8; 129 * 129];
        let n = law.paint(&mut tile, px, py, None, 129, None);
        let mut tile2 = vec![3u8; 129 * 129];
        let mut paths = vec![0u8; 128 * 128];
        for k in (0..paths.len()).step_by(9) {
            paths[k] = 1;
        }
        let n2 = law.paint(&mut tile2, px, py, Some((20, 60, 30, 90)), 129, Some(&paths));
        assert_eq!(w["paint"], serde_json::json!([n, fnv(&tile), n2, fnv(&tile2)]), "paint {i}");
    }
}
