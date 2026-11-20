//! Holds `dfo_actors::enemy::sounds` to src/characters/enemy/enemySounds.js: replays conformance/actors/sounds.mjs.

mod common;
use common::*;
use dfo_actors::enemy::sounds::*;

fn sound(got: Option<Sound>, want: &Value, what: &str) {
    match got {
        None => assert!(want.is_null(), "{what}: none, JS {want}"),
        Some(s) => {
            assert_eq!(s.clip as f64, n(&want["clip"]), "{what} clip");
            check(what, s.volume, &want["volume"]);
        }
    }
}

#[test]
fn sounds_match_js() {
    let mut heard = 0;
    for c in load("sounds") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "kind" => {
                let t = n(&a[0]) as i64;
                assert_eq!(ignore_human_sounds(t), r["mute"].as_bool().unwrap(), "mute {t}");
                check("step", attract_step(Some(t), 0.5, false), &r["step"]);
                check("comp", attract_step(Some(t), 0.5, true), &r["comp"]);
            }
            "hearing" => check("hearing", acute_hearing_multiplier(n(&a[0]) as i64, a[1].as_bool().unwrap()), r),
            "voice" => {
                let seed = n(&a[1]) as i32;
                let mut occ = rng(seed + 7);
                let mut src = EnemySoundSource::new(n(&a[0]) as i64, rng(seed));
                for s in r.as_array().unwrap() {
                    let got =
                        src.tick(n(&s["dt"]), n(&s["dist"]), &mut || occ() < 0.3, s["companion"].as_bool().unwrap());
                    sound(got, &s["tick"], "tick");
                    heard += got.is_some() as usize;
                    if s["att"].as_bool().unwrap() {
                        sound(src.attack(), &s["attack"], "attack");
                    }
                    assert_eq!(src.wait_time, n(&s["wait"]), "wait in voice {a} at {s}");
                }
            }
            "watch" => {
                let mut w = WatchVoice::default();
                for s in r.as_array().unwrap() {
                    if s["end"].as_bool().unwrap() {
                        w.end();
                    }
                    let d: Vec<f64> = s["dists"].as_array().unwrap().iter().map(n).collect();
                    let got = w.tick(n(&s["dt"]), &d, s["quiet"].as_bool().unwrap());
                    assert_eq!(got, s["r"].as_u64().map(|v| v as usize), "watch {s}");
                }
            }
            _ => panic!("unknown case {f}"),
        }
    }
    assert!(heard > 100, "{heard}");
}
