//! The Elite Gates' ruin (`dfo_scene::elite::ruin`) against the JS's (conformance/assets/egruin.mjs): every hall of the
//! fixture's circles built from the same spec, niche boxes and route answers, matched as Float32 hashes of positions,
//! normals and UVs, its sub-meshes, its occluders, its sphere and its budget. Without the fixture the match test skips.

use std::cell::Cell;
use std::path::PathBuf;

use dfo_scene::elite::ruin::spec::Spec;
use dfo_scene::elite::ruin::{build_ruin_part, ruin_budget, HallIn};
use serde_json::{json, Value};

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

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/egruin.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

#[test]
fn every_hall_matches_the_js_ruin() {
    let Some(fx) = fixture() else {
        eprintln!("skip: no egruin fixture (node conformance/assets.fixture.mjs)");
        return;
    };
    let mut halls = 0;
    for circle in fx.as_array().unwrap() {
        let lite = circle["lite"].as_bool().unwrap();
        let log: Vec<[Option<f64>; 4]> =
            circle["log"].as_array().unwrap().iter().map(|e| [0, 1, 2, 3].map(|i| e[i].as_f64())).collect();
        let at = Cell::new(0usize);
        let along = |x: f64, y: Option<f64>, z: f64| -> f64 {
            let e = log[at.get()];
            at.set(at.get() + 1);
            assert_eq!((e[0], e[1], e[2]), (Some(x), y, Some(z)), "the route asked where the JS asked it");
            e[3].unwrap()
        };
        let who = format!("seed {} circle {} lite {lite}", circle["seed"], circle["c"]);
        for h in circle["halls"].as_array().unwrap() {
            let spec: Spec = serde_json::from_value(h["spec"].clone()).expect("spec");
            let niches: Vec<[f64; 6]> = serde_json::from_value(h["niches"].clone()).unwrap();
            let hin = HallIn { spec: &spec, niches, along: Some(&along), route_len: h["routeLen"].as_f64() };
            let p = build_ruin_part(&hin, lite);
            let m = &p.model;
            let hall = format!("{who} hall {}", spec.h);
            let draws: Vec<Value> =
                m.draws.iter().map(|d| json!([d.archive, d.record, d.start_index, d.index_count / 3])).collect();
            assert_eq!(Value::Array(draws), h["draws"], "{hall}: sub-meshes");
            assert_eq!(m.positions.len() / 3, h["verts"].as_u64().unwrap() as usize, "{hall}: vertices");
            assert_eq!(f32s(&m.positions), h["pos"], "{hall}: positions");
            assert_eq!(f32s(&m.normals), h["nrm"], "{hall}: normals");
            assert_eq!(f32s(&m.uvs), h["uv"], "{hall}: uvs");
            assert_eq!(p.occluders.len(), h["occ"].as_u64().unwrap() as usize, "{hall}: occluders");
            let ob: Vec<u8> = p.occluders.iter().flat_map(|o| o.b).flat_map(|v| v.to_le_bytes()).collect();
            assert_eq!(fnv(&ob), h["occB"], "{hall}: occluder boxes");
            let or: Vec<u8> =
                p.occluders.iter().flat_map(|o| o.r.concat()).flat_map(|v| (v as u32).to_le_bytes()).collect();
            assert_eq!(fnv(&or), h["occR"], "{hall}: occluder runs");
            let sp: Vec<f64> = h["sphere"].as_array().unwrap().iter().map(num).collect();
            assert_eq!(p.sphere.to_vec(), sp, "{hall}: sphere");
            halls += 1;
        }
        assert_eq!(at.get(), log.len(), "{who}: every route answer asked");
        // the budget asks the route again, in the same order
        at.set(0);
        for h in circle["halls"].as_array().unwrap() {
            let spec: Spec = serde_json::from_value(h["spec"].clone()).unwrap();
            let niches: Vec<[f64; 6]> = serde_json::from_value(h["niches"].clone()).unwrap();
            let hin = HallIn { spec: &spec, niches, along: Some(&along), route_len: h["routeLen"].as_f64() };
            let b = ruin_budget(&hin, lite);
            assert_eq!(b.tris as u64, h["budget"]["tris"].as_u64().unwrap(), "{who} hall {}: budget tris", spec.h);
            assert_eq!(b.draws as u64, h["budget"]["draws"].as_u64().unwrap());
            for (kind, t) in &b.kinds {
                let e = &h["budget"]["kinds"][*kind];
                let got = json!({ "tris": t.tris, "kept": t.kept, "cut": t.cut, "over": t.over });
                assert_eq!(&got, e, "{who} hall {}: {kind}", spec.h);
            }
            assert_eq!(b.kinds.len(), h["budget"]["kinds"].as_object().unwrap().len());
        }
    }
    assert!(halls >= 40, "the fixture's halls: {halls}");
}

#[test]
fn a_hall_with_no_floors_lays_nothing() {
    let spec: Spec = serde_json::from_value(json!({ "h": 3, "x0": 0, "seed": 7 })).unwrap();
    let p = build_ruin_part(&HallIn { spec: &spec, niches: vec![], along: None, route_len: None }, false);
    assert!(p.model.positions.is_empty() && p.occluders.is_empty());
    assert_eq!(p.sphere, [0.0; 4]);
}
