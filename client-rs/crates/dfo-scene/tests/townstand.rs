//! The town mods' stand-ins against the JS's builders (conformance/assets/townstand.mjs): every model's buffers and
//! sub-meshes hash for hash, the recoloured bedclothes, the door approach and a block's hill seat and pads. Skips
//! without the fixture.

use dfo_scene::makers::js::{cos, sin, PI};
use dfo_scene::makers::meshkit::{MeshBuilder, Model};
use dfo_scene::mesh::{DoorType, ModelDoor};
use dfo_scene::rdb::Placed;
use dfo_scene::townstand::seat::{self, PlacedMesh};
use dfo_scene::townstand::slice::{city_wall_fill_model, slice_model_x};
use dfo_scene::townstand::*;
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

fn model(m: &Model) -> Value {
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": fnv(&m.indices.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()),
        "vertices": m.positions.len() / 3,
        "subMeshes": m.sub_meshes.iter().map(|s| json!([s.tex[0], s.tex[1], s.start_index, s.primitive_count])).collect::<Vec<_>>(),
    })
}
fn opt(m: &Option<Model>) -> Value {
    m.as_ref().map_or(Value::Null, model)
}

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/townstand.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn made_wall() -> Model {
    let mut m = MeshBuilder::new();
    m.box_([445, 0], [0.0, 2.0, 0.0], [6.4, 4.0, 1.0], 0.5);
    m.box_([445, 1], [-1.6, 4.5, 0.0], [1.6, 1.0, 1.0], 1.0);
    m.tri([445, 2], [-3.0, 0.0, 1.0], [3.0, 5.0, 1.2], [0.5, 0.1, 2.0], [0.0, 0.0, 1.0]);
    m.build()
}

fn placement(deg: f64, k: f64, x: f64, y: f64, z: f64) -> [f32; 16] {
    let a = (deg * PI) / 180.0;
    let (c, s) = (cos(a) * k, sin(a) * k);
    [c, 0.0, -s, 0.0, 0.0, k, 0.0, 0.0, s, 0.0, c, 0.0, x, y, z, 1.0].map(|v| v as f32)
}

fn door(v0: [f64; 3], v1: [f64; 3], v2: [f64; 3]) -> ModelDoor {
    ModelDoor { index: 0, door_type: DoorType::Building, vert0: v0, vert1: v1, vert2: v2, normal: [0.0, 0.0, 1.0] }
}

#[test]
fn the_pieces_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("townstand: no fixture, skipped");
        return;
    };
    let paintings: Vec<Value> = town_paintings()
        .into_iter()
        .map(|(id, p)| {
            let hang = match p.hang {
                Hang::V => "V",
                Hang::Y => "Y",
                Hang::Yup => "Yup",
                Hang::H => "H",
            };
            json!([id, hang, p.picture, p.mirror, model(&painting_model(p))])
        })
        .collect();
    assert_eq!(&Value::from(paintings), &fx["paintings"]);
    for row in fx["rosys"].as_array().unwrap() {
        let id = row[0].as_u64().unwrap() as u32;
        assert_eq!(opt(&town_stand_in_model(id)), row[1], "rosy {id}");
    }
    let pieces = fx["pieces"].as_array().unwrap();
    assert_eq!(pieces.len(), 23 + 23 + 17 + 2 + 3 + 3 + 2);
    for row in pieces {
        let id = row[0].as_u64().unwrap() as u32;
        assert_eq!(opt(&rmbrp_piece(id)), row[1], "piece {id}");
    }
    assert_eq!(model(&boulder_mesh(2.5, 1.2, 0.3, 1.75, 0xdeadbeef, 0.25, -0.5)), fx["boulder"]);
}

