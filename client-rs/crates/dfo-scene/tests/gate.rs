//! The Oblivion gate's drawing against the JS (conformance/assets/gate.mjs): the gate's model, measures, profile,
//! solids and inside test, every picture, and the Burning Court for each kind of night. Skips without the fixture.

use dfo_scene::gate::arena::{self, CourtLaw, CourtPlan};
use dfo_scene::gate::{art, model};
use dfo_scene::makers::meshkit::Model;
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
fn row(m: &Model) -> Value {
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": fnv(&m.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()),
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
    })
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/gate.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn same(fx: &Value, path: &str, got: Value) {
    let want = fx.pointer(path).unwrap_or_else(|| panic!("fixture has no {path}"));
    assert_eq!(&got, want, "{path}");
}

#[test]
fn the_gate_is_the_js_gate() {
    let Some(fx) = fixture() else { return eprintln!("gate: no fixture, skipped") };
    let g = model::build_gate_model();
    let mut want = row(&g.model);
    want["parts"] = json!(fnv(&g.parts));
    same(&fx, "/gate", want);
    same(
        &fx,
        "/measures",
        json!([model::gate_height(), model::gate_half_w(), model::arch_y1(), model::gate_open_half_w()]),
    );
    same(&fx, "/profile", json!(f32s(&model::gate_arch_profile(&g.model.positions, 0.15))));
    same(&fx, "/profileWide", json!(f32s(&model::gate_arch_profile(&g.model.positions, 0.6))));
    let p = model::part();
    same(&fx, "/pieces", json!(model::gate_pieces(p)));
    let spines: Vec<Value> =
        model::gate_spines(p).into_iter().map(|s| json!({ "polygons": s.polygons, "tip": s.tip })).collect();
    same(&fx, "/spines", json!(spines));
    same(&fx, "/solids", json!(model::gate_solids().iter().map(|s| f64s(s)).collect::<Vec<_>>()));
    let probes: Vec<[f64; 3]> = serde_json::from_value(fx["probes"].clone()).unwrap();
    same(&fx, "/inside", json!(probes.iter().map(|&q| model::inside_gate_stone(q)).collect::<Vec<_>>()));
}

#[test]
fn every_picture_is_the_js_picture() {
    let Some(fx) = fixture() else { return eprintln!("gate: no fixture, skipped") };
    let all = [art::gate_art(), art::arch_art(), art::rite_art(), art::court_art()].into_iter().flatten();
    let got: Vec<Value> =
        all.map(|(rec, a)| json!([rec, fnv(&a.albedo.rgba), fnv(&a.emission.rgba), a.albedo.width])).collect();
    same(&fx, "/art", json!(got));
}

#[test]
fn the_court_is_the_js_court_every_night() {
    let Some(fx) = fixture() else { return eprintln!("gate: no fixture, skipped") };
    let law: CourtLaw = serde_json::from_value(fx["law"].clone()).unwrap();
    same(&fx, "/slab", row(&arena::build_walk_slab_model(&law)));
    for (i, n) in fx["nights"].as_array().unwrap().iter().enumerate() {
        let plan: CourtPlan = serde_json::from_value(n["plan"].clone()).unwrap();
        let at = |k: &str| format!("/nights/{i}/{k}");
        same(&fx, &at("court"), row(&arena::build_court_model(&law, &plan)));
        same(&fx, &at("floorTris"), json!(f32s(&arena::court_floor_tris(&law, &plan))));
        let spires: Vec<f64> = plan
            .floors
            .iter()
            .flat_map(|&k| arena::court_spire_axes(&law, k, &plan))
            .flat_map(|s| [vec![s.i as f64], s.b.to_vec(), s.t.to_vec()].concat())
            .collect();
        same(&fx, &at("spires"), json!(f64s(&spires)));
        let braziers: Vec<f64> = arena::all_court_braziers(&law, &plan)
            .into_iter()
            .flat_map(|(id, p)| [id as f64, p[0], p[1], p[2]])
            .collect();
        same(&fx, &at("braziers"), json!(f64s(&braziers)));
        let lights: Vec<f64> = arena::court_lights(&law, &plan)
            .into_iter()
            .flat_map(|l| [l.pos.to_vec(), vec![l.range], l.color.to_vec()].concat())
            .collect();
        same(&fx, &at("lights"), json!(f64s(&lights)));
        let slabs = arena::walk_slabs(&law, &plan);
        let flat: Vec<f64> =
            slabs.iter().flat_map(|s| [s.walk as f64, s.j as f64, s.n as f64, s.x, s.z, s.yaw, s.len]).collect();
        same(&fx, &at("slabs"), json!(f64s(&flat)));
        let xa: Vec<f64> = n["xa"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
        let times: Vec<f64> = serde_json::from_value(n["times"].clone()).unwrap();
        let mats: Vec<f32> =
            slabs.iter().flat_map(|s| times.iter().flat_map(|&t| arena::slab_matrix(&law, s, &xa, t))).collect();
        same(&fx, &at("matrices"), json!(f32s(&mats)));
        let (box_lo, box_hi) = arena::court_door_aabb(&arena::portal_door(&law, arena::arrival_of(&law, &plan).0));
        same(&fx, &at("door"), json!(f64s(&[box_lo, box_hi].concat())));
    }
}
