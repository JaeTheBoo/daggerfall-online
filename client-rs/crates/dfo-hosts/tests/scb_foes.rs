//! The foes' display side (dfo_hosts::foes) against the JS (conformance/assets/scb_foes.mjs): the dragon's act, its
//! flight unfought and the watch a screen draws, the ridden dragon's seats, the siege fighters' looks and acts, the
//! offering's words and the New Era's voice pick. The flight passes through sin, cos and atan2 and is compared to
//! 1e-9; the rest bit for bit. Skips when the fixture is missing.

use dfo_events::dragon::body::Leg;
use dfo_events::dragon::law::Omen;
use dfo_events::siege::link::SiegeNpc;
use dfo_hosts::foes::dragon::{self as dr, Blow, DragonShown};
use dfo_hosts::foes::new_era::{new_era_voice_of, Heard, NewEraEar};
use dfo_hosts::foes::siege::{siege_npc_act, siege_npc_look};
use dfo_hosts::foes::{witches as wi, Act};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_foes.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_foes)");
            None
        }
    }
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}

fn same_act(a: &Act, c: &Value, what: &str) {
    assert_eq!(a.act, c["act"].as_str().unwrap(), "{what}");
    assert_eq!(f64::from(a.anims[0].record), f(&c["record"]), "{what}");
    assert_eq!(a.anims[0].fps, f(&c["fps"]), "{what}");
    assert_eq!(a.frame, f(&c["frame"]), "{what}");
    assert_eq!(a.looped, c["loop"].as_bool().unwrap(), "{what}");
    assert_eq!(a.k, c["k"].as_f64(), "{what}");
}

#[test]
fn dragon_matches_js() {
    let Some(fx) = fixture() else { return };
    let d = &fx["dragon"];
    let line = Leg::Line { at: 1200.0, ms: 1500.0, x: 0.0, z: 0.0, a: 0.0, tx: 0.0, tz: 0.0, ta: 0.0, yw: 0.0, e: 0.0 };
    let orbit = Leg::Orbit { at: 1200.0, cx: 0.0, cz: 0.0, r: 1.0, a0: 0.0, sd: 1.0, a: 0.0, ta: 0.0, ams: 0.0 };
    let states = [
        None,
        Some(DragonShown { md: 0.0, ma: 0.0, ..Default::default() }),
        Some(DragonShown { md: 1.0, ma: 5000.0, ..Default::default() }),
        Some(DragonShown { fell_at: Some(1000.0), first_leg: Some(&line), ..Default::default() }),
        Some(DragonShown { fell_at: Some(1000.0), first_leg: Some(&orbit), ..Default::default() }),
        Some(DragonShown { fell_at: Some(1000.0), ..Default::default() }),
    ];
    let blows = [None, Some(Blow { at: 4000.0, wu: 1200.0 }), Some(Blow { at: 4000.0, wu: 0.0 })];
    let acts = d["acts"].as_array().unwrap();
    assert_eq!(acts.len(), 648);
    for c in acts {
        let s = states[c["si"].as_u64().unwrap() as usize];
        let b = blows[c["bi"].as_u64().unwrap() as usize];
        let a = dr::dragon_act(s.as_ref(), f(&c["t"]), b, c["moving"].as_bool().unwrap(), f(&c["hurtAt"]));
        same_act(&a, c, &c.to_string());
    }
    for c in d["sky"].as_array().unwrap() {
        let o = Omen { w: f(&c["o"]["w"]), s: f(&c["o"]["s"]) };
        let p = dr::dragon_sky_at(o, f(&c["t"]));
        for (got, k) in [(p.x, "x"), (p.z, "z"), (p.a, "a"), (p.yw, "yw")] {
            assert!((got - f(&c["p"][k])).abs() < 1e-9, "{k} {got} {c}");
        }
    }
    for c in d["watch"].as_array().unwrap() {
        let seeds = c["seeds"].as_object().unwrap();
        let got = dr::sky_watch_at(f(&c["t"]), |w| seeds.get(&format!("{w}")).and_then(|v| v.as_f64()));
        match c["out"].as_object() {
            None => assert!(got.is_none(), "{c}"),
            Some(o) => {
                let g = got.expect("a watch");
                assert_eq!((g.w, g.s), (f(&o["w"]), f(&o["s"])), "{c}");
                assert_eq!((g.land_at, g.leave_at), (f(&o["landAt"]), f(&o["leaveAt"])), "{c}");
            }
        }
    }
    for c in d["seats"].as_array().unwrap() {
        let (h, r) = (f(&c["h"]), c["r"].as_str().unwrap());
        assert_eq!(dr::dragon_seat_over(h), f(&c["over"]), "{c}");
        assert_eq!(dr::dragon_rider_seat_share(r), f(&c["share"]), "{c}");
        assert_eq!(dr::dragon_aura_lift(h, r), f(&c["lift"]), "{c}");
    }
}

