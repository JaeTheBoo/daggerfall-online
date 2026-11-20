//! Replays conformance/fixtures/combat/cast/cast.json (conformance/combat_cast.fixture.mjs, the real
//! src/combat/fpsSpellCasting.js and src/systems/castSpeed.js) and compares every step, numbers bit for bit.

use dfo_combat::cast::*;
use serde_json::Value;

fn fixture() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/combat/cast/cast.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("run `node conformance/run-all.mjs` first")).unwrap()
}

/// A number as the fixture wrote it (NaN, the infinities and -0 as strings).
fn num(v: &Value) -> f64 {
    match v.as_str() {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        Some("-0") => -0.0,
        _ => v.as_f64().expect("a number"),
    }
}

fn same(a: f64, b: &Value, what: &str) {
    let b = num(b);
    assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{what}: rust {a:?} js {b:?}");
}

#[test]
fn the_rate() {
    let f = fixture();
    for c in f["rates"].as_array().unwrap() {
        let mods: Vec<f64> = c["mods"].as_array().unwrap().iter().map(num).collect();
        same(cast_rate(Some(num(&c["live"])), &mods), &c["rate"], &format!("rate {c}"));
        same(speed_cast_rate(num(&c["speed"])), &c["speedRate"], &format!("speed rate {c}"));
    }
    assert_eq!(cast_rate(None, &[50.0]), 1.0);
    for c in f["valid"].as_array().unwrap() {
        let v = num(&c["v"]);
        same(valid_cast_rate(v), &c["out"], "valid");
        same(cast_release_s(v), &c["release"], "release");
        same(cast_end_s(v), &c["end"], "end");
    }
}

#[test]
fn casts_step_release_and_recover() {
    let f = fixture();
    for (n, steps) in f["casts"].as_array().unwrap().iter().enumerate() {
        let mut anim = SpellCastAnim::new();
        for (k, s) in steps.as_array().unwrap().iter().enumerate() {
            let op = s["op"].as_array().unwrap();
            let what = format!("cast {n} step {k} {}", s["op"]);
            if op[0] == "play" {
                let got = anim.play_one_shot(
                    op[1].as_i64().unwrap(),
                    op[2].as_bool().unwrap(),
                    op[3].as_bool().unwrap(),
                    num(&op[4]),
                );
                assert_eq!(got, s["res"].as_bool().unwrap(), "{what}");
            } else {
                let (released, raised) = anim.tick(num(&op[1]), op[2].as_bool().unwrap());
                assert_eq!(released, s["res"][0].as_bool().unwrap(), "{what} released");
                assert_eq!(raised, s["res"][1].as_bool().unwrap(), "{what} raised");
            }
            assert_eq!(anim.current_frame, s["frame"].as_i64().unwrap(), "{what} frame");
            assert_eq!(anim.frame_index(), s["index"].as_i64().unwrap(), "{what} index");
            assert_eq!(anim.is_playing_anim(), s["playing"].as_bool().unwrap(), "{what} playing");
            assert_eq!(anim.recovering(), s["recovering"].as_bool().unwrap(), "{what} recovering");
            assert_eq!(anim.release_held(), s["held"].as_bool().unwrap(), "{what} held");
            assert_eq!(anim.element, s["element"].as_i64(), "{what} element");
        }
    }
}

#[test]
fn the_hands_sit_and_ready() {
    let f = fixture();
    for c in f["rects"].as_array().unwrap() {
        let r = spell_hand_rects(
            num(&c["w"]),
            num(&c["h"]),
            num(&c["rec"]["width"]),
            num(&c["rec"]["height"]),
            c["fi"].as_i64().unwrap(),
            c["el"].as_i64(),
            num(&c["oh"]),
        );
        for (got, side) in [(r.left, "left"), (r.right, "right")] {
            let js = &c["out"][side];
            same(got.x, &js["x"], side);
            same(got.y, &js["y"], side);
            same(got.w, &js["w"], side);
            same(got.h, &js["h"], side);
        }
    }
    for c in f["readied"].as_array().unwrap() {
        let spell = c["spell"].as_object().map(|s| (s["rangeType"].as_i64().unwrap(), s["element"].as_i64().unwrap()));
        assert_eq!(readied_hands_frame(spell, c["playing"].as_bool().unwrap()), c["out"].as_i64().unwrap(), "{c}");
    }
}
