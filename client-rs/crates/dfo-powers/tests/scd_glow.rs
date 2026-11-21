//! The weapon glow's laws against the JS (conformance/assets/scd.mjs `glow`): each piece's facts as the JS reads them,
//! and the look every hand wears. Skips without the fixture.

use dfo_powers::weapon_glow as g;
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
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn word(s: Option<g::GlowSpec>) -> Value {
    s.map_or(Value::Null, |s| json!(s.word()))
}

#[test]
fn the_glow_matches_the_js() {
    let Some(fx) = fixture("glow") else { return };
    for c in fx["cases"].as_array().unwrap() {
        let p = &c["piece"];
        let elemental: Vec<(&str, f64)> = p["elemental"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| (e[0].as_str().unwrap(), e[1].as_f64().unwrap()))
            .collect();
        let piece = g::GlowPiece {
            glow_set: p["glowSet"].as_str(),
            hand_wraps: p["handWraps"].as_bool().unwrap(),
            gilded: p["gilded"].as_bool().unwrap(),
            enchanted: p["enchanted"].as_bool().unwrap(),
            lines_known: p["linesKnown"].as_bool().unwrap(),
            elemental,
        };
        let (on, ladder) = (c["on"].as_bool().unwrap(), c["ladder"].as_bool().unwrap());
        assert_eq!(word(g::weapon_glow(&piece, false, on, ladder, None)), c["plain"], "{c}");
        assert_eq!(word(g::weapon_glow(&piece, true, on, ladder, None)), c["arcane"], "{c}");
        assert_eq!(word(g::sprite_glow(&piece, on, ladder, None)), c["sprite"], "{c}");
        assert_eq!(word(g::mesh_glow(&piece, on, ladder, None)), c["mesh"], "{c}");
        let want = &c["element"];
        match g::weapon_element(&piece, ladder) {
            Some((e, t)) => {
                assert_eq!(want["element"], e, "{c}");
                assert_eq!(want["total"].as_f64(), Some(t), "{c}");
            }
            None => assert!(want.is_null(), "{c}"),
        }
    }
    for s in fx["specs"].as_array().unwrap() {
        let got = g::glow_spec(s[0].as_str().unwrap(), s[1].as_u64().unwrap() as u8)
            .map(|x| json!([x.code, x.word(), f64s(&x.ramp), x.win]));
        assert_eq!(got.unwrap_or(Value::Null), s[2], "{s}");
    }
    for f in fx["fists"].as_array().unwrap() {
        assert_eq!(word(g::fist_glow(f[0].as_str(), true)), f[1]);
        assert_eq!(word(g::fist_glow(f[0].as_str(), false)), f[2]);
    }
    for l in fx["levels"].as_array().unwrap() {
        assert_eq!(g::glow_level(l[0].as_f64().unwrap()) as u64, l[1].as_u64().unwrap());
    }
    for w in fx["words"].as_array().unwrap() {
        assert_eq!(word(g::glow_from_word(w[0].as_str().unwrap())), w[1]);
    }
    for o in fx["on"].as_array().unwrap() {
        let url_off = o[0].as_str().unwrap().contains("weaponglow=off");
        assert_eq!(g::weapon_glow_on(url_off, o[1].as_bool()), o[2].as_bool().unwrap());
    }
}
