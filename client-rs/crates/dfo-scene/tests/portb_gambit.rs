//! King's Gambit on the cloth (`dfo_scene::gambit_draw`) against src/render/gambitTableDraw.js
//! (conformance/portb-scene/gambit.mjs): the atlases' keys and UVs, the painters' canvas calls, the models' hashes,
//! gambitPieceDraws, facingMatrix and createGambitTableDraw's frames as one stream of renderer calls. Skips without
//! the fixture.

mod sdcommon;

use std::collections::HashMap;
use std::path::PathBuf;

use dfo_scene::gambit::{gambit_places, GambitPlaces};
use dfo_scene::gambit_draw::canvas::Ctx;
use dfo_scene::gambit_draw::frame::{Cmd, Float, GambitScene, GambitTableDraw, MeshKey, Motion, Shot};
use dfo_scene::gambit_draw::models::{
    disc_model, fx_quad_model, gambit_plate_model, mat_model, spikes_model, stone_model,
};
use dfo_scene::gambit_draw::paint::{paint_gambit_fx, paint_gambit_mat, Hazard, LookPiece, MatLook};
use dfo_scene::gambit_draw::poses::{facing_matrix, gambit_piece_draws, Fall, Pile, Pose, Thrown};
use dfo_scene::gambit_draw::{
    gambit_atlas_cell, gambit_atlas_h, gambit_atlas_keys, gambit_cell_uv, gambit_fx_uv, gambit_record_name, PieceKind,
    Remap, GAMBIT_FX_KEYS,
};
use dfo_scene::mesh::ModelMesh;
use sdcommon::{eq, f32s, first_diff};
use serde_json::{json, Value};

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/portb-scene/gambit.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).expect("fixture is JSON")),
        Err(_) => {
            eprintln!("no fixture portb-scene/gambit.json: run `node conformance/portb-scene.fixture.mjs`; skipped");
            None
        }
    }
}

fn same(what: &str, got: &Value, want: &Value) {
    assert!(eq(got, want), "{what}: {}", first_diff(String::new(), got, want).unwrap_or_default());
}

