//! The classic wagon taken apart against the JS (conformance/assets/scd.mjs `wagon`): model 41214 read here as the scene
//! reads it, its five pieces hashed array for array. Skips without the fixture or ARENA2.

use dfo_assets::arch3d::Arch3dFile;
use dfo_scene::mesh::model_mesh;
use dfo_trades::horse::wagon_parts::{self as w, Model, SubMesh};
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
fn u32s(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn piece(m: &Model) -> Value {
    json!({
        "name": m.name,
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": u32s(&m.indices),
        "vertices": m.positions.len() / 3,
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.texture_archive, s.texture_record, s.start_index, s.primitive_count])).collect::<Vec<_>>(),
    })
}

/// JSON equal with numbers compared as doubles (the JS writes 0, serde 0.0).
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn the_wagon_splits_as_the_js_splits_it() {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scd.json");
    let (Ok(text), Some(arena2)) = (std::fs::read_to_string(p), dfo_assets::arena2_path()) else {
        eprintln!("wagon_parts: no fixture or ARENA2, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).unwrap();
    let want = &fx["wagon"];
    let bytes = std::fs::read(arena2.join("ARCH3D.BSA")).unwrap();
    let mut arch = Arch3dFile::new(&bytes).unwrap();
    let mm = model_mesh(&arch.mesh(arch.record_index(41214).unwrap()).unwrap(), |_, _| (1.0, 1.0));
    let model = Model {
        name: "41214".into(),
        positions: mm.positions,
        normals: mm.normals,
        uvs: mm.uvs,
        indices: mm.indices,
        sub_meshes: mm
            .draws
            .iter()
            .map(|d| SubMesh {
                texture_archive: d.archive,
                texture_record: d.record,
                start_index: d.start_index as usize,
                primitive_count: d.index_count as usize / 3,
            })
            .collect(),
    };
    let parts = w::build_wagon_parts(&model).unwrap();
    assert_eq!(piece(&parts.body), want["body"]);
    assert_eq!(piece(&parts.shaft_left), want["shaftLeft"]);
    assert_eq!(piece(&parts.shaft_right), want["shaftRight"]);
    assert_eq!(piece(&parts.wheel_left), want["wheelLeft"]);
    assert_eq!(piece(&parts.wheel_right), want["wheelRight"]);
    assert_eq!(json!(parts.wheel_left_pivot), want["wheelLeftPivot"]);
    assert_eq!(json!(parts.wheel_right_pivot), want["wheelRightPivot"]);
    assert_eq!(json!(parts.wheel_radius), want["wheelRadius"]);
    let b = parts.bounds;
    assert!(same(&json!({"min": b.min, "max": b.max, "center": b.center, "size": b.size}), &want["bounds"]));
    let mut short = model.clone();
    short.sub_meshes.remove(0);
    assert_eq!(json!(w::build_wagon_parts(&short).err()), want["refused"]);
    let tiers = [0.0, 24.0, 25.0, 50.0, 74.9, 75.0, 90.0, 100.0];
    let cargo: Vec<Vec<String>> = tiers
        .iter()
        .map(|&t| {
            w::cargo_pieces_shown(t)
                .into_iter()
                .map(|d| {
                    // indexOf: every entry differs (the two sacks by their place), so the first equal is the piece.
                    let i = w::CARGO_DEFINITIONS.iter().position(|x| x == d).unwrap();
                    w::cargo_piece_name(d, i)
                })
                .collect()
        })
        .collect();
    assert_eq!(json!(cargo), want["cargo"]);
}
