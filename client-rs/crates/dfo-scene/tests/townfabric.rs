//! A town's fabric model (`dfo_scene::makers::town_fabric`) against conformance/assets/townfabric.mjs: the made plan
//! from the fixture built in four styles, with and without made pieces and a lift by block, hash for hash.

mod sdcommon;

use dfo_scene::makers::meshkit::MeshBuilder;
use dfo_scene::makers::town_fabric::{town_fabric_model, Edge, FabricPlan, Prop};
use dfo_scene::mesh::ModelMesh;
use sdcommon::{fixture, model, same};
use serde_json::{json, Value};

fn edges(v: &Value) -> Vec<Edge> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|e| Edge {
            inner: e["inner"].as_i64().unwrap(),
            outer: e["outer"].as_i64().unwrap(),
            dir: e["dir"].as_u64().unwrap() as usize,
        })
        .collect()
}

fn bytes(v: &Value) -> Vec<u8> {
    v.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect()
}

fn plan_of(p: &Value) -> FabricPlan {
    FabricPlan {
        w: p["W"].as_i64().unwrap(),
        h: p["H"].as_i64().unwrap(),
        kind: bytes(&p["kind"]),
        under: bytes(&p["under"]),
        fences: edges(&p["fences"]),
        gates: edges(&p["gates"]),
        walls: edges(&p["walls"]),
        props: p["props"]
            .as_array()
            .unwrap()
            .iter()
            .map(|q| Prop { cell: q["cell"].as_i64().unwrap(), dir: q["dir"].as_u64().unwrap() as usize })
            .collect(),
    }
}

fn made_box(tex: [u32; 2], c: [f64; 3], s: [f64; 3]) -> ModelMesh {
    let mut mb = MeshBuilder::new();
    mb.box_(tex, c, s, 1.0);
    mb.build().into_mesh()
}

#[test]
fn town_fabric_matches_js() {
    let Some(want) = fixture("townfabric") else { return };
    let plan = plan_of(&want["plan"]);
    let fence = made_box([67, 1], [0.0, 0.6, 0.0], [3.0, 1.2, 0.2]);
    let crate_ = made_box([67, 2], [0.0, 0.3, 0.0], [0.6, 0.6, 0.6]);
    let pieces = |id: u32| match id {
        41206 => Some(fence.clone()),
        41818 => Some(crate_.clone()),
        _ => None,
    };
    let none = |_: u32| None;
    let lift = |bx: i64, by: i64| bx as f64 * 0.5 + by as f64 * 0.25;
    let cases: [(&str, bool, bool, bool); 4] = [
        ("imperial", true, false, false),
        ("granite", true, true, true),
        ("planks", false, true, false),
        ("sandstone", false, true, true),
    ];
    let models: Vec<Value> = cases
        .iter()
        .map(|&(style, cobbles, classic, lifted)| {
            let classic: &dyn Fn(u32) -> Option<ModelMesh> = if classic { &pieces } else { &none };
            let lift: Option<&dyn Fn(i64, i64) -> f64> = if lifted { Some(&lift) } else { None };
            model(&town_fabric_model(&plan, style, cobbles, classic, lift))
        })
        .collect();
    same("models", &json!(models), &want["models"]);
}
