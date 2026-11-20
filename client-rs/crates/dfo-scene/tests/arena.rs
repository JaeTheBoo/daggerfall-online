//! The colosseum (`dfo_scene::arena`) against conformance/assets/arena.mjs: Kamer's half, each classic piece, the
//! composed model, its stair runs and ramps, the seal, the plaques and the plaque row off a made-up room's rays.

mod sdcommon;

use std::path::PathBuf;

use dfo_assets::arch3d::Arch3dFile;
use dfo_scene::arena::floor as fl;
use dfo_scene::arena::model as a;
use dfo_scene::arena::plaques::{hall_plaque_plan, plaque_model};
use dfo_scene::mesh::{model_mesh, ModelMesh};
use dfo_scene::sd::pixel_kit::rng;
use sdcommon::{f64s, fixture, model, same};
use serde_json::{json, Value};

/// arena.mjs roomRay.
fn room_ray(o: [f64; 3], d: [f64; 3], max: f64) -> f64 {
    let mut best = f64::INFINITY;
    let mut hit = |t: f64, ok: bool| {
        if t > 1e-9 && t < best && ok {
            best = t;
        }
    };
    if d[1] != 0.0 {
        hit((0.0 - o[1]) / d[1], true);
    }
    for x in [-3.0, 4.0] {
        if d[0] != 0.0 {
            hit((x - o[0]) / d[0], true);
        }
    }
    if d[2] != 0.0 {
        hit((-6.0 - o[2]) / d[2], true);
        let t5 = (5.0 - o[2]) / d[2];
        let x5 = o[0] + d[0] * t5;
        hit(t5, !((1.0..=2.0).contains(&x5)));
        hit((9.0 - o[2]) / d[2], true);
    }
    if best <= max {
        best
    } else {
        f64::INFINITY
    }
}

/// arena.mjs tiers.
fn tiers(x: f64, z: f64) -> Option<f64> {
    let r = dfo_hypot(x, z);
    if r < 21.0 {
        return None;
    }
    if r > 36.0 {
        return Some(20.0);
    }
    Some(5.5 + ((r - 21.0) / 1.5).floor() * 0.6 + if dfo_scene::makers::js::sin(x * 0.3) > 0.95 { 3.0 } else { 0.0 })
}

/// V8's Math.hypot for two (scaled, compensated) - mesh::js_hypot is the crate's own.
fn dfo_hypot(x: f64, z: f64) -> f64 {
    let max = x.abs().max(z.abs());
    if max == 0.0 {
        return 0.0;
    }
    let (mut sum, mut comp) = (0f64, 0f64);
    for v in [x, z] {
        let n = v.abs() / max;
        let summand = n * n - comp;
        let pre = sum + summand;
        comp = (pre - sum) - summand;
        sum = pre;
    }
    sum.sqrt() * max
}

fn block_rows(b: &dfo_assets::blocks::RdbBlock) -> Value {
    let models: Vec<Value> =
        b.model_reference_list.iter().map(|m| json!([m.model_id, m.model_id_num, m.description])).collect();
    let objects: Vec<Value> = b.object_root_list[0]
        .rdb_objects
        .as_ref()
        .unwrap()
        .iter()
        .map(|o| {
            let r = &o.resources;
            json!([
                o.object_type,
                o.position,
                o.index,
                o.x_pos,
                o.y_pos,
                o.z_pos,
                r.model_resource.model_index,
                r.model_resource.x_rotation,
                r.model_resource.y_rotation,
                r.model_resource.z_rotation,
                r.flat_resource.texture_archive,
                r.flat_resource.texture_record,
                r.light_resource.radius
            ])
        })
        .collect();
    json!({ "models": models, "objects": objects })
}

/// src/world/arena/arenaCity.js arenaGroundTiles (the city's flagstone, its lay hashed off the tile).
fn ground_tiles() -> Vec<fl::Tile> {
    let mut out = Vec::new();
    for y in 0u32..16 {
        for x in 0u32..16 {
            let h = x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663);
            out.push(fl::Tile { record: 46, rotated: (h >> 3) & 1 == 1, flipped: (h >> 7) & 1 == 1 });
        }
    }
    out
}

