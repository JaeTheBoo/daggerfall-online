//! Enhanced Combat Visuals against the JS (conformance/assets/scd.mjs `conceal`): a concealed body's look over the
//! clock, a pack's phases and a peer's draw by its pose bits. Skips without the fixture.

use dfo_hosts::foes::conceal::{self as c, Conceal, Draw, FoeConceal, PhaseCount};
use serde_json::{json, Value};

fn fixture(section: &str) -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scd.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("scd: no fixture, skipped");
        return None;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    Some(fx[section].clone())
}
fn visual(v: Option<c::ConcealVisual>) -> Value {
    v.map_or(Value::Null, |v| json!([v.mode as u8, v.alpha, v.t, v.phase]))
}
/// JSON equal with numbers compared as doubles.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        _ => a == b,
    }
}

#[test]
fn the_conceal_look_matches_the_js() {
    let Some(fx) = fixture("conceal") else { return };
    assert_eq!(c::GOLDEN_ANGLE, fx["golden"].as_f64().unwrap());
    for row in fx["visuals"].as_array().unwrap() {
        let f = &row[0];
        let flag = |k: &str| f[k].as_bool().unwrap_or(false);
        let cc = Conceal { invisible: flag("invisible"), blending: flag("blending"), shade: flag("shade") };
        let hit_at = row[2].as_f64().unwrap_or(f64::NEG_INFINITY);
        let got = visual(c::conceal_visual(cc, row[1].as_f64().unwrap(), hit_at, row[3].as_f64().unwrap()));
        assert!(same(&got, &row[4]), "{row} got {got}");
    }
    let mut count = PhaseCount::default();
    for want in fx["foes"].as_array().unwrap() {
        let mut foe = FoeConceal::default();
        let p = count.phase(&mut foe);
        assert_eq!(p, want.as_f64().unwrap());
        assert_eq!(count.phase(&mut foe), p);
    }
    for row in fx["peers"].as_array().unwrap() {
        let d = c::peer_draw(row[1].as_u64().unwrap() as u32, row[2].as_bool().unwrap(), 3.3, row[0].as_str().unwrap());
        let (kind, v) = match d {
            Draw::Plain => ("plain", Value::Null),
            Draw::Hidden => ("hidden", Value::Null),
            Draw::Conceal(v) => ("conceal", visual(Some(v))),
        };
        assert_eq!(kind, row[3].as_str().unwrap(), "{row}");
        assert!(same(&v, &row[4]), "{row} got {v}");
    }
}