fn model(m: &ModelMesh) -> Value {
    let u32s = |v: &[u32]| sdcommon::u32s(v);
    json!({
        "positions": f32s(&m.positions),
        "normals": f32s(&m.normals),
        "uvs": f32s(&m.uvs),
        "indices": u32s(&m.indices),
        "vertices": m.positions.len() / 3,
        "subMeshes": m.draws.iter().map(|d| json!(["kings-gambit", gambit_record_name(d.record), d.start_index, d.index_count / 3])).collect::<Vec<_>>(),
    })
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn pair(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}
fn cell(v: &Value) -> [i32; 2] {
    [v[0].as_i64().unwrap() as i32, v[1].as_i64().unwrap() as i32]
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

fn places(c: &Value) -> GambitPlaces {
    gambit_places(v3(&c[0]), f(&c[1]), v3(&c[2]), c[3].as_bool().unwrap())
}

fn look(v: &Value) -> MatLook {
    let cells = |k: &str| v[k].as_array().map_or(Vec::new(), |a| a.iter().map(cell).collect());
    MatLook {
        layout: v["layout"].as_str().unwrap().into(),
        tiles: v["tiles"].as_array().map(|a| a.iter().map(|x| x.as_i64().unwrap()).collect()),
        hazards: v["hazards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|h| Hazard {
                col: h["col"].as_i64().unwrap() as i32,
                row: h["row"].as_i64().unwrap() as i32,
                kind: h["kind"].as_str().unwrap().into(),
                active: h["active"].as_bool().unwrap(),
            })
            .collect(),
        pieces: v["pieces"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| LookPiece {
                id: p["id"].as_i64().unwrap(),
                side: p["side"].as_u64().unwrap() as u32,
                col: p["col"].as_i64().unwrap() as i32,
                row: p["row"].as_i64().unwrap() as i32,
                king: p["king"].as_bool().unwrap_or(false),
                unit: p["unit"].as_i64().unwrap_or(0),
                hp: p["hp"].as_f64(),
                max_hp: p["maxHp"].as_f64(),
            })
            .collect(),
        selected: v["selected"].as_i64(),
        lit: cells("lit"),
        range: cells("range"),
        targets: v["targets"].as_array().map_or(Vec::new(), |a| a.iter().map(|x| x.as_i64().unwrap()).collect()),
        cursor: v["cursor"].as_array().map(|_| cell(&v["cursor"])),
        staged: v["staged"].as_object().map(|o| [o["col"].as_i64().unwrap() as i32, o["row"].as_i64().unwrap() as i32]),
    }
}

fn pose(p: &Value) -> Pose {
    let opt = |k: &str| p[k].as_array().map(|_| pair(&p[k]));
    Pose {
        id: p["id"].as_i64().unwrap(),
        kind: PieceKind {
            side: p["side"].as_u64().unwrap() as u32,
            king: p["king"].as_bool().unwrap(),
            unit: p["unit"].as_i64().unwrap(),
        },
        at: pair(&p["at"]),
        shake: opt("shake"),
        tip: opt("tip"),
        hp: f(&p["hp"]),
        max_hp: f(&p["maxHp"]),
        flash: p["flash"].as_bool().unwrap_or(false),
        glow: p["glow"].as_bool().unwrap_or(false),
        pile: p["pile"].as_object().map(|o| Pile { at: pair(&o["at"]), index: f(&o["index"]), k: f(&o["k"]) }),
        fall: p["fall"].as_object().map(|o| Fall { dir: pair(&o["dir"]), k: f(&o["k"]) }),
        thrown: p["thrown"].as_object().map(|o| Thrown { from: pair(&o["from"]), k: f(&o["k"]) }),
    }
}

fn remap_name(r: Option<Remap>) -> Value {
    r.map_or(Value::Null, |r| json!(gambit_record_name(r.record())))
}

#[test]
fn keys_uvs_and_paint_calls_match_the_js() {
    let Some(fx) = fixture() else { return };
    same("atlas keys", &json!(gambit_atlas_keys()), &fx["atlasKeys"]);
    same("atlas h", &json!(gambit_atlas_h()), &fx["atlasH"]);
    let cells: Vec<Value> =
        ["u4", "k2", "back", "nope"].iter().map(|k| json!([k, gambit_cell_uv(gambit_atlas_cell(k))])).collect();
    same("cell uv", &json!(cells), &fx["cellUv"]);
    let fxuv: Vec<Value> =
        GAMBIT_FX_KEYS.iter().flat_map(|k| [0.0, 0.05, 0.1].map(|i| json!([k, i, gambit_fx_uv(k, i)]))).collect();
    same("fx uv", &json!(fxuv), &fx["fxUv"]);
    let mut c = Ctx::new();
    paint_gambit_fx(&mut c);
    same("fx calls", &c.to_json(), &fx["fxOps"]);
    for (i, l) in fx["looks"].as_array().unwrap().iter().enumerate() {
        let mut c = Ctx::new();
        paint_gambit_mat(&mut c, &look(l));
        same(&format!("mat calls {i}"), &c.to_json(), &fx["matOps"][i]);
    }
}

#[test]
fn models_and_poses_match_the_js() {
    let Some(fx) = fixture() else { return };
    let tiles: Vec<i64> = fx["tiles"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
    let poses: Vec<Pose> = fx["poses"].as_array().unwrap().iter().map(pose).collect();
    for (i, pc) in fx["placesCases"].as_array().unwrap().iter().enumerate() {
        let p = places(pc);
        let want = &fx["models"][i];
        same("flat mat", &model(&mat_model(&p, None)), &want["matFlat"]);
        same("mat", &model(&mat_model(&p, Some(&tiles))), &want["mat"]);
        same("stone", &stone_model(&p, &tiles).as_ref().map_or(Value::Null, model), &want["stone"]);
        let draws: Vec<Value> = gambit_piece_draws(&p, &poses, Some(2))
            .iter()
            .map(|d| {
                json!({
                    "id": d.piece.id,
                    "plate": d.plate,
                    "disc": d.disc,
                    "bar": d.bar.map(|b| json!({"at": b.at, "width": b.width, "share": b.share})),
                    "remap": remap_name(d.remap),
                })
            })
            .collect();
        same(&format!("piece draws {i}"), &json!(draws), &fx["pieceDraws"][i]);
    }
    let pm = &fx["pieceModels"];
    for d in pm["discs"].as_array().unwrap() {
        same("disc", &model(&disc_model(d[0].as_str().unwrap())), &d[1]);
    }
    for q in pm["quads"].as_array().unwrap() {
        same("quad", &model(&fx_quad_model(q[0].as_str().unwrap(), q[1].as_bool().unwrap())), &q[2]);
    }
    same("spikes", &model(&spikes_model()), &pm["spikes"]);
    for q in pm["plates"].as_array().unwrap() {
        same("plate", &model(&gambit_plate_model(q[0].as_str().unwrap())), &q[1]);
    }
    for c in fx["facing"].as_array().unwrap() {
        let m = facing_matrix(v3(&c[0]), v3(&c[1]), f(&c[2]), f(&c[3]), c[4].as_bool().unwrap());
        same("facing", &json!(m), &c[5]);
    }
}

#[test]
fn frames_match_the_js() {
    let Some(fx) = fixture() else { return };
    let p = places(&fx["placesCases"][0]);
    let poses: Vec<Pose> = fx["poses"].as_array().unwrap().iter().map(pose).collect();
    let mut draw = GambitTableDraw::new();
    let mut ids: HashMap<MeshKey, usize> = HashMap::new();
    let mut next = 0;
    let mut stream = |cmds: Vec<Cmd>| -> Value {
        let rows: Vec<Value> = cmds
            .into_iter()
            .map(|c| match c {
                Cmd::Upload { record, width, height, cutout, .. } => {
                    json!(["upload", gambit_record_name(record), width, height, cutout])
                }
                Cmd::Release(r) => json!(["release", gambit_record_name(r)]),
                Cmd::Make(k, m) => {
                    ids.insert(k, next);
                    next += 1;
                    json!([
                        "make",
                        next - 1,
                        m.positions.len() / 3,
                        gambit_record_name(m.draws[0].record),
                        f32s(&m.positions)
                    ])
                }
                Cmd::Destroy(k) => json!(["destroy", ids[&k]]),
                Cmd::Draw(k, m, r) => json!(["draw", ids[&k], m, remap_name(r), true]),
            })
            .collect();
        Value::Array(rows)
    };
    for (i, s) in fx["scenes"].as_array().unwrap().iter().enumerate() {
        let motion = s["poses"].as_object().map(|m| Motion {
            pieces: Some(poses.clone()),
            floats: m["floats"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| Float { at: pair(&x["at"]), text: x["text"].as_str().unwrap().into(), rise: f(&x["rise"]) })
                .collect(),
            shots: m["shots"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| Shot { from: pair(&x["from"]), to: pair(&x["to"]), k: f(&x["k"]) })
                .collect(),
        });
        let scene = GambitScene {
            places: p.clone(),
            look: look(&s["look"]),
            crowns: [s["crowns"][0].as_u64().unwrap() as u32, s["crowns"][1].as_u64().unwrap() as u32],
            motion,
            eye: s["eye"].as_array().map(|_| v3(&s["eye"])),
            now: f(&s["now"]),
        };
        let got = stream(draw.draw(&scene, &mut |_| None));
        same(&format!("frame {i}"), &got, &fx["frames"][i]);
    }
    same("destroyed", &stream(draw.destroy()), &fx["destroyed"]);
}
