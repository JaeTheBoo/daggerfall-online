//! A fabric building's yard (`dfo_scene::makers::imperial_backyards`) against conformance/assets/imperialbackyards.mjs:
//! every building of a few cells, from its door and from its record's origin (the JS's own, carried in the fixture).

mod sdcommon;

use dfo_scene::makers::fabric::fabric_cell;
use dfo_scene::makers::imperial_backyards::{fabric_backyard, Backyard};
use sdcommon::{f64s, fixture, same};
use serde_json::{json, Value};

fn yard(y: Option<Backyard>) -> Value {
    y.map_or(Value::Null, |y| json!(f64s(&[y.lot[0], y.lot[1], y.lot[2], y.lot[3], y.turn])))
}
fn p2(v: &Value) -> [f64; 2] {
    [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()]
}

#[test]
fn imperial_backyards_match_the_js() {
    let Some(want) = fixture("imperialbackyards") else { return };
    let rows = want.as_array().expect("rows");
    assert!(!rows.is_empty());
    for (i, w) in rows.iter().enumerate() {
        let (r, c) = (w["r"].as_i64().unwrap() as i32, w["c"].as_i64().unwrap() as i32);
        let key = w["key"].as_u64().unwrap() as u32;
        let edge = w["edge"].as_u64().unwrap() as usize;
        let cell = fabric_cell(r, c);
        let p = cell.plots.iter().find(|p| p.key == key).expect("the building's plot");
        same(&format!("{i} door"), &yard(fabric_backyard(p, edge, p2(&w["at"]))), &w["door"]);
        same(&format!("{i} record"), &yard(fabric_backyard(p, edge, p2(&w["origin"]))), &w["record"]);
    }
}
