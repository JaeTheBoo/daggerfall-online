//! The figureheads against the JS (conformance/assets/shipsb.mjs): the carvings' pictures, their role records and
//! every carving's buffers, sub-meshes and sight marks, hash for hash. The ship paints and the carvings' ids come
//! from the fixture, as the rules' data. Skips without the fixture.

use dfo_scene::merchant::kit::YardModel;
use dfo_scene::ships::{figurehead, figurehead_art as art};
use serde_json::{json, Value};
use std::path::PathBuf;

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn bytes<T: Copy, const N: usize>(v: &[T], f: impl Fn(T) -> [u8; N]) -> String {
    fnv(&v.iter().flat_map(|&x| f(x)).collect::<Vec<u8>>())
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/shipsb.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn model(m: &YardModel) -> Value {
    let g = &m.mesh;
    json!({
        "vertexCount": g.positions.len() / 3,
        "positions": bytes(&g.positions, f32::to_le_bytes),
        "normals": bytes(&g.normals, f32::to_le_bytes),
        "uvs": bytes(&g.uvs, f32::to_le_bytes),
        "indices": bytes(&g.indices, u32::to_le_bytes),
        "sight": fnv(&m.sight),
        "subMeshes": g.draws.iter().map(|d| json!([d.archive, d.record, d.start_index, d.index_count / 3])).collect::<Vec<_>>(),
    })
}

fn paints(fx: &Value) -> Vec<[f64; 3]> {
    serde_json::from_value(fx["paints"].clone()).expect("paints")
}

#[test]
fn the_carvings_art_matches_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("shipsb: no fixture, skipped");
        return;
    };
    let paints = paints(&fx);
    let pm = paints.len() as u32;
    let got: Vec<Value> =
        art::carving_art(&paints).iter().map(|(r, p)| json!([r, p.width, p.height, fnv(&p.rgba)])).collect();
    assert_eq!(Value::from(got), fx["art"]);
    for row in fx["roles"].as_array().expect("roles") {
        let p = row[0].as_f64().unwrap();
        assert_eq!(json!(art::role_records(p, pm)), row[1], "paint {p}");
    }
    let rgb: Vec<Value> = (0..pm + 5).map(|r| json!(art::record_rgb(r, &paints).map(|c| c as u8))).collect();
    assert_eq!(Value::from(rgb), fx["recordRgb"]);
}

#[test]
fn the_carvings_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("shipsb: no fixture, skipped");
        return;
    };
    let pm = paints(&fx).len() as u32;
    let ids: Vec<String> = serde_json::from_value(fx["ids"].clone()).expect("ids");
    assert_eq!(ids, figurehead::CARVING_IDS.to_vec());
    for id in &ids {
        let m = figurehead::carving_model(id).expect("a carving");
        assert_eq!(model(&m), fx["carvings"][id], "{id}");
        let (p, roles) = figurehead::painted_carving(id, 5, pm).expect("painted");
        let got: Vec<Value> = roles.iter().zip(&p.mesh.draws).map(|(r, d)| json!([r, d.record])).collect();
        assert_eq!(Value::from(got), fx["painted"][id], "{id} painted");
    }
    assert!(figurehead::carving_model("kraken").is_none());
    assert_eq!(json!(figurehead::CARVING_BOX), fx["box"]);
}
