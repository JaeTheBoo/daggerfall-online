//! Ship and prop display data against the JS (conformance/assets/props.mjs): Come Sail Away's waves over stub worlds
//! in and past the Bay and their frames' mip chains, the boats' meshes and material slots from
//! vendor/come-sail-away/Models, the harness's ropes, the hip lantern, a ship's flag, sailcloth, deck fittings and gun
//! deck, the travel view's dungeon models, the lockpick's picture and the studio's name reading. Skips without the
//! fixture.

use dfo_scene::lantern_swing::{self as ls, HipLantern, LanternSwing, Motion, Move};
use dfo_scene::lockpick_art::lockpick_art;
use dfo_scene::naval::deck_fittings::{self as df, Fitting, RawFitting};
use dfo_scene::naval::flag::{self as fl, Arms, Flag, RawFlag};
use dfo_scene::naval::gun_deck::{recoil_at, DeckNode, GunDeck, Side};
use dfo_scene::naval::sail_cloth::{self as sc, Rgba, SailCloth};
use dfo_scene::sail_away::models::{self as md, Slot};
use dfo_scene::sail_away::waves::{self as wv, Level, WaveWorld};
use dfo_scene::studio_art::{studio_entries, studio_file};
use dfo_scene::travel_dungeon::{self as tv, LaidBlock, MeshInfo, Near, Placed, SubMeshDoor};
use dfo_scene::wagons::ropes::{self, RopeKind};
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
fn u32s(v: &[u32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/props.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn same(fx: &Value, path: &str, got: Value) {
    let want = fx.pointer(path).unwrap_or_else(|| panic!("fixture has no {path}"));
    assert_eq!(&got, want, "{path}");
}
/// A JS number as JSON writes it (an integral double prints without its point; NaN and the infinities are null).
fn num(v: f64) -> Value {
    if !v.is_finite() {
        Value::Null
    } else if v == v.trunc() && v.abs() < 1e15 {
        json!(v as i64)
    } else {
        json!(v)
    }
}
fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| num(*x)).collect())
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

// ---- the waves ------------------------------------------------------------------------------------------------------

fn hmv(x: i32, y: i32) -> i32 {
    (x * 31 + y * 17).rem_euclid(11)
}
fn raycast(o: [f64; 3], _d: [f64; 3], _r: f64) -> Option<[f64; 3]> {
    let c = (((o[0] / 300.0).floor() as i64) * 7 + ((o[2] / 300.0).floor() as i64) * 3).rem_euclid(5);
    (c != 4).then_some([o[0], c as f64 * 0.5 - 0.5, o[2]])
}

#[test]
fn wave_meshes() {
    let Some(fx) = fixture() else { return };
    for (i, row) in fx["waves"]["meshes"].as_array().unwrap().iter().enumerate() {
        let c = &row["case"];
        let w = WaveWorld {
            height_map_value: &hmv,
            raycast: &raycast,
            map_pixel: [c["mapPixel"]["X"].as_i64().unwrap() as i32, c["mapPixel"]["Y"].as_i64().unwrap() as i32],
            world_compensation: [0.0, f(&c["worldCompensation"][1]), 0.0],
            wave_distance: c["waveDistance"].as_i64().unwrap() as i32,
            water_level: f(&c["waterLevel"]),
            wod_terrain: c["wodTerrain"].as_bool().unwrap(),
        };
        let r = wv::build_wave_mesh(&w);
        let at = format!("/waves/meshes/{i}");
        same(&fx, &format!("{at}/position"), nums(&r.position));
        same(&fx, &format!("{at}/neighbors"), json!(r.neighbors));
        let mesh = r.mesh.map(|m| {
            json!({
                "count": m.vertices.len() / 3,
                "vertices": f32s(&m.vertices),
                "uvs": f32s(&m.uvs),
                "indices": u32s(&m.indices),
                "normals": f32s(&m.normals),
            })
        });
        same(&fx, &format!("{at}/mesh"), json!(mesh));
    }
}

fn made_picture(w: usize, h: usize, seed: u32) -> Level {
    let mut data = vec![0u8; w * h * 4];
    let mut s = seed;
    for b in data.iter_mut() {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        *b = (s >> 24) as u8;
    }
    for t in (0..w * h).step_by(8) {
        data[t * 4..t * 4 + 4].copy_from_slice(&[255, 0, 255, 255]);
    }
    Level { width: w, height: h, data }
}
fn levels(ls: &[Level]) -> Value {
    Value::Array(ls.iter().map(|l| json!([l.width, l.height, fnv(&l.data)])).collect())
}

