//! Replays conformance/fixtures/combat/terms/terms.json (conformance/combat_terms.fixture.mjs, from the real
//! src/net/gsSwingTerms.js and src/net/bossBlowLaw.js) and compares each answer whole.

use dfo_combat::terms::*;
use serde_json::Value;

fn fixture() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/combat/terms/terms.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("run `node conformance/run-all.mjs` first")).unwrap()
}

/// A JS number as the fixture wrote it (NaN and the infinities as strings); None for anything else.
fn js_num(v: &Value) -> Option<f64> {
    match v.as_str() {
        Some("NaN") => Some(f64::NAN),
        Some("Infinity") => Some(f64::INFINITY),
        Some("-Infinity") => Some(f64::NEG_INFINITY),
        Some(_) => None,
        None => v.as_f64(),
    }
}

#[test]
fn swing_and_shaft_terms_number_each_press() {
    let f = fixture();
    let mut presses = Presses::new();
    for (i, s) in f["swings"].as_array().unwrap().iter().enumerate() {
        let blow =
            s["blow"].as_object().map(|b| TechniqueBlow { id: b["id"].as_str(), press: b["key"].as_u64().unwrap() });
        let got = if s["shaft"].as_bool().unwrap() {
            presses.shaft_terms(blow.as_ref())
        } else {
            presses.swing_terms(s["way"].as_str(), blow.as_ref(), s["offStrike"].as_bool().unwrap())
        };
        assert_eq!(got.to_value(), s["res"], "swing {i}: {s}");
    }
    // a fresh count wraps past GS_PRESS_MAX to 1, as the JS's did on its own (the JS kept counting from the swings
    // above, so follow its numbers)
    let wrap = f["wrap"].as_array().unwrap();
    let start = wrap[0].as_u64().unwrap() as u32;
    let mut p = Presses::new();
    for k in 1..start {
        p.press_of(1_000_000 + k as u64);
    }
    for (k, n) in wrap.iter().enumerate() {
        assert_eq!(p.press_of(2_000_000 + k as u64) as u64, n.as_u64().unwrap(), "wrap {k}");
    }
}

#[test]
fn boss_terms_bodies_and_spells() {
    let f = fixture();
    for (i, c) in f["termCases"].as_array().unwrap().iter().enumerate() {
        let got = read_boss_terms(&c["m"], c["r"].as_i64().unwrap()).unwrap_or(Value::Null);
        assert_eq!(got, c["out"], "terms {i}: {}", c["m"]);
    }
    for (i, c) in f["bodies"].as_array().unwrap().iter().enumerate() {
        assert_eq!(read_boss_body(&c["t"]).unwrap_or(Value::Null), c["out"], "body {i}: {}", c["t"]);
    }
    for c in f["spells"].as_array().unwrap() {
        assert_eq!(read_boss_spell(Some(&c["sp"])).unwrap_or(Value::Null), c["out"], "spell {}", c["sp"]);
    }
    for c in f["shares"].as_array().unwrap() {
        let got = body_share_of(js_num(&c["hp"]), js_num(&c["max"]));
        let js = c["out"]["hs"].as_f64();
        assert_eq!(got.map(f64::to_bits), js.map(f64::to_bits), "share {c}");
    }
    for c in f["modes"].as_array().unwrap() {
        assert_eq!(boss_blows_mode_of(&c["raw"]), c["out"].as_str().unwrap());
    }
}

#[test]
fn boss_asks_and_answers() {
    let f = fixture();
    for (i, c) in f["asks"].as_array().unwrap().iter().enumerate() {
        assert_eq!(read_boss_ask(&c["m"]).unwrap_or(Value::Null), c["out"], "ask {i}: {}", c["m"]);
    }
    for (i, c) in f["answers"].as_array().unwrap().iter().enumerate() {
        let got = read_boss_answer(&c["a"]);
        let js = &c["out"];
        match got {
            None => assert!(js.is_null(), "answer {i}: rust none, js {js}"),
            Some(a) => {
                let d: Vec<Value> = a.d.iter().map(|(q, n)| serde_json::json!([q, n])).collect();
                let dj: Vec<(i64, f64)> = js["d"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|x| (x[0].as_i64().unwrap(), x[1].as_f64().unwrap()))
                    .collect();
                assert_eq!(a.d, dj, "answer {i} d {d:?}");
                let need: Vec<&str> = js["need"].as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect();
                assert_eq!(a.need, need, "answer {i} need");
                let st: Vec<i64> = js["st"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
                assert_eq!(a.st, st, "answer {i} st");
                let v = js["v"].as_array().unwrap();
                assert_eq!(a.v.len(), v.len(), "answer {i} v");
                for (x, j) in a.v.iter().zip(v) {
                    assert_eq!(x.ci, j["ci"].as_str().unwrap());
                    assert_eq!(x.hp.to_bits(), j["hp"].as_f64().unwrap().to_bits());
                    assert_eq!(x.max.to_bits(), j["max"].as_f64().unwrap().to_bits());
                    assert_eq!(x.dead, j["dead"].as_bool().unwrap());
                }
            }
        }
    }
}
