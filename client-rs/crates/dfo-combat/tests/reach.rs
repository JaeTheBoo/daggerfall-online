//! Reach, target picking, hands and swing input against the JS: conformance/fixtures/combat/reach, bit for bit.
//! The fixtures are written by `node conformance/combat_reach.fixture.mjs` (run-all.mjs runs it).

use dfo_combat::gun::{GunEvent, GunMachine, GunState};
use dfo_combat::reach::*;
use serde_json::Value;
use std::path::PathBuf;

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/combat/reach").join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|_| panic!("{name} missing: run `node conformance/combat_reach.fixture.mjs` in client-rs"));
    serde_json::from_str(&text).expect("fixture JSON")
}

fn n(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap(),
        Value::String(s) => match s.as_str() {
            "-0" => -0.0,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        _ => f64::NAN,
    }
}

#[track_caller]
fn same(a: f64, b: &Value, what: &str) {
    let b = n(b);
    assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{what}: rust {a:?} js {b:?}");
}

fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}

fn opt_bool(v: &Value) -> Option<bool> {
    v.as_bool()
}

fn view(v: &Value) -> FoeView {
    FoeView {
        dead: b(&v["dead"]),
        has_entity: b(&v["hasEntity"]),
        ally: b(&v["ally"]),
        has_ai: b(&v["hasAi"]),
        hostile: opt_bool(&v["hostile"]),
        puppet: b(&v["puppet"]),
        detected: opt_bool(&v["detected"]),
        // the fixture hangs the Watchful mark on the entity: no entity, no mark
        watchful: b(&v["watchful"]) && b(&v["hasEntity"]),
        served: true,
        player_body: b(&v["body"]),
        dist: if v["dist"].is_null() { 0.0 } else { n(&v["dist"]) },
        in_view: b(&v["inView"]),
        los_clear: b(&v["losClear"]),
    }
}

#[test]
fn reach_rules_match_js() {
    let f = fixture("rules.json");
    let r = &f["reach"];
    same(WEAPON_REACH, &r["WEAPON_REACH"], "reach");
    same(DEFAULT_WEAPON_REACH, &r["DEFAULT_WEAPON_REACH"], "default reach");
    same(SPHERE_CAST_RADIUS, &r["SPHERE_CAST_RADIUS"], "radius");
    assert_eq!(USING_RIGHT_HAND_TEXT, r["USING_RIGHT_HAND_TEXT"].as_str().unwrap());
    assert_eq!(USING_LEFT_HAND_TEXT, r["USING_LEFT_HAND_TEXT"].as_str().unwrap());
    for m in f["mods"].as_array().unwrap() {
        let s = m[0].as_str().unwrap();
        match (swing_mods(s), &m[1]) {
            (None, Value::Null) => {}
            (Some(x), v) => {
                same(x.damage, &v["damage"], "damage");
                same(x.to_hit, &v["toHit"], "toHit");
            }
            (a, v) => panic!("{s}: {a:?} {v}"),
        }
        let t = attack_terms(s);
        same(t.damage, &m[2]["damageMod"], "damageMod");
        same(t.to_hit, &m[2]["toHitMod"], "toHitMod");
    }
    for c in f["canHit"].as_array().unwrap() {
        assert_eq!(player_melee_can_hit(n(&c[0]), b(&c[1]), b(&c[2])), b(&c[3]), "{c}");
    }
    for v in f["views"].as_array().unwrap() {
        let fv = view(v);
        assert_eq!(friendly_protected(&fv, true), b(&v["prot"]), "prot {v}");
        assert_eq!(friendly_protected(&fv, false), b(&v["noProt"]), "noProt {v}");
        assert_eq!(foe_unaware(&fv), b(&v["unaware"]), "unaware {v}");
    }
    for s in f["save"].as_array().unwrap() {
        assert_eq!(using_right_hand_from_save_vars(b(&s[0]["usingLeftHandWeapon"])), b(&s[1]));
    }
}

