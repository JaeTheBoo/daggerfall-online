//! The Elite Gates' meshes (`dfo_scene::elite`) against the JS's (conformance/assets/elitegates.mjs): the mesh kit's
//! every shape and its pack, the Spire's underside in each band in both dresses, and the platform's tube lid and isle,
//! array for array. Without the fixture (`node conformance/run-all.mjs` with ARENA2 present) the match tests skip.

use std::path::PathBuf;

use dfo_scene::elite::kit::{bounds, BakedMesh, MeshKit, Out, TRI_UV};
use dfo_scene::elite::platform::{isle_model, tube_lid_model};
use dfo_scene::elite::underside::{self, FALL_DRESS, WRECK_DRESS};
use dfo_scene::mesh::ModelMesh;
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

/// The model as the JS part records it.
fn record(m: &ModelMesh) -> Value {
    let sub_meshes: Vec<Value> =
        m.draws.iter().map(|d| json!([d.archive, d.record, d.start_index, d.index_count / 3])).collect();
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": u32s(&m.indices),
        "vertices": m.positions.len() / 3,
        "subMeshes": sub_meshes,
    })
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/elitegates.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

/// elitegates.mjs kitSampler, call for call.
fn kit_sampler() -> MeshKit {
    let mut kit = MeshKit::new();
    kit.tri(1, [0., 0., 0.], [1., 0., 0.], [0., 1., 0.], Out::Any, TRI_UV);
    kit.tri(1, [0., 0., 0.], [1., 0., 0.], [0., 1., 0.], Out::Dir([0., 0., -1.]), [[0.1, 0.2], [0.3, 0.4], [0.5, 0.6]]);
    kit.tri(1, [2., 0., 0.], [3., 1., 0.], [2., 1., 1.], Out::From([9., 9., 9.]), TRI_UV);
    let q = dfo_scene::elite::kit::QUAD_UV;
    kit.quad(2, [0., 0., 0.], [1., 0., 0.], [1., 0., 1.], [0., 0., 1.], Out::Dir([0., -1., 0.]), q);
    kit.quad(2, [0., 2., 0.], [1., 2., 0.], [1., 3., 1.], [0., 3., 1.], Out::From([0.5, 0., 0.5]), q);
    kit.cuboid(3, [-1.25, 0., -0.5], [2., 3.5, 1.75], &[], 0.5);
    kit.cuboid(3, [0., -2., 0.], [4., -1.7, 3.], &["bottom", "nz"], 0.25);
    kit.prism(4, &[[0., 0.], [3., 0.5], [2.5, 2.], [-0.5, 1.5], [-1., 0.25]], -1.5, 0.75, true, true, 0.5);
    kit.prism(4, &[[5., 5.], [5., 7.], [8., 6.]], 0., 2., false, false, 0.3);
    kit.extrude(5, &[[-0.3, -0.4], [0.3, -0.4], [0.3, 0.4], [-0.3, 0.4]], [1., 2., 3.], [7., 1.5, -2.], true, 0.5);
    kit.extrude(5, &[[0., 0.], [1., 0.2], [0.4, 1.1]], [0., 0., 0.], [0., 0.5, 4.], false, 1.);
    let tau = std::f64::consts::PI * 2.;
    let column = [[0., -3.], [0., -2.5], [0.42, -2.], [0.6, -1.75], [0.6, -0.7], [0.85, -0.35], [0.85, 0.]];
    kit.lathe(6, &column, 8, [3., -4.5, -2.], 0., tau, 0.5);
    kit.lathe(6, &[[1., 0.], [1.5, 1.], [0., 2.]], 5, [0.; 3], 0.3, 2.1, 0.7);
    let square = [[-0.1, -0.1], [0.1, -0.1], [0.1, 0.1], [-0.1, 0.1]];
    kit.sweep(7, &square, &[[0., 0., 0.], [1., 0.5, 0.], [2., 0.25, 1.5], [2.5, 3., 2.]], false, 0.5);
    kit.sweep(
        7,
        &[[0., -0.2], [0.2, 0.1], [-0.2, 0.1]],
        &[[0., 0., 0.], [3., 0., 0.], [3., 0., 3.], [0., 1., 3.]],
        true,
        0.5,
    );
    kit.sweep(7, &[[0., 0.], [1., 0.], [0., 1.]], &[[0., 0., 0.], [0., 4., 0.]], false, 0.5);
    let src = BakedMesh {
        positions: &[0., 0., 0., 1., 0., 0., 0., 1., 0., 1., 1., 0.5],
        normals: &[0., 0., 1., 0., 0., 1., 0., 0.6, 0.8, 0., 0., 1.],
        uvs: &[0., 0., 1., 0., 0., 1., 0.25, 0.75],
        indices: &[0, 1, 2, 1, 3, 2],
    };
    kit.mesh(8, &src, 0, 2, [10., -2., 0.5]);
    kit.mesh(8, &src, 3, 1, [0.; 3]);
    kit
}