#[test]
fn wave_frames() {
    let Some(fx) = fixture() else { return };
    let pics = fx["waves"]["boxLevels"].as_array().unwrap();
    for (i, row) in pics.iter().enumerate() {
        let (w, h, seed) = (
            row["size"][0].as_u64().unwrap() as usize,
            row["size"][1].as_u64().unwrap() as usize,
            row["size"][2].as_u64().unwrap() as u32,
        );
        let p = made_picture(w, h, seed);
        same(&fx, &format!("/waves/boxLevels/{i}/rgba"), levels(&wv::box_levels(w, h, 4, &p.data)));
        same(&fx, &format!("/waves/boxLevels/{i}/one"), levels(&wv::box_levels(w, h, 1, &p.data[..w * h])));
        let mean = wv::wave_picture_mean(&p);
        same(&fx, &format!("/waves/paintLevels/{i}/mean"), json!(mean));
        same(&fx, &format!("/waves/paintLevels/{i}/levels"), levels(&wv::wave_paint_levels(&p, mean, "ff00ffff")));
    }
    let times: Vec<f64> = [0.0, 50.0, 99.0, 100.0, 150.0, 200.0, 250.0, -50.0].map(wv::wave_frame_time_of).to_vec();
    same(&fx, "/waves/frameTimes", nums(&times));
    let dithers: Vec<Value> = [(1.0, 0.5), (3.3, 0.25), (0.0, 1.0), (7.77, 0.1)]
        .iter()
        .map(|&(l, fd)| {
            let (s, e) = wv::wave_dither_of(l, fd);
            json!({ "start": num(s), "end": num(e) })
        })
        .collect();
    same(&fx, "/waves/dithers", json!(dithers));
    let (mut index, mut timer) = (0u32, 0.0);
    let ft = wv::wave_frame_time_of(100.0);
    let mut steps = Vec::new();
    for i in 0..80 {
        let day = i % 37 < 20;
        let (ni, nt, changed) =
            wv::step_wave_frame(index, timer, ft, 1.0 / 30.0 + (i % 3) as f64 * 0.01, wv::WAVE_FRAME_COUNT, day);
        (index, timer) = (ni, nt);
        steps.push(json!([index, num(timer), changed]));
    }
    same(&fx, "/waves/frameSteps", json!(steps));
}

// ---- the boats' models ----------------------------------------------------------------------------------------------

fn models_dir() -> PathBuf {
    root().join("vendor/come-sail-away/Models")
}

#[test]
fn boat_meshes() {
    let Some(fx) = fixture() else { return };
    let meshes: Value =
        serde_json::from_str(&std::fs::read_to_string(models_dir().join("meshes.json")).unwrap()).unwrap();
    let bin = std::fs::read(models_dir().join("meshes.bin")).unwrap();
    let want = fx["models"]["meshes"].as_object().unwrap();
    assert_eq!(want.len(), meshes.as_object().unwrap().len());
    for (key, entry) in meshes.as_object().unwrap() {
        let g = md::decode_mesh_geometry(entry, &bin);
        let got = json!({
            "positions": f32s(&g.positions),
            "normals": f32s(&g.normals),
            "uvs": f32s(&g.uvs),
            "indices": u32s(&g.indices),
            "subMeshes": g.sub_meshes.iter().map(|s| json!([s.0, s.1])).collect::<Vec<_>>(),
            "blend": g.blend_indices.as_ref().map(|b| fnv(&b.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())),
            "bind": g.bind_poses.as_ref().map(|b| f32s(&b.iter().flatten().copied().collect::<Vec<f32>>())),
        });
        assert_eq!(&got, &want[key], "mesh {key}");
    }
}

fn slot_row(s: &Slot) -> Value {
    match s {
        Slot::Empty => Value::Null,
        Slot::Bundle(b) => json!(b),
        Slot::Df { archive, record } => json!([archive, record]),
    }
}