#[test]
fn siege_matches_js() {
    let Some(fx) = fixture() else { return };
    let s = &fx["siege"];
    for c in s["looks"].as_array().unwrap() {
        let l = siege_npc_look(c["kind"].as_str().unwrap(), c["id"].as_str().unwrap());
        assert_eq!(f64::from(l.mobile), f(&c["mobile"]), "{c}");
        assert_eq!(l.name, c["name"].as_str().unwrap(), "{c}");
        assert_eq!(l.scale, f(&c["scale"]), "{c}");
    }
    for c in s["acts"].as_array().unwrap() {
        let j = &c["n"];
        let n = SiegeNpc {
            id: j["id"].as_str().unwrap().into(),
            kind: j["kind"].as_str().unwrap().into(),
            hp: f(&j["hp"]),
            max: f(&j["max"]),
            x: f(&j["x"]),
            z: f(&j["z"]),
            tx: f(&j["tx"]),
            tz: f(&j["tz"]),
            at: f(&j["at"]),
            down: j["down"].as_bool().unwrap(),
            atk: f(&j["atk"]),
            hurt_at: f(&j["hurtAt"]),
        };
        let look = siege_npc_look(&n.kind, &n.id);
        assert_eq!(f64::from(look.mobile), f(&c["mobile"]), "{c}");
        same_act(&siege_npc_act(&n, f(&c["now"]), look), c, &c.to_string());
    }
}

#[test]
fn words_match_js() {
    let Some(fx) = fixture() else { return };
    let w = &fx["words"]["witches"];
    assert_eq!(wi::offering_key(7.0, 12345.0), w["key"]);
    assert_eq!(wi::whose("Morwen"), w["whose"]);
    assert_eq!(wi::TAKE, w["take"]);
    assert_eq!(wi::FILL, w["fill"]);
    assert_eq!(wi::TAKE_IN, w["takeIn"]);
    assert_eq!(wi::SET_OUT, w["setOut"]);
    assert_eq!(wi::STEAL, w["steal"]);
    for (n, want) in [0.0, 1.0, 2.0, 5.0].iter().zip(w["filled"].as_array().unwrap()) {
        assert_eq!(wi::filled(*n), *want);
    }
    for (n, want) in [0.0, 1.0, 3.0].iter().zip(w["tookIn"].as_array().unwrap()) {
        assert_eq!(wi::took_in(*n), *want);
    }
    for c in fx["words"]["voice"].as_array().unwrap() {
        let vs: Vec<(&str, &str)> =
            c["vs"].as_array().unwrap().iter().map(|v| (v[0].as_str().unwrap(), v[1].as_str().unwrap())).collect();
        let pick = new_era_voice_of(&vs, c["lang"].as_str().unwrap());
        assert_eq!(pick.map(|i| i as u64), c["pick"].as_u64(), "{c}");
    }
}

/// Hand-checked against src/scenes/newEraHost.js `hear`: a frame across the crack's second rumbles once (1.4 x weight, pitch
/// 0.8) and cracks once aloud (48 s is also the first heard crack); the shaker kicks on the first frame.
#[test]
fn new_era_ear_crossing() {
    let mut ear = NewEraEar { last_t: Some(47.9), ..Default::default() };
    let heard = ear.hear(0.1, 48.0, 0.5, [0.0; 3], [100.0, 0.0, 0.0], &[], &[], || 0.5);
    let rumble =
        heard.iter().filter(|h| matches!(h, Heard::Play { volume, pitch, .. } if *volume == 0.7 && *pitch == 0.8));
    assert_eq!(rumble.count(), 1);
    let cracks = heard.iter().filter(|h| matches!(h, Heard::Play { volume, .. } if *volume == 0.6));
    assert_eq!(cracks.count(), 1);
    assert!(ear.kick_in > 0.0);
    // with no last second nothing is crossed
    let mut first = NewEraEar::default();
    assert!(first
        .hear(0.0, 48.0, 1.0, [0.0; 3], [1.0, 0.0, 0.0], &[], &[], || 0.0)
        .iter()
        .all(|h| matches!(h, Heard::Shake { .. })));
}

/// src/world/gate/gateBoss.js bossFrame: a loop wraps (a negative frame too), a one-shot holds its last frame.
#[test]
fn boss_frame_wraps_and_holds() {
    use dfo_hosts::foes::boss_frame;
    let fly = dr::dragon_act(None, 2500.0, None, false, -1e9);
    let n = |_: u16| 4;
    let mut a = fly;
    a.frame = 9.0;
    assert_eq!(boss_frame(&a, 0.0, [0.0; 3], None, n).frame, 1);
    a.frame = -1.0;
    assert_eq!(boss_frame(&a, 0.0, [0.0; 3], None, n).frame, 3);
    let mut once = dr::dragon_act(None, 4100.0, Some(Blow { at: 4000.0, wu: 100.0 }), false, -1e9);
    once.frame = 9.0;
    assert_eq!(boss_frame(&once, 0.0, [0.0; 3], None, n).frame, 3);
    assert_eq!(boss_frame(&once, 0.0, [0.0; 3], None, |_| 0).frame, 0);
}
