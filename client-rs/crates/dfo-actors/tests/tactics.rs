//! Holds `dfo_actors::ai::tactics` to src/ai/tactics.js's shown parts: replays conformance/actors/tactics.mjs.

mod common;
use common::*;
use dfo_actors::ai::tactics::*;
use dfo_actors::ai::tells::TellFoe;

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| n(v))
}

fn state(v: &Value) -> Option<BrainState> {
    (!v.is_null()).then(|| BrainState {
        state: v["state"].as_str().unwrap().into(),
        seen: opt(&v["seen"]),
        blow: (!v["blow"].is_null()).then(|| {
            let b = &v["blow"];
            BrainBlow {
                start: n(&b["start"]),
                land: n(&b["land"]),
                guard: b["guard"].as_str().unwrap().into(),
                feint: b["feint"].as_bool().unwrap(),
                color: (!b["color"].is_null()).then(|| [n(&b["color"][0]), n(&b["color"][1]), n(&b["color"][2])]),
                poise: opt(&b["poise"]),
                taken: opt(&b["taken"]),
            }
        }),
    })
}

#[test]
fn tactics_match_js() {
    let mut glints = 0;
    for c in load("tactics") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "coward" => assert_eq!(is_coward(n(&a[0]) as i64), r.as_bool().unwrap(), "coward {a}"),
            "tact" => {
                let all = [
                    ("MELEE_TOKENS", MELEE_TOKENS),
                    ("RANGED_TOKENS", RANGED_TOKENS),
                    ("ENGAGE_RANGE", ENGAGE_RANGE),
                    ("SHOOT_RANGE", SHOOT_RANGE),
                    ("RING_GAP", RING_GAP),
                    ("RING_SLACK", RING_SLACK),
                    ("CIRCLE_SPEED", CIRCLE_SPEED),
                    ("STEP_SPEED", STEP_SPEED),
                    ("SLOT_TURN", SLOT_TURN),
                    ("SWING", SWING),
                    ("RECOVER_MIN", RECOVER_MIN),
                    ("RECOVER_MAX", RECOVER_MAX),
                    ("PATIENCE", PATIENCE),
                    ("HURT_SHARE", HURT_SHARE),
                    ("HURT_WINDOW", HURT_WINDOW),
                    ("BACKOFF", BACKOFF),
                    ("FLEE_SHARE", FLEE_SHARE),
                    ("FLEE_SECONDS", FLEE_SECONDS),
                    ("KITE_IN", KITE_IN),
                    ("KITE_OUT", KITE_OUT),
                    ("KITE_CORNERED", KITE_CORNERED),
                    ("KITE_MAX", KITE_MAX),
                    ("KITE_COOLDOWN", KITE_COOLDOWN),
                    ("RECOVER_HOP", RECOVER_HOP),
                    ("BACKOFF_COOLDOWN", BACKOFF_COOLDOWN),
                    ("WALK_FACE_DEG", WALK_FACE_DEG),
                    ("FACE_BACK", FACE_BACK),
                    ("RANGED_LEASE", RANGED_LEASE),
                    ("BACKOFF_GAP", BACKOFF_GAP),
                    ("BACK_TURNED_DEG", BACK_TURNED_DEG),
                    ("STALE", STALE),
                ];
                for (k, v) in all {
                    check(k, v, &r[k]);
                }
                assert_eq!(r.as_object().unwrap().len(), all.len());
            }
            "show" => {
                let (on, now, s, reduced) = (a[0].as_bool().unwrap(), n(&a[1]), state(&a[2]), a[3].as_bool().unwrap());
                match poise_track(s.as_ref(), on, now) {
                    None => assert!(r["track"].is_null(), "track {a}"),
                    Some(t) => {
                        assert_eq!(t.state, r["track"]["state"].as_str().unwrap(), "track {a}");
                        check("fill", t.fill, &r["track"]["fill"]);
                        assert_eq!(t.word, r["track"]["word"].as_str().unwrap());
                    }
                }
                match foe_glint(s.as_ref(), now, reduced) {
                    None => assert!(r["glint"].is_null(), "glint {a}"),
                    Some(g) => {
                        (0..4).for_each(|k| check("glint", g[k], &r["glint"][k]));
                        glints += 1;
                    }
                }
            }
            "meter" => {
                let ent = TellFoe {
                    max_health: n(&a[0]["maxHealth"]),
                    elite_foe: a[0]["eliteFoe"].as_bool().unwrap(),
                    health_mult: f64::NAN,
                    ..Default::default()
                };
                let mut b = BrainBlow { guard: a[2].as_str().unwrap().into(), ..Default::default() };
                for blow in r.as_array().unwrap() {
                    let got = poise_meter(&mut b, Some(&ent), n(&a[1]), n(&blow["v"]));
                    let want = if blow["r"] == "hold" { "hold" } else { "full" };
                    assert_eq!(got, want, "meter {a}");
                }
            }
            _ => panic!("unknown case {f}"),
        }
    }
    assert!(glints > 50, "{glints}");
    let mut clock = TacticsClock::default();
    for dt in [0.1, -1.0, f64::NAN, f64::INFINITY, 0.25] {
        clock.tick(dt);
    }
    assert_eq!(clock.now(), 0.35);
}