#[test]
fn boat_slots() {
    let Some(fx) = fixture() else { return };
    let meshes: Value =
        serde_json::from_str(&std::fs::read_to_string(models_dir().join("meshes.json")).unwrap()).unwrap();
    let bin = std::fs::read(models_dir().join("meshes.bin")).unwrap();
    let prefabs: Value =
        serde_json::from_str(&std::fs::read_to_string(models_dir().join("prefabs.json")).unwrap()).unwrap();
    let comps = prefabs["components"].as_array().unwrap();
    let mut rows = Vec::new();
    fn walk(n: &Value, path: String, comps: &[Value], meshes: &Value, bin: &[u8], rows: &mut Vec<Value>) {
        let resolved: Vec<Value> =
            n["components"].as_array().unwrap().iter().map(|i| comps[i.as_u64().unwrap() as usize].clone()).collect();
        let mut node = json!({ "components": resolved });
        let (written, slots) = md::apply_runtime_materials(&mut node, None);
        if let Some(slots) = slots {
            let c = node["components"].as_array().unwrap();
            let mesh = c.iter().find(|c| c["type"] == "MeshFilter").and_then(|m| m["m_Mesh"]["mesh"].as_str());
            let g = mesh.and_then(|m| meshes.get(m)).map(|e| md::decode_mesh_geometry(e, bin));
            let drawn = g.and_then(|g| md::renderer_model(&g, &slots)).map(|d| {
                d.iter().map(|s| json!([s.archive, s.record, s.start_index, s.primitive_count])).collect::<Vec<_>>()
            });
            rows.push(json!({
                "path": path,
                "written": written,
                "slots": slots.iter().map(slot_row).collect::<Vec<_>>(),
                "mesh": mesh,
                "key": md::renderer_model_key(mesh.unwrap_or(""), &slots),
                "drawn": drawn,
            }));
        }
        for (i, c) in n["children"].as_array().unwrap().iter().enumerate() {
            walk(c, format!("{path}/{i}"), comps, meshes, bin, rows);
        }
    }
    for (id, tree) in prefabs["prefabs"].as_object().unwrap() {
        walk(tree, id.clone(), comps, &meshes, &bin, &mut rows);
    }
    same(&fx, "/models/runtime", json!(rows));
    let names: Vec<Value> = fx["models"]["names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| match md::game_texture_from_name(n.as_str().unwrap()) {
            Some(Slot::Df { archive, record }) => json!([archive, record]),
            _ => Value::Null,
        })
        .collect();
    same(&fx, "/models/gameTextures", json!(names));
    let ms: Vec<Value> = [
        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0],
        [0.1, -0.2, 0.3, 0.0, 1e-8, 2.5, -7.0, 0.0, 0.0, 0.0, 1.0, 0.0, 3.3, 4.4, 5.5, 1.0],
    ]
    .iter()
    .map(|m| nums(&md::matrix_from_unity_rows(m).map(f64::from)))
    .collect();
    same(&fx, "/models/matrices", json!(ms));
}

// ---- the ropes ------------------------------------------------------------------------------------------------------

#[test]
fn harness_ropes() {
    let Some(fx) = fixture() else { return };
    for (r, (kind, scale)) in
        [(RopeKind::Trace, 1.0), (RopeKind::Rein, 1.0), (RopeKind::Trace, 2.5)].into_iter().enumerate()
    {
        let mut rope = ropes::new_rope(kind);
        let mut trace = Vec::new();
        let n = ropes::tube_vertex_count(2) * 3;
        let (mut tp, mut tn) = (vec![0f32; n], vec![0f32; n]);
        for i in 0..90 {
            let t = i as f64 / 30.0;
            let a = [((t * 0.37) % 1.0) * 0.8, 1.2 + 0.05 * ((t * 1.3) % 1.0), t * 1.5];
            let b = [0.4 + ((t * 0.21) % 1.0), 1.0, t * 1.5 + 2.2 + if i == 60 { 9.0 } else { 0.0 }];
            let dt = if i == 40 {
                0.2
            } else if i == 41 {
                0.0
            } else {
                1.0 / 60.0 + (i % 4) as f64 * 0.004
            };
            ropes::step_rope(&mut rope, a, b, dt, scale);
            trace.push(json!(f64s(&rope.p)));
        }
        ropes::tube_into(&rope, 1, kind.radius() * scale, &mut tp, &mut tn);
        same(&fx, &format!("/ropes/runs/{r}/trace"), json!(trace));
        same(&fx, &format!("/ropes/runs/{r}/tubeP"), json!(f32s(&tp)));
        same(&fx, &format!("/ropes/runs/{r}/tubeN"), json!(f32s(&tn)));
    }
    let (uvs, idx) = ropes::tube_model(3);
    same(&fx, "/ropes/tube", json!({ "uvs": f32s(&uvs), "indices": u32s(&idx) }));
    let sags: Vec<f64> =
        [(0.0, 1.02), (2.5, 1.02), (3.1, 1.06), (1.0, 0.9)].iter().map(|&(d, s)| ropes::rest_sag(d, s)).collect();
    same(&fx, "/ropes/sags", nums(&sags));
    same(&fx, "/ropes/vertexCount", json!(ropes::tube_vertex_count(3)));
}