fn floor_part() -> Value {
    use fl::{Arrive, Banner, Banners};
    let b = fl::arena_block_json();
    let c = fl::floor_centre(b);
    let (ground, from) = fl::arena_ground_model(&ground_tiles(), c);
    let mut g = model(&ground);
    g["colliderOnlyFrom"] = json!(from);
    let doors: Vec<f64> = fl::arena_exit_doors(c)
        .iter()
        .flat_map(|d| d.matrix.iter().chain(&d.centre).chain(&d.size).chain(&d.normal).copied().collect::<Vec<_>>())
        .collect();
    let rows =
        |s: &[fl::Seat]| -> Vec<f64> { s.iter().flat_map(|q| [q.x, q.y, q.z, f64::from(u8::from(q.best))]).collect() };
    let seats = fl::crowd_seats(tiers, 1.15);
    let coarse = fl::crowd_seats(tiers, 2.3);
    let picked: Vec<f64> = fl::pick_seats(&seats, 40, rng(5)).iter().flat_map(|q| [q.x, q.y, q.z]).collect();
    json!({
        "centre": c,
        "groundUp": fl::city_ground_up(),
        "blocks": [
            block_rows(&fl::arena_floor_block(Arrive::Ladder, b, None)),
            block_rows(&fl::arena_floor_block(Arrive::Watch, b, None)),
            block_rows(&fl::arena_floor_block(Arrive::Rival, b, Some(Banners { west: Some(Banner::Red), east: Some(Banner::Blue) }))),
            block_rows(&fl::arena_floor_block(Arrive::Ladder, b, Some(Banners { west: Some(Banner::Blue), east: None }))),
        ],
        "ground": g,
        "doors": f64s(&doors),
        "seats": { "n": seats.len(), "all": rows(&seats) },
        "coarse": { "n": coarse.len(), "all": rows(&coarse) },
        "picked": picked,
    })
}

#[test]
fn arena_floor_matches_js() {
    let Some(want) = fixture("arena") else { return };
    same("floor", &floor_part(), &want["floor"]);
}

#[test]
fn colosseum_matches_js() {
    let Some(want) = fixture("arena") else { return };
    let Some(arena2) = dfo_assets::arena2_path() else { return };
    let vendor = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/daggerfall-arena/Models");
    let index: Value = serde_json::from_str(&std::fs::read_to_string(vendor.join("864102.json")).unwrap()).unwrap();
    let bin = std::fs::read(vendor.join("864102.bin")).unwrap();
    let arch_bytes = std::fs::read(arena2.join("ARCH3D.BSA")).unwrap();
    let mut arch = Arch3dFile::new(&arch_bytes).unwrap();
    let mut classic_of = |id: u32| -> Option<ModelMesh> {
        Some(model_mesh(&arch.mesh(arch.record_index(id)?).ok()?, |_, _| (1.0, 1.0)))
    };

    let t: Vec<f64> = (0..8).flat_map(|t| a::piece_transform([1.5, -2.0, 0.25], t)).collect();
    same("transforms", &json!(f64s(&t)), &want["transforms"]);
    same("half", &model(&a::decode_arena_model(&index, &bin)), &want["half"]);
    for (k, p) in a::arena_pieces(&index).iter().enumerate() {
        let got = classic_of(p.model).map_or(Value::Null, |c| model(&a::arena_piece_model(&c, p)));
        same(&format!("piece {k}"), &got, &want["pieces"][k]);
    }
    let whole = a::build_arena_model(&index, &bin, &mut classic_of);
    same("whole", &model(&whole), &want["whole"]);
    let (ramped, from, runs) = a::with_stair_ramps(&whole);
    let mut r = model(&ramped);
    r["colliderOnlyFrom"] = json!(from);
    r["stairRuns"] = json!(runs);
    same("ramped", &r, &want["ramped"]);
    let runs: Vec<Value> = a::arena_stair_runs(&whole)
        .iter()
        .map(|r| {
            let n: Vec<f64> = r.nosings.iter().flat_map(|q| [q.s, q.y]).collect();
            json!({ "head": f64s(&[r.up[0], r.up[1], r.side[0], r.side[1], r.t0, r.t1, r.foot]), "nosings": f64s(&n) })
        })
        .collect();
    same("runs", &json!(runs), &want["runs"]);
    let (sealed, st) = a::seal_arena_seams(&whole);
    let mut s = model(&sealed);
    s["stats"] = json!({ "tjunctions": st.tjunctions, "cut": st.cut, "sunk": st.sunk, "dropped": st.dropped, "welded": st.welded });
    same("sealed", &s, &want["sealed"]);
    same("plaque", &model(&plaque_model(true)), &want["plaque"]);
    same("bare", &model(&plaque_model(false)), &want["bare"]);
    let ats = [[0.0, 1.0, 0.0], [3.5, 1.2, 4.6], [1.5, 0.4, 3.9], [-2.5, 2.0, -5.5], [0.0, -1.0, 0.0]];
    let maxes = [10, 3, 6, 10, 2];
    for (k, at) in ats.iter().enumerate() {
        let got = hall_plaque_plan(*at, room_ray, maxes[k]).map_or(Value::Null, |p| {
            let v: Vec<f64> =
                p.plaques.iter().flat_map(|q| [q.pos[0], q.pos[1], q.pos[2], q.yaw_deg, q.k as f64]).collect();
            json!({ "floor": p.floor, "wall": p.wall, "plaques": f64s(&v), "n": p.plaques.len() })
        });
        same(&format!("plan {k}"), &got, &want["plans"][k]);
    }
}
