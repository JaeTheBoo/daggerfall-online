//! The technique springs match src/combat/technique/techniqueFx.js bit for bit on the kicks and steps
//! conformance/assets/dssound.mjs records, and the TECH_FX table row for row.
use std::path::PathBuf;

use dfo_fpview::technique_fx::*;
use serde_json::Value;

fn fixture(part: &str) -> Option<Value> {
    dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../conformance/fixtures/assets")
        .join(format!("{part}.json"));
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

#[test]
fn springs_and_table_match() {
    let Some(fx) = fixture("dssound") else {
        eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
        return;
    };
    let t = &fx["techfx"];
    for row in t["table"].as_array().unwrap() {
        let (id, moment) = (row["id"].as_str().unwrap(), row["moment"].as_str().unwrap());
        let m = tech_fx(id, moment).unwrap_or_else(|| panic!("{id} {moment}"));
        let w = &row["m"];
        let cam = (!w["cam"].is_null()).then(|| Cam {
            pitch: n(&w["cam"]["pitch"]),
            roll: n(&w["cam"]["roll"]),
            eye: n(&w["cam"]["eye"]),
            fov: n(&w["cam"]["fov"]),
        });
        assert_eq!(m.cam, cam, "{id} {moment}");
        assert_eq!(m.hands, n(&w["hands"]["y"]), "{id} {moment}");
        assert_eq!(m.shake, n(&w["shake"]), "{id} {moment}");
        assert_eq!(m.burst, w["burst"].as_str(), "{id} {moment}");
        assert_eq!(m.r, w["r"].as_f64(), "{id} {moment}");
        assert_eq!(m.sound.map(|s| (s.1, s.2)), w["sound"].as_array().map(|s| (n(&s[1]), n(&s[2]))), "{id} {moment}");
    }
    let mut fxs = TechniqueFx::default();
    for (i, st) in t["steps"].as_array().unwrap().iter().enumerate() {
        if let Some(k) = st["kick"].as_object() {
            let m = tech_fx(k["id"].as_str().unwrap(), k["moment"].as_str().unwrap()).unwrap();
            fxs.kick_fx(m.cam, m.hands, n(&k["m"]));
        }
        fxs.step(n(&st["dt"]));
        let v = fxs.view();
        let got = [v.pitch, v.roll, v.eye, v.fov, fxs.hands()];
        let want: Vec<f64> = st["out"].as_array().unwrap().iter().map(n).collect();
        assert_eq!(got.to_vec(), want, "step {i}");
    }
}