#[test]
fn the_wall_fill_and_the_cloths_match_the_js() {
    let Some(fx) = fixture() else { return };
    let wall = made_wall();
    assert_eq!(model(&wall), fx["wall"]);
    assert_eq!(opt(&slice_model_x(&wall, -1.6, 1.6)), fx["slice"]);
    assert_eq!(opt(&slice_model_x(&wall, 10.0, 11.0)), fx["sliceNone"]);
    assert_eq!(opt(&city_wall_fill_model(&wall)), fx["fill"]);

    let mut pic: Vec<u8> = (0..64u32).map(|i| ((i * 37 + (i >> 2) * 11) & 255) as u8).collect();
    for (i, rgb) in [(0, [60, 120, 60]), (4, [90, 160, 95]), (8, [250, 250, 250]), (12, [88, 70, 40])] {
        pic[i..i + 3].copy_from_slice(&rgb);
    }
    assert_eq!(Value::from(fnv(&pic)), fx["picture"]);
    let cloths: Vec<String> = TOWN_BED_COLOURS.iter().map(|c| fnv(&recolour_bedcloth(&pic, c))).collect();
    assert_eq!(json!(cloths), fx["cloths"]);
}

#[test]
fn the_door_approach_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let a = seat::door_approach(
        &door([-1.0, 0.2, 2.5], [-1.0, 2.4, 2.5], [1.0, 0.1, 2.5]),
        &placement(33.0, 1.0, 5.0, 1.0, -2.0),
    );
    let want = &fx["approach"];
    let close = |got: &[f64], key: &str| {
        for (g, w) in got.iter().zip(want[key].as_array().unwrap()) {
            assert!((g - w.as_f64().unwrap()).abs() < 1e-12, "{key}");
        }
    };
    close(&a.foot, "foot");
    close(&a.out, "out");
    assert!((a.half - want["half"].as_f64().unwrap()).abs() < 1e-12, "half");
    let flat: Vec<f64> = seat::door_approach_points(&a, 0.25).into_iter().flatten().collect();
    assert_eq!(Value::from(f64s(&flat)), want["points"]);
}

#[test]
fn the_seats_and_pads_match_the_js() {
    let Some(fx) = fixture() else { return };
    let b = |y: f64, w: f64, h: f64, d: f64| {
        let mut m = MeshBuilder::new();
        m.box_([1, 1], [0.0, y + h / 2.0, 0.0], [w, h, d], 1.0);
        m.build()
    };
    let (house, post, long) = (b(0.0, 5.0, 5.0, 5.0), b(0.0, 0.25, 2.0, 0.25), b(0.0, 3.0, 3.0, 8.0));
    let doors = [door([-1.0, 0.0, 2.5], [-1.0, 2.4, 2.5], [1.0, 0.0, 2.5])];
    let want = &fx["seats"];
    assert_eq!(model(&house), want["meshes"]["1"]);
    assert_eq!(model(&post), want["meshes"]["2"]);
    assert_eq!(model(&long), want["meshes"]["3"]);
    let mesh_of = |p: &Placed| match p.model_id {
        1 => Some(PlacedMesh { positions: &house.positions, doors: &doors }),
        2 => Some(PlacedMesh { positions: &post.positions, doors: &[] }),
        3 => Some(PlacedMesh { positions: &long.positions, doors: &[] }),
        _ => None,
    };
    let probes = |s: &seat::HillSeat| {
        let mut out = Vec::new();
        for x in (-12..=12).step_by(3) {
            for z in (-12..=12).step_by(4) {
                out.push(s.top_at(x as f64, z as f64).unwrap_or(f64::NAN));
            }
        }
        f64s(&out)
    };
    for (k, scene) in want["scenes"].as_array().unwrap().iter().enumerate() {
        let models: Vec<Placed> = scene["models"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| Placed {
                model_id: p["id"].as_u64().unwrap() as u32,
                matrix: std::array::from_fn(|i| p["matrix"][i].as_f64().unwrap() as f32),
            })
            .collect();
        let mut s = seat::block_hill_seat(&models, &seat::drawn_hill_stand_in).expect("a seat");
        assert_eq!(Value::from(probes(&s)), scene["probes"], "scene {k} probes");
        let patch = seat::block_hill_patch(Some(&mut s), &models, &mesh_of, &seat::drawn_hill_stand_in);
        assert_eq!(opt(&patch), scene["patch"], "scene {k} patch");
        assert_eq!(Value::from(probes(&s)), scene["after"], "scene {k} after");
    }
}