// ---- the hip lantern ------------------------------------------------------------------------------------------------

#[test]
fn lantern_swing() {
    let Some(fx) = fixture() else { return };
    let mut s = LanternSwing::default();
    let mut trace = Vec::new();
    for i in 0..240 {
        let fwd = if i < 60 {
            5.0
        } else if i < 120 {
            0.0
        } else if i < 180 {
            -3.2
        } else {
            1.1
        };
        let m = Motion {
            forward: fwd,
            side: if i % 50 < 10 { 2.0 } else { 0.0 },
            yaw_rate: if i > 200 {
                12.0
            } else if i % 70 < 5 {
                3.0
            } else {
                0.0
            },
            stride: (i < 200).then(|| (i as f64 / 40.0) % 1.0),
        };
        ls::step_lantern_swing(&mut s, if i == 100 { 0.6 } else { 1.0 / 60.0 + (i % 5) as f64 * 0.003 }, m);
        trace.push(nums(&[s.fore, s.side, s.fore_vel, s.side_vel, s.v_fore, s.v_side]));
    }
    same(&fx, "/lantern/swing/0/trace", json!(trace));
    same(&fx, "/lantern/swing/0/down", nums(&ls::lantern_swing_down(&s)));
    same(&fx, "/lantern/swing/0/matrix", nums(&ls::lantern_swing_matrix(&s).map(f64::from)));
    let mut hip = HipLantern::default();
    let mut out = Vec::new();
    for i in 0..150 {
        let yaw = (((i * 7) % 23) as f64 / 23.0) * 3.0 - 1.5 + if i > 100 { i as f64 * 0.4 } else { 0.0 };
        let mv = (i % 60 < 45).then(|| Move {
            forward: if i % 30 < 20 { 1.0 } else { 0.0 },
            strafe: if i % 25 < 8 { -1.0 } else { 0.0 },
            speed: 6.3,
        });
        let rot = hip.step(mv, yaw, 1.0 / 60.0, Some((i as f64 / 35.0) % 1.0), if i > 80 { 0.6 } else { 0.0 });
        out.push(json!(f32s(&rot)));
    }
    same(&fx, "/lantern/hip/0", json!(out));
}

// ---- the naval dressing --------------------------------------------------------------------------------------------

fn raw_flag(v: &Value) -> RawFlag {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(String::from);
    RawFlag {
        shape: s("shape"),
        field: s("field"),
        division: s("division"),
        field2: s("field2"),
        border: s("border"),
        device: s("device"),
        charge: s("charge"),
        guild: v.get("guild").and_then(|x| x.as_bool()),
    }
}
fn flag_view(f: Option<Flag>) -> Value {
    f.map_or(Value::Null, |f| json!([f.shape, f.field, f.division, f.field2, f.border, f.device, f.charge, f.guild]))
}
fn arms(v: &Value) -> Arms {
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(String::from);
    Arms {
        field: s("field").unwrap_or_default(),
        border: s("border").unwrap_or_default(),
        device: s("device").unwrap_or_default(),
        division: s("division"),
        field2: s("field2"),
        charge: s("charge"),
    }
}

