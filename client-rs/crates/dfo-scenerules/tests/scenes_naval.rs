//! The sea's scene rules against the JS: conformance/fixtures/scenerules/scenes_naval.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::naval::*;
use serde_json::{json, Value};

fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}
fn ship(v: &Value) -> SeaShip {
    SeaShip {
        state: v["state"].as_str().unwrap().into(),
        mode: v["mode"].as_str().unwrap().into(),
        lashed: v["lashed"].as_bool().unwrap(),
        pos: v3(&v["pos"]).unwrap(),
    }
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap()
}

#[test]
fn naval_matches_js() {
    check("scenes_naval.json", 1000, |name, a| match name {
        "bearingWords" => json!(bearing_words(f(&a[0]))),
        "lineOver" => line_over(v3(&a[0]).unwrap(), v3(&a[1]).unwrap(), f(&a[2]))
            .map_or(Value::Null, |l| json!(l.iter().map(|p| p.map(num).to_vec()).collect::<Vec<_>>())),
        "idSalt" => json!(id_salt(a[0].as_str())),
        "watchesFar" => json!(watches_far(&ship(&a[0]), v3(&a[1]), b(&a[2]))),
        "hullKept" => json!(hull_kept(&ship(&a[0]), b(&a[1]), b(&a[2]), b(&a[3]), b(&a[4]))),
        "dueOnHull" => {
            let (h, s) = due_on_hull(f(&a[0]), f(&a[1]), f(&a[2]));
            json!([num(h), num(s)])
        }
        _ => panic!("unknown case {name}"),
    });
}
