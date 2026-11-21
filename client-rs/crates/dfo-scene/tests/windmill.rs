//! Kamer's windmills (`dfo_scene::windmill`) against conformance/assets/windmill.mjs: every mesh, skin, placement and
//! moving part.

mod sdcommon;

use dfo_scene::windmill::*;
use sdcommon::{fixture, model, same};
use serde_json::{json, Value};

/// JSON's numbers as the JS writes an f32 that came from a decimal literal: the shortest decimal that rounds back.
fn n(v: f32) -> Value {
    json!(v.to_string().parse::<f64>().unwrap())
}

#[test]
fn windmill_matches_js() {
    let Some(want) = fixture("windmill") else { return };
    let meshes: Vec<Value> = [
        ("ROTOR", &ROTOR),
        ("BODY", &BODY),
        ("MACHINERY", &MACHINERY),
        ("PLANK_GEAR", &PLANK_GEAR),
        ("ROLLER", &ROLLER),
    ]
    .iter()
    .map(|(k, m)| {
        let b: Vec<Value> = m.bounds.0.iter().chain(m.bounds.1.iter()).map(|&v| n(v)).collect();
        json!([k, model(&m.model_mesh()), m.flat_axis.map(String::from), b])
    })
    .collect();
    same("meshes", &json!(meshes), &want["meshes"]);
    same("slots", &json!([SKIN_WALLS, SKIN_ROOF]), &want["slots"]);
    let skins: Vec<Value> = CLIMATE_SKINS
        .iter()
        .map(|s| {
            json!([
                s.base,
                s.name,
                s.walls[0],
                s.walls[1],
                s.roof[0],
                s.roof[1],
                s.winter_walls[0],
                s.winter_walls[1],
                s.winter_roof[0],
                s.winter_roof[1]
            ])
        })
        .collect();
    same("skins", &json!(skins), &want["skins"]);
    let places: Vec<Value> = PLACEMENTS
        .iter()
        .map(|p| {
            let b = &p.building;
            json!([p.block, p.sub_x, p.sub_z, p.sub_rot, p.x, p.y, p.z, p.rot_y, b.model_id, b.x, b.y, b.z, b.rot_y])
        })
        .collect();
    same("placements", &json!(places), &want["placements"]);
    same("machinery", &json!(MACHINERY_MODEL_ID), &want["machinery"]);
    let kids: Vec<Value> = MACHINERY_CHILDREN
        .iter()
        .map(|c| {
            let mesh = if std::ptr::eq(c.mesh, &PLANK_GEAR) { "PLANK_GEAR" } else { "ROLLER" };
            let mut v = vec![json!(c.name), json!(mesh)];
            v.extend(c.position.iter().chain(c.rotation.iter()).map(|&x| n(x)));
            v.extend([json!(c.axis.to_string()), n(c.deg_per_sec), json!(c.loops_sound), json!(c.collider)]);
            Value::Array(v)
        })
        .collect();
    same("children", &json!(kids), &want["children"]);
}