#[test]
fn ship_flags() {
    let Some(fx) = fixture() else { return };
    let arm_list = [
        json!({ "field": "sable", "border": "gold", "device": "dragon" }),
        json!({ "field": "ash", "border": "gold", "device": "dragon" }),
        json!({ "field": "azure", "border": "gold", "device": "wolf", "division": "pale", "field2": "crimson", "charge": "argent" }),
        json!({ "field": "azure", "border": "gold", "device": "wolf", "charge": "gold" }),
    ];
    for (i, row) in fx["flags"]["flags"].as_array().unwrap().iter().enumerate() {
        let raw = raw_flag(&row["raw"]);
        let at = format!("/flags/flags/{i}");
        same(&fx, &format!("{at}/door"), flag_view(fl::ship_flag_of(&raw)));
        let fit = fl::fit_flag(&raw);
        same(&fx, &format!("{at}/fit"), flag_view(Some(fit.clone())));
        same(&fx, &format!("{at}/key"), json!(fl::flag_key(&raw)));
        same(&fx, &format!("{at}/code"), fl::flag_code(&raw).map_or(json!(0), |c| json!(c)));
        let code = fl::flag_code(&RawFlag::from(&fit)).unwrap().map(i64::from);
        same(&fx, &format!("{at}/back"), flag_view(fl::flag_of_code(&code)));
        let guild = RawFlag { guild: Some(true), ..RawFlag::from(&fit) };
        let flown: Vec<Value> = arm_list.iter().map(|a| flag_view(fl::flown_flag(&guild, Some(&arms(a))))).collect();
        same(&fx, &format!("{at}/flown"), json!(flown));
    }
    let codes: Vec<Value> = [
        vec![0, 0, 0, -1, -1, -1, -1],
        vec![3, 15, 7, 4, 2, 39, 3],
        vec![0, 0, 0, -1, -1, 3, -1],
        vec![0, 0, 0, -1, -1, -1, 2],
        vec![0, 16, 0, -1, -1, -1, -1],
        vec![1, 2, 1, 3, 4, 5, 6],
        vec![0, 0, 0, -1],
        vec![0, 0, 8, -1, -1, -1, -1],
    ]
    .iter()
    .map(|c| flag_view(fl::flag_of_code(c)))
    .collect();
    same(&fx, "/flags/codes", json!(codes));
    let sizes: Vec<Value> = (0..6).map(|h| json!(fl::flag_size_of(h).map(|s| nums(&s)))).collect();
    same(&fx, "/flags/sizes", json!(sizes));
}

#[test]
fn sail_cloths() {
    let Some(fx) = fixture() else { return };
    let codes: Vec<Value> = (0..258)
        .map(|n| {
            sc::sail_cloth_of_code(n)
                .map_or(Value::Null, |c| json!([c.pattern, c.second, c.arms, sc::sail_cloth_code(Some(&c))]))
        })
        .collect();
    same(&fx, "/cloth/codes", json!(codes));
    let doors: Vec<Value> = [
        (Some("plain"), None, false),
        (Some("plain"), Some(5), true),
        (Some("stripes"), Some(14), false),
        (Some("stripes"), Some(15), false),
        (Some("tartan"), None, false),
        (None, Some(3), true),
    ]
    .iter()
    .map(|&(p, s, a)| sc::sail_cloth_of(p, s, a).map_or(Value::Null, |c| json!([c.pattern, c.second, c.arms])))
    .collect();
    same(&fx, "/cloth/doors", json!(doors));
    let grids: Vec<Value> = sc::SAIL_PATTERNS
        .iter()
        .map(|p| {
            let mut bits = Vec::new();
            for y in 0..40 {
                for x in 0..40 {
                    bits.push(sc::sail_second(p, (x as f64 + 0.5) / 40.0, (y as f64 + 0.5) / 37.0) as u8);
                }
            }
            json!(fnv(&bits))
        })
        .collect();
    same(&fx, "/cloth/grids", json!(grids));
    let mut canvas = made_picture(48, 40, 9);
    for t in (5..48 * 40).step_by(13) {
        canvas.data[t * 4 + 3] = 0;
    }
    let canvas = Rgba { width: 48, height: 40, data: canvas.data };
    let e = made_picture(16, 16, 11);
    let emblem = Rgba { width: 16, height: 16, data: e.data };
    let pics: Vec<Value> = sc::SAIL_PATTERNS
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let c = SailCloth { pattern: p, second: 3, arms: i.is_multiple_of(2) };
            json!(fnv(
                &sc::cloth_picture(&canvas, [200, 40, 30], [20, 60, 180], &c, [180, 170, 150], Some(&emblem)).data
            ))
        })
        .collect();
    same(&fx, "/cloth/pictures", json!(pics));
}

fn fitting_view(l: &[Fitting]) -> Value {
    Value::Array(l.iter().map(|f| json!([f.m, num(f.x), num(f.z), f.yaw])).collect())
}