#[test]
fn swing_targets_match_js() {
    for s in fixture("swings.json").as_array().unwrap() {
        let foes: Vec<FoeView> = s["foes"].as_array().unwrap().iter().map(view).collect();
        let reach: Vec<bool> = s["foes"].as_array().unwrap().iter().map(|f| b(&f["techReach"])).collect();
        let reaches = |i: usize| reach[i];
        let tech = s["tech"].as_object().map(|t| TechniqueReach { single: b(&t["single"]), reaches: &reaches });
        let got: Vec<u64> =
            swing_targets(&foes, tech.as_ref(), b(&s["protection"])).iter().map(|x| x.index as u64).collect();
        let want: Vec<u64> = s["struck"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        assert_eq!(got, want, "{s}");
    }
}

#[test]
fn hands_match_js() {
    let id = |v: &Value| v.as_u64();
    for trace in fixture("hands.json").as_array().unwrap() {
        let mut h = Hands::default();
        for s in trace.as_array().unwrap() {
            match s["k"].as_str().unwrap() {
                "update" => {
                    h.hand_restored = b(&s["restored"]);
                    let (ri, li) = (s["ri"].as_u64().unwrap(), s["li"].as_u64().unwrap());
                    h.update((ri > 0).then_some(ri), (li > 0).then_some(li), b(&s["leftShield"]));
                }
                "follow" => assert_eq!(h.follow_held_hand(), b(&s["moved"]), "follow {s}"),
                _ => {
                    let t = h.toggle(b(&s["two"]), b(&s["bow"]), n(&s["rd"]), n(&s["ld"]));
                    match (t, &s["msg"]) {
                        (None, Value::Null) => {}
                        (Some(t), v) => {
                            assert_eq!(t.message, v.as_str().unwrap());
                            same(t.bill, &s["bill"], "bill");
                            assert_eq!(t.ends_exchange, b(&s["ends"]), "ends {s}");
                        }
                        (t, v) => panic!("toggle {t:?} {v}"),
                    }
                }
            }
            assert_eq!(h.using_right_hand, b(&s["right"]), "right {s}");
            assert_eq!(h.holding_shield, b(&s["shield"]), "shield {s}");
            assert_eq!(h.right, id(&s["R"]), "R {s}");
            assert_eq!(h.left, id(&s["L"]), "L {s}");
        }
    }
}

#[test]
fn gesture_matches_js() {
    for g in fixture("gesture.json").as_array().unwrap() {
        let mut ge = Gesture::default();
        for (i, s) in g["steps"].as_array().unwrap().iter().enumerate() {
            let got = ge.step(GestureInput {
                dx: n(&s[0]),
                dy: n(&s[1]),
                held: b(&s[2]),
                dt: n(&s[3]),
                longest_dim: n(&g["longest"]),
                attack_threshold: n(&g["threshold"]),
                swing_mode: g["mode"].as_i64().unwrap(),
                roll: n(&s[4]),
            });
            assert_eq!(got, s[5].as_str(), "strike {i}");
            same(ge.gx, &s[6], "gx");
            same(ge.gy, &s[7], "gy");
            same(ge.travel, &s[8], "travel");
            same(ge.now, &s[9], "now");
        }
    }
}

#[test]
fn spine_and_muzzle_match_js() {
    let f = fixture("aim.json");
    for c in f["spine"].as_array().unwrap() {
        let i = &c[0];
        let s = SpineAim {
            upper: i["upper"].as_str().unwrap().into(),
            weapon_type: i["weaponType"].as_i64().unwrap(),
            group: i["group"].as_str().map(String::from),
            time: n(&i["time"]),
            start_time: n(&i["startTime"]),
            min_attack_time: n(&i["minAttackTime"]),
            completion: n(&i["completion"]),
        };
        same(spine_pitch_factor(&s), &c[1], "spine");
    }
    let m16 = |v: &Value| -> [f64; 16] { std::array::from_fn(|i| n(&v[i])) };
    for m in f["muzzle"].as_array().unwrap() {
        let src: Vec<f64> = m["src"].as_array().unwrap().iter().map(n).collect();
        assert_eq!(farthest_vertex_index(&src), m["far"].as_i64().unwrap());
        let p = [n(&m["point"][0]), n(&m["point"][1]), n(&m["point"][2])];
        let o = view_offset_of(p, &m16(&m["model"]), &m16(&m["view"]), 70.0);
        same(o.right, &m["off"]["right"], "right");
        same(o.up, &m["off"]["up"], "up");
        same(o.forward, &m["off"]["forward"], "forward");
        let w = world_point_of(p, &m16(&m["model"]));
        for k in 0..3 {
            same(w[k], &m["world"][k], "world");
        }
    }
}

/// settleReload is not exported by the JS; its law is checked here: a reload a float's width from its end ends.
#[test]
fn settle_reload_ends_a_reload_at_its_edge() {
    let mut g = GunMachine::new(12.0, 2100.0, 1.0, 6.0);
    assert!(g.fire());
    while g.state == GunState::Firing {
        g.step(1.0 / 60.0);
    }
    g.cool = 2100.0 - 1e-7;
    settle_reload(Some(&mut g));
    assert_eq!(g.state, GunState::Idle);
    let mut g2 = GunMachine::new(12.0, 2100.0, 1.0, 6.0);
    g2.fire();
    while g2.state == GunState::Firing {
        g2.step(1.0 / 60.0);
    }
    g2.cool = 2000.0;
    settle_reload(Some(&mut g2));
    assert_eq!(g2.state, GunState::Cooling);
    assert_eq!(g2.step(0.2), Some(GunEvent::Ready));
    settle_reload(None);
}
