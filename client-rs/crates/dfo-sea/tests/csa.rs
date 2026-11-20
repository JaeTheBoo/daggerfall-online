//! Holds `dfo_sea::csa_wire` to `src/systems/comeSailAway/comeSailAwayWire.js` (`fixtures/sea/csa.json`).
mod common;

use common::*;
use dfo_sea::csa_wire::*;
use serde_json::Value;

fn boat(v: &Value) -> CsaBoatView {
    CsaBoatView {
        hull: f(v, "hull"),
        variant: f(v, "variant"),
        position: v.get("position").map(nums),
        rotation: v.get("rotation").map(nums),
        sails: f(v, "sails"),
        helm: b(v, "helm"),
        light: b(v, "light"),
        velocity: v.get("velocity").map(nums),
        turn: f(v, "turn"),
        uid: f(v, "uid"),
    }
}

#[test]
fn records_match_the_js() {
    let c = load("csa.json");
    assert!(c["records"].as_array().unwrap().iter().filter(|x| !x["out"].is_null()).count() > 20);
    for (i, x) in c["records"].as_array().unwrap().iter().enumerate() {
        let view: Vec<CsaBoatView> = x["view"].as_array().unwrap().iter().map(boat).collect();
        let rec = csa_wire_record(&view, |p| p).unwrap_or(Value::Null);
        assert_same(&rec, &x["out"], &format!("csa record {i}"));
    }
}

#[test]
fn reads_match_the_js() {
    let c = load("csa.json");
    let mut passed = 0;
    for (i, x) in c["reads"].as_array().unwrap().iter().enumerate() {
        let rec = valid_csa_record(&x["raw"]);
        passed += rec.is_some() as usize;
        let got = rec.map_or(Value::Null, |r| serde_json::to_value(r).unwrap());
        assert_same(&got, &x["out"], &format!("csa read {i}: {}", x["raw"]));
    }
    assert!(passed > 20, "words that pass the door: {passed}");
}
