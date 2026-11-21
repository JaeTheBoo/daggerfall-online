//! src/poi/poiRuntime.js poiPartModels against the JS (conformance/dfo-ruleso/d_models.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_ruleso::poi_models::{poi_part_models, Model, PoiMesh};

fn f32s(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(|x| f(x) as f32).collect()
}
fn model(m: &Option<Model>) -> Value {
    let Some(m) = m else { return Value::Null };
    let nums = |a: &[f32]| Value::Array(a.iter().map(|x| num(f64::from(*x))).collect());
    json!({"positions": nums(&m.positions), "normals": nums(&m.normals), "uvs": nums(&m.uvs), "indices": m.indices,
        "subMeshes": m.sub_meshes.iter().map(|s| json!({"textureArchive": num(s.texture_archive),
            "textureRecord": num(s.texture_record), "startIndex": s.start_index, "primitiveCount": s.primitive_count})).collect::<Vec<_>>()})
}

#[test]
fn poi() {
    check("d_models.json", 60, |name, a| match name {
        "poiPartModels" => {
            let m = &a[0];
            let mesh = PoiMesh {
                positions: f32s(&m["positions"]),
                normals: f32s(&m["normals"]),
                uvs: f32s(&m["uvs"]),
                indices: m["indices"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect(),
                submeshes: m["submeshes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| (s["start"].as_u64().unwrap() as usize, s["count"].as_u64().unwrap() as usize))
                    .collect(),
            };
            let mats = a[1].as_array().unwrap().clone();
            let o = &a[2];
            let scale = o["scale"].as_array().map(|s| [f(&s[0]), f(&s[1]), f(&s[2])]);
            let mirrored = o["mirrored"].as_bool();
            // the fixture's book: one record a material's JSON, first come first numbered
            let mut seen: Vec<String> = Vec::new();
            let mut record_of = |m: &Value| {
                let k = m.to_string();
                let i = seen.iter().position(|x| *x == k).unwrap_or_else(|| {
                    seen.push(k);
                    seen.len() - 1
                });
                i as f64
            };
            let (op, tr) = poi_part_models(&mesh, &mats, &mut record_of, scale, mirrored);
            json!({"opaque": model(&op), "translucent": model(&tr)})
        }
        other => panic!("no case {other}"),
    });
}
