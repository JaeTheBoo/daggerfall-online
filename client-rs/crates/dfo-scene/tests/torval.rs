//! Torval's landmarks (`dfo_scene::makers::torval`) against conformance/assets/torval.mjs: each model as built and as
//! the model door serves it, the palace's door, the estate's beds and the walls' towers, hash for hash.

mod sdcommon;

use dfo_scene::makers::capital_model;
use dfo_scene::makers::torval::{build, estate_beds, mane_palace_doors, torval_towers, TORVAL_WALL};
use sdcommon::{f64s, fixture, model, same};
use serde_json::{json, Value};

const IDS: [u32; 5] = [910150, 910151, 910152, 910153, 910154];

#[test]
fn torval_matches_js() {
    let Some(want) = fixture("torval") else { return };
    let built: Vec<Value> = IDS.iter().map(|&id| json!([id, model(&build(id).unwrap().build().into_mesh())])).collect();
    same("built", &json!(built), &want["built"]);
    let served: Vec<Value> =
        IDS.iter().map(|&id| json!([id, model(&capital_model(id).unwrap().into_mesh())])).collect();
    same("served", &json!(served), &want["served"]);
    let d = &mane_palace_doors()[0];
    let mut door = vec![json!(d.index), json!(d.door_type as u32)];
    door.extend([d.vert0, d.vert1, d.vert2, d.normal].iter().flatten().map(|v| json!(v)));
    same("door", &json!(door), &want["door"]);
    same("beds", &json!(f64s(&estate_beds().concat())), &want["beds"]);
    same("towers", &json!(f64s(&torval_towers(&TORVAL_WALL).concat())), &want["towers"]);
}

#[test]
fn every_bed_has_its_mirror() {
    let beds = estate_beds();
    assert!(!beds.is_empty());
    for [x, z, w, d] in &beds {
        assert!(beds.iter().any(|b| b[0] == -x && b[1] == *z && b[2] == *w && b[3] == *d));
    }
}
