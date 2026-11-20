//! A POI's mesh matches the JS (conformance/assets/poimesh.mjs): the encoder's bytes, the decoder's mesh and each
//! broken file's reason. Without the fixture the test passes empty.
use dfo_scene::poi_mesh::{decode_poi_mesh, encode_poi_mesh, poi_mesh_error, PoiMesh};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/poimesh.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn floats(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(|x| x.as_f64().map_or(f32::NAN, |x| x as f32)).collect()
}
fn bytes(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u8).collect()
}
fn three(v: &Value) -> [f32; 3] {
    if v.is_null() {
        return [0.0; 3];
    }
    let f = floats(v);
    [f[0], f[1], f[2]]
}
fn mesh(v: &Value) -> PoiMesh {
    PoiMesh {
        positions: floats(&v["positions"]),
        normals: floats(&v["normals"]),
        uvs: floats(&v["uvs"]),
        indices: v["indices"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u32).collect(),
        wide: v["wide"].as_bool().unwrap(),
        submeshes: v["submeshes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| (s[0].as_u64().unwrap() as u32, s[1].as_u64().unwrap() as u32))
            .collect(),
        bounds_min: three(&v["boundsMin"]),
        bounds_max: three(&v["boundsMax"]),
    }
}

#[test]
fn meshes_match() {
    let Some(fx) = fixture() else { return };
    for (k, m) in fx["meshes"].as_array().unwrap().iter().enumerate() {
        assert_eq!(encode_poi_mesh(&mesh(&m["mesh"])).unwrap(), bytes(&m["bytes"]), "mesh {k} bytes");
    }
    for (k, c) in fx["cases"].as_array().unwrap().iter().enumerate() {
        match decode_poi_mesh(&bytes(&c["bytes"])) {
            Ok(got) => {
                assert!(c["error"].is_null(), "case {k}: decoded, JS said {}", c["error"]);
                assert_eq!(got, mesh(&c["mesh"]), "case {k} mesh");
            }
            Err(why) => assert_eq!(Some(why), c["error"].as_str(), "case {k}"),
        }
    }
    for e in fx["errors"].as_array().unwrap() {
        assert_eq!(poi_mesh_error(&mesh(&e[0])), e[1].as_str());
    }
}
