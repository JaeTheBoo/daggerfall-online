//! The wild zone map and its marks match the JS (conformance/assets/worldui_places.mjs): the rings' and fog's pixels,
//! the view and limits, the chain smoothing, the tier swatches, the fog's noise and the marks' fade.
use dfo_ui_world::wild::ink::{fog_noise, fog_pixels, FOG_RES};
use dfo_ui_world::wild::marks::{wild_mark_alpha, wild_mark_scale};
use dfo_ui_world::wild::zone::{
    ink_res, ring_pixels, smooth_chain, smooth_contour, tier_swatch, zone_map_limits, zone_map_view, WildMask,
    RING_RES, ZONE_LEGEND_W,
};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/worldui_places.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} vs {b}");
}

fn mask(ox: f64, oy: f64, cell: f64) -> WildMask {
    let (w, h) = (8, 8);
    let mut inside = vec![0u8; w * h];
    let mut depth = vec![0.0; w * h];
    for y in 1..7 {
        for x in 1..7 {
            inside[y * w + x] = 1;
            depth[y * w + x] = x.min(y).min(7 - x).min(7 - y) as f64;
        }
    }
    WildMask { ox, oy, cell, width: w, height: h, bounds: Some((1, 1, 6, 6)), inside, depth, max_depth: 3.0 }
}

/// A painted wash: its bytes, size and top-left corner.
type Painted = (Vec<u8>, usize, usize, (f64, f64));

fn digest(p: Option<Painted>, want: &Value) {
    let (data, w, h, (x0, y0)) = p.unwrap();
    let mut s: u64 = 0;
    for (i, &b) in data.iter().enumerate() {
        s = (s * 31 + b as u64 * (i as u64 + 1)) % 1_000_000_007;
    }
    assert_eq!((w as u64, h as u64), (want["w"].as_u64().unwrap(), want["h"].as_u64().unwrap()));
    close(x0, f(&want["x0"]));
    close(y0, f(&want["y0"]));
    assert_eq!(s, want["sum"].as_u64().unwrap(), "pixels differ");
}

#[test]
fn zone_map_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let paper = [(600.0, 400.0), (1280.0, 720.0), (400.0, 900.0)];
    for z in fx["wild"].as_array().unwrap() {
        let m = mask(f(&z["mask"]["ox"]), f(&z["mask"]["oy"]), f(&z["mask"]["cell"]));
        digest(ring_pixels(&m, ink_res(&m, RING_RES)), &z["rings"]);
        digest(fog_pixels(&m, ink_res(&m, FOG_RES)), &z["fog"]);
        for (i, &(w, h)) in paper.iter().enumerate() {
            let v = zone_map_view(&m, w, h, ZONE_LEGEND_W).unwrap();
            let j = &z["views"][i];
            close(v.ox, f(&j["ox"]));
            close(v.oy, f(&j["oy"]));
            close(v.scale, f(&j["scale"]));
            let l = zone_map_limits(&m, w, h, ZONE_LEGEND_W).unwrap();
            let j = &z["limits"][i];
            close(l.map_w, f(&j["mapW"]));
            close(l.map_h, f(&j["mapH"]));
            close(l.pan.0, f(&j["pan"]["x0"]));
            close(l.pan.3, f(&j["pan"]["y1"]));
        }
    }
}

#[test]
fn chains_swatches_noise_and_fade_match_the_js() {
    let Some(fx) = fixture() else { return };
    let chain: Vec<(f64, f64)> = fx["chain"].as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect();
    let pts = |v: &Value| -> Vec<(f64, f64)> { v.as_array().unwrap().iter().map(|p| (f(&p[0]), f(&p[1]))).collect() };
    for (n, want) in fx["smooth"].as_array().unwrap().iter().enumerate() {
        let got = smooth_chain(&chain, n + 1);
        let want = pts(want);
        assert_eq!(got.len(), want.len());
        for (a, b) in got.iter().zip(&want) {
            close(a.0, b.0);
            close(a.1, b.1);
        }
    }
    let got = smooth_contour(&chain, 0.6, 10, 1);
    let want = pts(&fx["contour"]);
    assert_eq!(got.len(), want.len());
    for (a, b) in got.iter().zip(&want) {
        close(a.0, b.0);
        close(a.1, b.1);
    }
    let rgb =
        |c: [f64; 4]| format!("rgb({},{},{})", (c[0] * 255.0).round(), (c[1] * 255.0).round(), (c[2] * 255.0).round());
    for (r, want) in fx["swatches"].as_array().unwrap().iter().enumerate() {
        let (fill, edge) = tier_swatch(r as u8);
        assert_eq!(rgb(fill), want["fill"].as_str().unwrap(), "ring {r}");
        assert_eq!(rgb(edge), want["edge"].as_str().unwrap(), "ring {r}");
    }
    for n in fx["noise"].as_array().unwrap() {
        close(fog_noise(f(&n[0]), f(&n[1])), f(&n[2]));
    }
    for d in fx["fade"].as_array().unwrap() {
        close(wild_mark_scale(f(&d[0])), f(&d[1]));
        close(wild_mark_alpha(f(&d[0])), f(&d[2]));
    }
}
