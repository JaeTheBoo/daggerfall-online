//! Holds `dfo_actors::ai::foe_blows` to src/ai/foeBlows.js: replays conformance/actors/blows.mjs.

mod common;
use common::*;
use dfo_actors::ai::foe_blows::*;
use dfo_actors::ai::tells::TellFoe;
use dfo_actors::shared::jsmath;

fn opt(v: &Value) -> Option<f64> {
    (!v.is_null()).then(|| n(v))
}

fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}

fn blow_of(v: &Value) -> Blow {
    Blow {
        kind: v["kind"].as_str().unwrap().into(),
        origin: v3(&v["origin"]),
        yaw: n(&v["yaw"]),
        start: n(&v["start"]),
        land: n(&v["land"]),
        mult: n(&v["mult"]),
        color: (!v["color"].is_null()).then(|| v3(&v["color"])),
        guard: if v["guard"] == "iron" { "iron" } else { "poise" },
        cut: opt(&v["cut"]),
        chain_until: opt(&v["chainUntil"]),
        dash_until: opt(&v["dashUntil"]),
        ahead: opt(&v["ahead"]),
        sand: v["sand"] == Value::Bool(true),
        slope: (!v["slope"].is_null()).then(|| [n(&v["slope"][0]), n(&v["slope"][1])]),
    }
}

fn check_blow(what: &str, got: &Blow, want: &Value) {
    assert_eq!(got.kind, want["kind"].as_str().unwrap(), "{what} kind");
    for k in 0..3 {
        check(what, got.origin[k], &want["origin"][k]);
    }
    for (k, g) in [("yaw", got.yaw), ("start", got.start), ("land", got.land), ("mult", got.mult)] {
        check(k, g, &want[k]);
    }
    assert_eq!(got.guard, want["guard"].as_str().unwrap(), "{what} guard");
    match got.slope {
        Some(s) => {
            check("slope0", s[0], &want["slope"][0]);
            check("slope1", s[1], &want["slope"][1]);
        }
        None => assert!(want["slope"].is_null(), "{what} slope"),
    }
}

fn check_phase(got: Option<Phase>, want: &Value) {
    match got {
        None => assert!(want.is_null(), "phase: got none, JS {want}"),
        Some(p) => {
            check("t", p.t, &want["t"]);
            check("flash", p.flash, &want["flash"]);
            assert_eq!(p.cut.is_some(), !want["cut"].is_null());
            if let Some(c) = p.cut {
                check("cut", c, &want["cut"]);
            }
            assert_eq!(p.shatter.is_some(), !want["shatter"].is_null());
            if let Some(s) = p.shatter {
                check("shatter", s, &want["shatter"]);
            }
        }
    }
}

/// The fixture's ground (blows.mjs `ground`) and its straight-down ray.
fn down(o: [f64; 3], max: f64) -> Option<f64> {
    if o[0] < -50.0 {
        return None;
    }
    let g = 0.3 * o[0] + jsmath::sin(o[2]) * 0.5 + if o[0] > 40.0 { 3.0 } else { 0.0 };
    let d = o[1] - g;
    (d >= 0.0 && d <= max).then_some(d)
}

#[test]
fn blows_match_js() {
    let mut seen = 0;
    for c in load("blows") {
        let (f, a, r) = (c["f"].as_str().unwrap(), &c["a"], &c["r"]);
        match f {
            "tier" => {
                let e = &a[0];
                let ent = TellFoe {
                    elite_foe: e["eliteFoe"] == Value::Bool(true),
                    champion: e["champion"].as_str().map(String::from),
                    revenant: (!e["revenant"].is_null()).then(Default::default),
                    ..Default::default()
                };
                let level = opt(&e["level"]);
                let mt = n(&e["mobileType"]) as i64;
                assert_eq!(blow_tier(level, &ent), r["tier"].as_bool().unwrap(), "tier {e}");
                assert_eq!(throws_blows(level, mt, &ent), r["throws"].as_bool().unwrap(), "throws {e}");
            }
            "make" => {
                let color = (!a[4].is_null()).then(|| v3(&a[4]));
                let mut b = make_blow(
                    a[0].as_str().unwrap(),
                    v3(&a[1]),
                    n(&a[2]),
                    n(&a[3]),
                    color,
                    a[5].as_str().unwrap(),
                    opt(&a[6]),
                )
                .unwrap();
                b.ahead = opt(&a[7]);
                check_blow("make", &b, &r["b"]);
                fit_blow_to_ground(&mut b, &down);
                check_blow("fitted", &b, &r["fitted"]);
            }
            "phase" => check_phase(blow_phase(&blow_of(&a[0]), n(&a[1])), r),
            "board" => {
                let mut board = BlowBoard::default();
                for op in a[0].as_array().unwrap() {
                    let id = op["id"].as_u64().unwrap_or(0);
                    match op["op"].as_str().unwrap() {
                        "set" => board.set_live(id, Some(blow_of(&op["b"]))),
                        "clear" => board.set_live(id, None),
                        "shatter" => board.shatter(id, n(&op["now"])),
                        "seen" => board.note_seen(id, n(&op["now"])),
                        "near" => {
                            let got = board.windup_near(v3(&op["feet"]), n(&op["now"]), op["except"].as_u64());
                            assert_eq!(got, op["r"].as_bool().unwrap(), "near {op}");
                        }
                        "draw" => {
                            let near = (!op["near"].is_null()).then(|| v3(&op["near"]));
                            let got = board.drawable(n(&op["now"]), near, n(&op["range"]));
                            let want = op["r"].as_array().unwrap();
                            assert_eq!(got.len(), want.len(), "drawn {op}");
                            for (g, w) in got.iter().zip(want) {
                                assert_eq!(g.foe, w["id"].as_u64().unwrap());
                                for k in 0..3 {
                                    check("origin", g.blow.origin[k], &w["origin"][k]);
                                }
                                check_phase(Some(g.phase), &w["phase"]);
                                check("nearFloor", g.near_floor, &w["nearFloor"]);
                            }
                        }
                        "offset" => board.offset(v3(&op["o"])),
                        o => panic!("unknown op {o}"),
                    }
                    seen += 1;
                }
            }
            "verdict" => {
                let ai = &a[0];
                let mut v = BlowVerdict {
                    verdict: ai["_blowVerdict"].as_bool(),
                    at: opt(&ai["_blowAt"]),
                    target: ai["_blowFor"].as_str().map(String::from),
                    mult: opt(&ai["_blowMult"]),
                };
                let (hit, _) = v.connects(a[1].as_bool().unwrap(), opt(&a[2]), ai["key"].as_str());
                assert_eq!(hit, r["hit"].as_bool().unwrap(), "hit {a}");
                let scaled = blow_scaled(&mut v.mult, n(&a[3]));
                check("scaled", scaled, &r["scaled"]);
                assert!(v.mult.is_none() && r["mult"].is_null());
            }
            _ => panic!("unknown case {f}"),
        }
        seen += 1;
    }
    assert!(seen > 2000);
}
