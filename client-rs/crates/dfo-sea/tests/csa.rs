//! Holds `dfo_sea::csa_wire` to `src/systems/comeSailAway/comeSailAwayWire.js` (`fixtures/sea/csa.json`).
mod common;

use common::*;
use dfo_sea::csa_wire::*;
use dfo_sea::marks::*;
use serde_json::{json, Value};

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
        name: s(v, "name"),
        flag: v.get("flag").cloned(),
        livery: v.get("livery").cloned(),
        fittings: v.get("fittings").cloned(),
        figurehead: v.get("figurehead").cloned(),
        plaque: v.get("plaque") == Some(&Value::Bool(true)),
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

fn js<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap()
}

#[test]
fn marks_match_the_js() {
    let c = load("csa.json");
    let marks = c["marks"].as_array().unwrap();
    assert!(marks.len() > 100);
    let none = Value::Null;
    for (i, x) in marks.iter().enumerate() {
        let g = |k: &str| x.get(k).unwrap_or(&none);
        let w = format!("marks {i}");
        assert_same(&js(ship_flag_of(g("flag"))), g("flagOut"), &format!("{w} flag"));
        assert_same(&flag_code(g("flag")), g("flagCode"), &format!("{w} flagCode"));
        assert_same(&js(flag_of_code(g("code"))), g("flagOfCode"), &format!("{w} flagOfCode"));
        let hull = x.get("hull").and_then(Value::as_i64);
        assert_same(&js(livery_of(g("livery"), hull)), g("liveryOut"), &format!("{w} livery"));
        assert_same(&js(livery_code(g("livery"))), g("liveryCode"), &format!("{w} liveryCode"));
        assert_same(&js(livery_of_code(g("lcode"))), g("liveryOfCode"), &format!("{w} liveryOfCode"));
        assert_same(&js(fittings_of(g("fittings"))), g("fittingsOut"), &format!("{w} fittings"));
        assert_same(&Value::Array(fittings_code(g("fittings"))), g("fittingsCode"), &format!("{w} fittingsCode"));
        assert_same(&js(fittings_of_code(g("fcode"))), g("fittingsOfCode"), &format!("{w} fittingsOfCode"));
        assert_same(&js(figurehead_of_code(x.get("fig"))), g("figOut"), &format!("{w} figurehead"));
        let name = ship_name_verdict(g("name").as_str().unwrap());
        assert_eq!(json!(name.is_some()), x["nameOut"]["ok"], "{w} name ok: {}", x["name"]);
        assert_eq!(json!(name.unwrap_or_default()), x["nameOut"]["name"], "{w} name");
    }
}