#[test]
fn deck_fittings() {
    let Some(fx) = fixture() else { return };
    let rf = |m: u32, x: f64, z: f64, yaw: Option<i64>| RawFitting { m: Some(m), x, z, yaw };
    let mut fits = vec![
        rf(41815, 1.23, -4.56, Some(3)),
        rf(41816, 1.25, -4.5, Some(1)),
        rf(41811, 0.0, 39.99, Some(-1)),
        rf(41812, 30.0, 30.0, Some(2)),
        rf(1234, 2.0, 2.0, None),
        // a turn of 2.5 is no whole number: 0
        rf(41813, -7.05, 3.15, None),
        rf(41820, f64::NAN, 0.0, None),
    ];
    for i in 0..30 {
        fits.push(rf(41815 + (i % 20), (i % 6) as f64 * 1.1 - 3.0, (i / 6) as f64 * 0.9, Some(i as i64)));
    }
    same(&fx, "/fittings/of", fitting_view(&df::fittings_of(&fits)));
    let code = df::fittings_code(&fits);
    same(&fx, "/fittings/code", json!(code));
    same(&fx, "/fittings/back", fitting_view(&df::fittings_of_code(&code)));
    let bad: Vec<Value> = [vec![1, 2, 3], vec![99, 0, 0, 0], vec![0, 10, 10, 17, 1, 0, 0, 0]]
        .iter()
        .map(|c| fitting_view(&df::fittings_of_code(c)))
        .collect();
    same(&fx, "/fittings/bad", json!(bad));
    same(&fx, "/fittings/key", json!(df::fittings_key(&fits)));
    same(&fx, "/fittings/yaw", nums(&[0, 1, 7, 15, 16, 31].map(df::yaw_degrees)));
}

#[test]
fn gun_deck() {
    let Some(fx) = fixture() else { return };
    let node = |name: &str, x: f64, carriage: Option<(f64, f64)>| DeckNode { name: name.into(), carriage, local_x: x };
    let nodes = [
        node("GunStarboard0", 3.06, None),
        node("GunStarboard1", 3.06, Some((2.5, 3.9))),
        node("GunStarboard3", 3.5, None),
        node("GunportStarboard0", 0.0, None),
        node("GunportStarboard1", 0.0, None),
        node("GunPort0", -3.06, None),
        node("GunportPort0", 0.0, None),
        node("Mast", 0.0, None),
    ];
    let mut deck = GunDeck::default();
    deck.set_boat(1, &nodes);
    let read = |deck: &GunDeck| {
        let r = deck.read(1).unwrap();
        let side = |b: &dfo_scene::naval::gun_deck::Battery| {
            json!([nums(&b.guns.iter().flatten().copied().collect::<Vec<f64>>()), b.lids])
        };
        json!([side(&r.starboard), side(&r.port)])
    };
    let mut now = 0.0;
    let mut trace = Vec::new();
    for i in 0..160 {
        now += if i == 90 { 0.5 } else { 1.0 / 30.0 };
        if i == 5 {
            deck.lay(1, Side::Starboard, now);
        }
        if i == 20 {
            deck.fired(1, Side::Starboard, 1, now);
        }
        if i == 21 {
            deck.fired(1, Side::Port, 0, now);
        }
        if i == 22 {
            deck.fired(1, Side::Starboard, 7, now);
        }
        let boats: &[u64] = if i < 30 { &[1] } else { &[] };
        deck.step(boats, now);
        if i == 150 {
            deck.lay(1, Side::Port, now);
            deck.step(&[1], now + 0.1);
            deck.clear();
        }
        trace.push(read(&deck));
    }
    same(&fx, "/guns/trace", json!(trace));
    same(&fx, "/guns/recoils", nums(&[-1.0, 0.0, 0.05, 0.12, 0.5, 1.3, 2.32, 3.0, f64::NAN].map(recoil_at)));
}

// ---- the travel view ------------------------------------------------------------------------------------------------