#[test]
fn kit_matches_the_js() {
    let Some(f) = fixture() else {
        eprintln!("elitegates: no fixture, skipped");
        return;
    };
    let kit = kit_sampler();
    let packed = kit.pack(38241);
    let mut got = record(&packed);
    let (b, c, r) = bounds(&packed.positions);
    got["triangles"] = json!(kit.triangle_count());
    let want: Vec<f64> = f["kit"]["bounds"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    assert_eq!([b[0], b[1], b[2], b[3], b[4], b[5], c[0], c[1], c[2], r].as_slice(), want.as_slice());
    let mut want = f["kit"].clone();
    want.as_object_mut().unwrap().remove("bounds");
    assert_eq!(got, want);
}

#[test]
fn underside_matches_the_js_in_every_band_and_dress() {
    let Some(f) = fixture() else {
        eprintln!("elitegates: no fixture, skipped");
        return;
    };
    for band in 0..4 {
        assert_eq!(record(&underside::model(band, FALL_DRESS)), f["underside"][band as usize], "band {band} fall");
        assert_eq!(record(&underside::model(band, WRECK_DRESS)), f["wreck"][band as usize], "band {band} wreck");
    }
}

#[test]
fn platform_pieces_match_the_js() {
    let Some(f) = fixture() else {
        eprintln!("elitegates: no fixture, skipped");
        return;
    };
    for band in 0..4 {
        let b = band as usize;
        assert_eq!(record(&tube_lid_model(band, 6.0 + band as f64, 4.5, 3.25)), f["lid"][b], "band {band} lid");
        let isle = isle_model(band, 9.0 + band as f64 * 1.5, 2.4, false);
        assert_eq!(record(&isle), f["isle"][b * 2], "band {band} isle");
        assert_eq!(record(&isle_model(band, 7.25, 3.1, true)), f["isle"][b * 2 + 1], "band {band} lite isle");
    }
}

/// Every kit face looks the way it was asked: a box's faces all point away from its centre.
#[test]
fn a_box_faces_out() {
    let mut kit = MeshKit::new();
    kit.cuboid(0, [-1., -2., -3.], [1., 2., 3.], &[], 0.5);
    let m = kit.pack(0);
    assert_eq!(kit.triangle_count(), 12);
    for t in m.positions.chunks_exact(9).zip(m.normals.chunks_exact(9)) {
        let mid: Vec<f32> = (0..3).map(|k| (t.0[k] + t.0[3 + k] + t.0[6 + k]) / 3.).collect();
        assert!((0..3).map(|k| mid[k] * t.1[k]).sum::<f32>() > 0.0, "a face looks inward");
    }
}

/// The plan is the same on every screen, and its sub-meshes come lowest record first.
#[test]
fn the_underside_is_one_plan() {
    let (a, b) = (underside::model(2, FALL_DRESS), underside::model(2, FALL_DRESS));
    assert_eq!(a, b);
    let recs: Vec<u32> = a.draws.iter().map(|d| d.record).collect();
    assert_eq!(recs, [0, 1, 2, 56]);
    assert!(a.draws.iter().all(|d| d.archive == 38261));
    assert_eq!(underside::model(9, FALL_DRESS).draws[0].archive, 38271);
}
