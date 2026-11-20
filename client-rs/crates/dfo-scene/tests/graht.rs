//! The graht-oaks' law against the JS's (conformance/assets/graht.mjs): measures, sites on the same made-up ground,
//! the storeys' mask and the bodies, hash for hash. Skips without the fixture.

use dfo_scene::jungle::graht::{
    graht_bodies, graht_foot_mask, graht_foot_max, graht_measures, graht_sites, GrahtSites, GRAHT_LAND_RECORDS,
    GRAHT_TREE_FLOATS,
};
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
/// f64s rounded to f32 first (graht.mjs f32: libm's sin/cos can differ from V8's by an ulp).
fn f32_of(v: &[f64]) -> String {
    f32s(&v.iter().map(|&x| x as f32).collect::<Vec<f32>>())
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
/// landlaw.mjs stubDraw.
fn stub_draw(wx: f64, wz: f64, salt: u32) -> f64 {
    let mut h = (wx as i32 as u32).wrapping_mul(0x9e3779b1)
        ^ (wz as i32 as u32).wrapping_mul(0x85ebca77)
        ^ salt.wrapping_mul(0xc2b2ae3d);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}
fn stub_ground(x: f64, z: f64) -> f64 {
    20.0 + 0.01 * x + 0.02 * z + ((x * z) % 17.0) * 0.1
}

#[test]
fn the_graht_oaks_law_matches_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/graht.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("graht: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    let measures: Vec<String> = graht_measures()
        .iter()
        .map(|m| {
            let mut all = vec![m.height, m.crown_r, m.crown_from, m.trunk, m.ground, m.foot];
            all.extend(m.fin_bodies.iter().flatten());
            f32_of(&all)
        })
        .collect();
    assert_eq!(json!(measures), fx["measures"]);
    assert_eq!(json!(GRAHT_LAND_RECORDS), fx["landRecords"]);
    assert_eq!(json!(f64s(&[graht_foot_max()])), fx["footMax"]);
    let share = |x: f64, z: f64| ((x * 3.0 + z) % 100.0) / 100.0;
    let grows_on = |ti: usize| !ti.is_multiple_of(41);
    let steep_at = |ti: usize| ti.is_multiple_of(29);
    let trail_ok = |x: f64, z: f64, r: f64| (x + z + r) % 50.0 > 5.0;
    let cases: Vec<Value> = [(2048.0, 1024.0), (-4096.0, 7680.0), (131072.0, -256.0)]
        .iter()
        .map(|&(ox, oz)| {
            let t = graht_sites(&GrahtSites {
                ox,
                oz,
                tiles: 128,
                tile_m: 6.4,
                share: &share,
                grows_on: &grows_on,
                steep_at: &steep_at,
                ground: &stub_ground,
                trail_ok: &trail_ok,
                draw: &stub_draw,
            });
            let mask = graht_foot_mask(&t, 128, 6.4);
            let bodies: Vec<f64> = (0..t.len())
                .step_by(GRAHT_TREE_FLOATS)
                .flat_map(|i| graht_bodies(&t, i))
                .flat_map(|b| [b.c[0], b.c[1], b.c[2], b.r, b.h])
                .collect();
            json!({
                "count": t.len() / GRAHT_TREE_FLOATS,
                "sites": f32s(&t),
                "mask": mask.as_ref().map(|m| fnv(m)),
                "bodies": f32_of(&bodies),
            })
        })
        .collect();
    assert_eq!(json!(cases), fx["cases"]);
}

#[test]
fn every_variant_stands_a_foot_and_its_bodies() {
    use dfo_scene::jungle::graht::graht_lod_of;
    assert!(graht_foot_mask(&[], 128, 6.4).is_none());
    assert_eq!([graht_lod_of(0.0), graht_lod_of(500.0), graht_lod_of(2000.0)], [0, 1, 2]);
    for m in graht_measures() {
        assert!(m.foot > m.ground && m.ground > m.trunk && !m.fin_bodies.is_empty());
    }
}