#[derive(Clone)]
struct G(&'static str, f64);
impl Near for G {
    fn key(&self) -> &str {
        self.0
    }
    fn d(&self) -> f64 {
        self.1
    }
}

#[test]
fn travel_dungeons() {
    let Some(fx) = fixture() else { return };
    let mut grows = Vec::new();
    for h in [0.0, -1.0, f64::NAN, 0.58, 1.0, 2.0, 10.0, 24.0, 30.0, 100.0, f64::INFINITY] {
        for b in [0.0, 0.25, 1.0, 2.0, f64::NAN] {
            grows.push(tv::ow_dungeon_grow(h, b));
        }
    }
    same(&fx, "/travel/grows", nums(&grows));
    let local: [f32; 16] = [0.9, 0.1, 0.0, 0.0, -0.1, 0.9, 0.2, 0.0, 0.0, -0.2, 1.0, 0.0, 120.5, 3.25, -88.75, 1.0];
    let grown: Vec<Value> = [
        ([0.0, 0.0, 0.0, 10.0, 8.0, 6.0], [1.0, 2.0, 3.0], 2.5),
        ([-4.0, -1.0, 2.0, 4.0, 9.0, 7.0], [1500.25, -3.0, 920.0], 12.0),
    ]
    .iter()
    .map(|(bx, at, g)| nums(&tv::grown_model_matrix(&local, bx, *at, *g).map(f64::from)))
    .collect();
    same(&fx, "/travel/grown", json!(grown));
    let set = [G("c", 5.0), G("a", 5.0), G("b", 1.0), G("z", 9.0), G("y", 0.5)];
    same(&fx, "/travel/modelSet", json!(tv::dungeon_model_set(&set, 3).iter().map(|g| g.0).collect::<Vec<_>>()));
    let mut started = Vec::new();
    let all = tv::dungeon_model_set(&set, tv::TV_DUNGEON_MODELS_MAX);
    let loads = tv::start_dungeon_loads(&all, |k| k == "y", true, |g| started.push(g.0), 2);
    same(&fx, "/travel/loads", json!(loads));
    same(&fx, "/travel/started", json!(started));
    let mesh = |id: u32| -> Option<MeshInfo> {
        let (a, r, plane, tris) = match id {
            100 => (56, 0, false, 40),
            101 => (74, 1, true, 90),
            102 => (331, 2, true, 10),
            103 => (156, 0, true, 120),
            104 => (456, 0, true, 5),
            _ => return None,
        };
        Some(MeshInfo { subs: vec![SubMeshDoor { archive: a, record: r, has_plane: plane }], total_triangles: tris })
    };
    let placed = |id: u32, x: f32, enhanced_only: bool| Placed {
        model_id: id,
        matrix: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, 0.0, 2.0, 1.0],
        enhanced_only,
    };
    let block = |ox: f64, oz: f64, models: Vec<Placed>| LaidBlock { origin_x: ox, origin_z: oz, models };
    let blocks = [
        vec![
            block(0.0, 0.0, vec![placed(100, 1.0, false), placed(101, 2.0, false), placed(999, 3.0, false)]),
            block(4096.0, 0.0, vec![placed(103, 4.0, true), placed(102, 5.0, false)]),
        ],
        vec![block(0.0, 4096.0, vec![placed(101, 1.0, false), placed(103, 2.0, false), placed(100, 3.0, false)])],
        vec![block(0.0, 0.0, vec![placed(104, 9.0, false)])],
    ];
    let mut entrance = Vec::new();
    for b in &blocks {
        for enhanced in [true, false] {
            let e = tv::dungeon_entrance_model(b, 8192.0, -4096.0, mesh, enhanced);
            entrance.push(e.map_or(Value::Null, |e| json!([e.model_id, nums(&e.local.map(f64::from)), e.entrance])));
        }
    }
    same(&fx, "/travel/entrance", json!(entrance));
}

// ---- the lockpick and the studio ------------------------------------------------------------------------------------

#[test]
fn lockpick_picture() {
    let Some(fx) = fixture() else { return };
    let p = lockpick_art();
    same(&fx, "/lockpick", json!({ "width": p.width, "height": p.height, "colors": fnv(&p.colors) }));
}

#[test]
fn studio_names() {
    let Some(fx) = fixture() else { return };
    let files: Vec<Value> = fx["studio"]["paths"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            studio_file(p.as_str().unwrap()).map_or(Value::Null, |e| {
                json!([
                    e.artist,
                    e.label,
                    e.entry.archive,
                    e.entry.record,
                    e.entry.frame,
                    e.entry.map,
                    e.entry.dye,
                    e.key
                ])
            })
        })
        .collect();
    same(&fx, "/studio/files", json!(files));
    let list: Vec<String> = ["z/38181_1-0.png", "a/38181_1-0--b.png", "m/7_1-0.png", "b/nope.png", "Z/7_1-0.png"]
        .map(String::from)
        .to_vec();
    same(&fx, "/studio/list", json!(studio_entries(&list).iter().map(|e| e.path.clone()).collect::<Vec<_>>()));
}
