//! Skyrim's plants against the JS's (conformance/assets/skyrimflora.mjs): the same plants, hosts and landmark floats
//! at the same pixels, the mesh hash for hash; the catalogue's picks, paths and hanging records. Skips without the
//! fixture.

use dfo_scene::skyrim::flora::*;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn le<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| f(x)).collect::<Vec<u8>>())
}

fn plants() -> Vec<Plants> {
    vec![
        Plants {
            record: 0,
            centers: vec![[10.5, 3.2, 40.25], [200.75, 8.0, 13.5], [611.1, -2.5, 777.7]],
            w: 0.9,
            h: 0.7,
        },
        Plants { record: 22, centers: vec![[55.0, 1.0, 66.0], [56.3, 1.2, 66.8]], w: 0.5, h: 0.45 },
    ]
}
fn hosts() -> Vec<Host> {
    (0..40)
        .map(|i| {
            let f = i as f64;
            Host {
                c: [f * 19.7 + 3.0, 10.0 + (i % 5) as f64, 800.0 - f * 17.3],
                h: 2.0 + (i % 7) as f64 * 1.5,
                tree: i % 3 != 0,
            }
        })
        .collect()
}
fn props() -> Vec<f32> {
    (0..24)
        .flat_map(|i| {
            let f = i as f64;
            [
                f * 31.1 + 5.0,
                20.0 + f,
                700.0 - f * 25.5,
                f * 0.3,
                0.4 + (i % 4) as f64 * 0.35,
                (i % 6) as f64,
                (i % 3) as f64,
                0.0,
            ]
        })
        .map(|v| v as f32)
        .collect()
}

#[test]
fn skyrims_plants_match_the_js() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/skyrimflora.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("skyrimflora: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    for c in fx["cases"].as_array().unwrap() {
        let (px, py) = (c["px"].as_i64().unwrap() as i32, c["py"].as_i64().unwrap() as i32);
        let (m, n) = skyrim_flora_mesh(&plants(), &hosts(), &props(), px, py).expect("a mesh");
        let subs: Vec<Value> =
            m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect();
        let got = json!({
            "px": px, "py": py, "n": n,
            "positions": le(&m.positions, f32::to_le_bytes),
            "normals": le(&m.normals, f32::to_le_bytes),
            "uvs": le(&m.uvs, f32::to_le_bytes),
            "indices": le(&m.indices, u32::to_le_bytes),
            "subMeshes": subs,
        });
        assert_eq!(&got, c, "pixel {px},{py}");
    }
    assert!(skyrim_flora_mesh(&[], &[], &[], 0, 0).is_none());
    assert_eq!(fx["none"], json!(0));
    assert_eq!(json!(skyrim_hanging_records()), fx["hanging"]);
    let picks: Vec<Vec<[u32; 3]>> =
        ["pinewood", "reach", "frozenCoast", "tundra"].iter().map(|z| skyrim_cover_picks(z, 3)).collect();
    assert_eq!(json!(picks), fx["picks"]);
    let paths: Vec<String> = SKYRIM_FLORA.iter().map(flora_path).collect();
    assert_eq!(json!(paths), fx["paths"]);
    let rocks: Vec<bool> =
        [510, 511, 504].iter().flat_map(|&a| [1, 2, 6, 17, 18, 27, 30].map(|r| is_skyrim_moss_rock(a, r))).collect();
    assert_eq!(json!(rocks), fx["rocks"]);
}

#[test]
fn a_cut_is_whole_or_none() {
    assert_eq!(cut_picture(&[9, 9, 9, 127, 1, 2, 3, 128]), vec![9, 9, 9, 0, 1, 2, 3, 255]);
}
