//! The landmarks' law against the JS's (conformance/assets/landlaw.mjs): every variant's measures, a pixel's sites
//! on the same made-up ground, the feet test and the landmarks stood, hash for hash. Skips without the fixture.

use dfo_scene::lands::mesh::{LAND_KINDS, LAND_VARIANTS};
use dfo_scene::lands::props::{
    land_measures, land_sites, stand_land_props, FeetOff, OwnerProp, Sites, Where, LAND_FOOT_RECORDS, LAND_LOOKS,
    LAND_PROP_FLOATS, WATER_RECORDS,
};
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn fnv(bytes: &[u8]) -> String {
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

/// landlaw.mjs stubDraw.
pub fn stub_draw(wx: f64, wz: f64, salt: u32) -> f64 {
    let mut h = (wx as i32 as u32).wrapping_mul(0x9e3779b1)
        ^ (wz as i32 as u32).wrapping_mul(0x85ebca77)
        ^ salt.wrapping_mul(0xc2b2ae3d);
    h = (h ^ (h >> 16)).wrapping_mul(0x85ebca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2ae35);
    (h ^ (h >> 16)) as f64 / 4294967296.0
}
fn tile_hash(ti: usize) -> u64 {
    (stub_draw(ti as f64, 7.0, 3) * 4294967296.0).floor() as u64
}
fn stub_tile(ti: usize) -> u8 {
    let v = (tile_hash(ti) % 40) as usize;
    let rec = if v < 28 {
        LAND_FOOT_RECORDS[v % 11]
    } else if v < 34 {
        WATER_RECORDS[v % 5]
    } else {
        46
    };
    if ti.is_multiple_of(3) {
        rec | 0x40
    } else {
        rec
    }
}
pub fn stub_ground(x: f64, z: f64) -> f64 {
    20.0 + 0.01 * x + 0.02 * z + ((x * z) % 17.0) * 0.1
}
fn kind(n: &str) -> usize {
    LAND_KINDS.iter().position(|k| *k == n).unwrap()
}
fn prop(k: &str, rate: f64, at: Where, patch: Option<f64>, looks: &[&'static str]) -> OwnerProp {
    OwnerProp { kind: kind(k), rate, at, patch, looks: looks.to_vec() }
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/landlaw.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

#[test]
fn the_landmarks_law_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("landlaw: no fixture, skipped");
        return;
    };
    let names: Vec<&str> = LAND_LOOKS.iter().map(|(n, _)| *n).collect();
    assert_eq!(json!(names), fx["looks"]);
    let mut measures = Vec::new();
    for (k, &n) in LAND_VARIANTS.iter().enumerate() {
        for v in 0..n {
            let m = land_measures(k, v).unwrap();
            let mut all = vec![m.top, m.reach, m.stalk, m.foot, m.sink];
            all.extend(m.parts.iter().flat_map(|p| [p.x, p.z, p.r, p.h]));
            measures.push(f64s(&all));
        }
    }
    assert_eq!(json!(measures), fx["measures"]);

    let a = vec![
        prop("hist", 0.9, Where::Any, None, &["hist"]),
        prop("spire", 0.8, Where::Plains, None, &["frost", "lichen", "mound"]),
        prop("parasol", 0.7, Where::Woods, Some(0.6), &["ascadian", "xylaria", "telvanni"]),
        prop("grove", 0.6, Where::Any, None, &["cherry", "maple", "ginkgo"]),
        prop("vines", 0.9, Where::Plains, None, &["vine"]),
        prop("reeds", 0.95, Where::Wet, None, &["reed", "cane"]),
    ];
    let b = vec![
        prop("parasol", 0.9, Where::Any, None, &["hist", "deshaan", "nope"]),
        prop("spire", 0.9, Where::Woods, Some(0.3), &["basalt", "menhir"]),
        prop("reeds", 0.5, Where::Any, None, &["reed"]),
    ];
    let owners = |ti: usize| -> Option<&[OwnerProp]> {
        if ti % 128 < 64 {
            Some(&a)
        } else if ti / 128 < 32 {
            Some(&b)
        } else {
            None
        }
    };
    let wood = |x: usize, y: usize, _: usize| ((x * 7 + y * 13) % 100) as f64 / 100.0;
    let clear = |ti: usize| ti.is_multiple_of(97);
    let steep = |ti: usize| ((tile_hash(ti) >> 8) % 50) as f64;
    let beach = |ti: usize| ti.is_multiple_of(53);
    let named = [kind("spire"), kind("vines")];
    let origins: [(f64, f64, Option<&[usize]>); 4] =
        [(2048.0, 1024.0, None), (-4096.0, 7680.0, None), (131072.0, -256.0, None), (2048.0, 1024.0, Some(&named))];
    let cases: Vec<Value> = origins
        .iter()
        .map(|&(ox, oz, named)| {
            let s = land_sites(&Sites {
                ox,
                oz,
                tiles: 128,
                tile_m: 6.4,
                owners: &owners,
                wood: &wood,
                tile: &stub_tile,
                clear: &clear,
                steep: &steep,
                beach: &beach,
                ground: &stub_ground,
                draw: &stub_draw,
                named,
            });
            let off = FeetOff::new(&s, 6.4);
            let feet = off.as_ref().map(|off| {
                let mut hits = Vec::new();
                let mut z = 0.0;
                while z < 819.2 {
                    let mut x = 0.0;
                    while x < 819.2 {
                        hits.push(off.stands(x, z) as u8);
                        x += 3.7;
                    }
                    z += 3.7;
                }
                fnv(&hits)
            });
            let stood = stand_land_props(&s, |x, _| x < 600.0);
            json!({
                "count": s.len() / LAND_PROP_FLOATS,
                "sites": f32s(&s),
                "feet": feet,
                "stood": stood.as_ref().map(|(p, _)| f32s(p)),
                "bodies": stood.as_ref().map(|(_, b)| {
                    f64s(&b.iter().flat_map(|b| [b.c[0], b.c[1], b.c[2], b.r, b.h]).collect::<Vec<f64>>())
                }),
            })
        })
        .collect();
    assert_eq!(json!(cases), fx["cases"]);
}

#[test]
fn an_empty_set_has_no_feet() {
    assert!(FeetOff::new(&[], 6.4).is_none());
    assert!(stand_land_props(&[], |_, _| true).is_none());
}
