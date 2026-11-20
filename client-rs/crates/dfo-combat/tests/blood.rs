//! Holds `dfo_combat::blood` to the JS blood laws: replays every case `conformance/combat_blood.fixture.mjs` recorded
//! (the seeded streams included) and compares each answer, numbers bit for bit.

use dfo_combat::blood::*;
use serde_json::Value;

fn load() -> Vec<Value> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/combat/blood/blood.json");
    let text = std::fs::read_to_string(path).expect("run `node conformance/combat_blood.fixture.mjs` first");
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A fixture number: JSON's, or the strings it writes for the ones JSON cannot hold.
fn n(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap(),
        Value::String(s) => match s.as_str() {
            "NaN" => f64::NAN,
            "Inf" => f64::INFINITY,
            "-Inf" => f64::NEG_INFINITY,
            "-0" => -0.0,
            _ => panic!("not a number: {s}"),
        },
        _ => panic!("not a number: {v}"),
    }
}

fn v3(v: &Value) -> [f64; 3] {
    [n(&v[0]), n(&v[1]), n(&v[2])]
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn check(what: &str, got: f64, want: &Value) {
    assert!(same(got, n(want)), "{what}: got {got:?}, JS {want}");
}

fn check3(what: &str, got: [f64; 3], want: &Value) {
    for (k, g) in got.iter().enumerate() {
        check(what, *g, &want[k]);
    }
}

/// The fixture's xorshift128 on 32-bit words, as the JS writes it.
fn rng(seed: i32) -> impl FnMut() -> f64 {
    let (mut a, mut b, mut c, mut d) = (123456789i32 ^ seed, 362436069i32, 521288629i32, 88675123i32);
    move || {
        let t = a ^ a.wrapping_shl(11);
        a = b;
        b = c;
        c = d;
        d = (d ^ ((d as u32) >> 19) as i32) ^ (t ^ ((t as u32) >> 8) as i32);
        (d as u32) as f64 / 4294967296.0
    }
}

fn check_gib(what: &str, g: &Gib, want: &Value) {
    check3(what, g.pos, &want["pos"]);
    check3(what, g.vel, &want["vel"]);
    check(what, g.age, &want["age"]);
    check(what, g.acc, &want["acc"]);
    assert_eq!(g.still, want["still"].as_bool().unwrap(), "{what}");
}

#[test]
fn blood_matches_js() {
    let cases = load();
    let mut seen = std::collections::BTreeSet::new();
    let mut drops = rng(99);
    let mut gib_rng = rng(3);
    for (i, c) in cases.iter().enumerate() {
        let f = c["f"].as_str().unwrap();
        let (a, r) = (&c["a"], &c["r"]);
        let w = format!("{f} case {i}");
        seen.insert(f.to_owned());
        let b = |k: usize| a[k].as_bool().unwrap();
        match f {
            "gore" => {
                let g = Gore::of(a[0].as_str());
                let name = match g {
                    Gore::Light => "light",
                    Gore::Normal => "normal",
                    Gore::Heavy => "heavy",
                    Gore::Abattoir => "abattoir",
                };
                assert_eq!(name, r["gore"].as_str().unwrap(), "{w}");
                check(&w, g.capacity(), &r["capacity"]);
                check(&w, g.density(), &r["density"]);
            }
            "marksOn" => assert_eq!(blood_marks_on(b(0), a[1].as_str()), r.as_bool().unwrap(), "{w}"),
            "damagePercent" => check(&w, damage_percent(n(&a[0]), n(&a[1])), r),
            "ladderRate" => check(&w, ladder_rate(n(&a[0])), r),
            "scaleRate" => check(&w, scale_rate(n(&a[0]), n(&a[1])), r),
            "bloodRate" => check(&w, blood_rate(n(&a[0]), n(&a[1]), n(&a[2])), r),
            "markSize" => check(&w, mark_size(n(&a[0])), r),
            "sprayCount" => check(&w, spray_count(n(&a[0])), r),
            "sprayRadius" => check(&w, spray_radius(n(&a[0])), r),
            "sprayScale" => check(&w, spray_scale(n(&a[0])), r),
            "isOverkill" => assert_eq!(is_overkill(n(&a[0]), n(&a[1])), r.as_bool().unwrap(), "{w}"),
            "burst" => {
                check(&w, burst_rate(b(0), n(&a[1])), &r["rate"]);
                check(&w, burst_count(b(0), n(&a[1])), &r["count"]);
                check(&w, burst_reach(b(0), n(&a[1])), &r["reach"]);
            }
            "streakFor" => check(&w, streak_for(n(&a[0]), n(&a[1])), r),
            "impactStretch" => check(&w, impact_stretch(n(&a[0]), n(&a[1])), r),
            "dropSize" => check(&w, drop_size(n(&a[0]), n(&a[1]), &mut drops), r),
            "isCeilingNormal" => assert_eq!(is_ceiling_normal(v3(&a[0])), r.as_bool().unwrap(), "{w}"),
            "swingThrow" => {
                let fw = (!a[1].is_null()).then(|| v3(&a[1]));
                let got = swing_throw(a[0].as_str(), fw);
                check(&w, got[0], &r[0]);
                check(&w, got[1], &r[1]);
            }
            "bloodHit" => {
                let mh = (!a[1].is_null()).then(|| n(&a[1]));
                let fw = (!a[6].is_null()).then(|| v3(&a[6]));
                let h = blood_hit(n(&a[0]), mh, b(2), b(3), a[4].as_i64(), a[5].as_str(), fw);
                check(&w, h.damage, &r["damage"]);
                check(&w, h.max_health, &r["maxHealth"]);
                assert_eq!(h.from_player, r["fromPlayer"].as_bool().unwrap(), "{w}");
                assert_eq!(h.heavy, r["heavy"].as_bool().unwrap(), "{w}");
                check(&w, h.throw[0], &r["throw"][0]);
                check(&w, h.throw[1], &r["throw"][1]);
            }
            "looksUp" => assert_eq!(looks_up(a[0].as_i64().unwrap()), r.as_bool().unwrap(), "{w}"),
            "marksBlood" => assert_eq!(marks_blood(a[0].as_i64()), r.as_bool().unwrap(), "{w}"),
            "bleedShare" => check(&w, bleed_share(n(&a[0]), n(&a[1]), n(&a[2])), r),
            "bleedDrops" => check(&w, bleed_drops(n(&a[0])), r),
            "poolSizeAt" => check(&w, pool_size_at(n(&a[0])), r),
            "bleedLedger" => {
                let mut waits = rng(a[0].as_i64().unwrap() as i32);
                let mut ledger = BleedLedger::default();
                for (k, fr) in a[1].as_array().unwrap().iter().enumerate() {
                    let bodies: Vec<BleedBody> = fr["bodies"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|v| BleedBody {
                            id: v["id"].as_u64().unwrap(),
                            feet: v3(&v["feet"]),
                            blood_index: v["bloodIndex"].as_i64(),
                            strides: v["strides"].as_bool().unwrap(),
                            dead: v["dead"].as_bool().unwrap(),
                            corpse: v["corpse"].as_bool().unwrap(),
                            wound: v["wound"].as_bool().unwrap(),
                            health: n(&v["health"]),
                            max_health: n(&v["maxHealth"]),
                        })
                        .collect();
                    let got = ledger.tick(n(&fr["dt"]), &bodies, &mut waits);
                    let want = r[k].as_array().unwrap();
                    let w = format!("{w} frame {k}");
                    assert_eq!(got.len(), want.len(), "{w}: {got:?} vs {want:?}");
                    for (e, x) in got.iter().zip(want) {
                        let body = x["body"].as_u64().unwrap();
                        match *e {
                            BleedEvent::Step { body: id, pos, forward } => {
                                assert_eq!((x["kind"].as_str(), id), (Some("step"), body), "{w}");
                                check3(&w, pos, &x["pos"]);
                                check3(&w, forward, &x["forward"]);
                            }
                            BleedEvent::Pool { body: id, pos, blood_index } => {
                                assert_eq!((x["kind"].as_str(), id), (Some("pool"), body), "{w}");
                                check3(&w, pos, &x["pos"]);
                                assert_eq!(Some(blood_index), x["bloodIndex"].as_i64(), "{w}");
                            }
                            BleedEvent::Drip { body: id, pos, blood_index, count, share } => {
                                assert_eq!((x["kind"].as_str(), id), (Some("drip"), body), "{w}");
                                check3(&w, pos, &x["pos"]);
                                assert_eq!(Some(blood_index), x["bloodIndex"].as_i64(), "{w}");
                                check(&w, count, &x["count"]);
                                check(&w, share, &x["share"]);
                            }
                        }
                    }
                }
            }
            "gibs" => {
                let mut gibs = throw_gibs([1.0, 2.0, 3.0], &mut gib_rng, n(&a[1]));
                assert_eq!(gibs.len() as u64, r["first"].as_u64().unwrap(), "{w}");
                for (k, fr) in r["trace"].as_array().unwrap().iter().enumerate() {
                    let dt = n(&fr["dt"]);
                    let w = format!("{w} frame {k}");
                    let steps: Vec<Option<GibMove>> = gibs
                        .iter_mut()
                        .map(|g| {
                            let s = gib_step(g, dt);
                            match s {
                                Some(s) if s.to[1] < -2.0 => gib_land(g, Some([s.to[0], -2.0, s.to[2]])),
                                Some(s) => gib_fly(g, &s),
                                None => {}
                            }
                            s
                        })
                        .collect();
                    for (s, want) in steps.iter().zip(fr["steps"].as_array().unwrap()) {
                        match s {
                            None => assert!(want.is_null(), "{w}"),
                            Some(s) => {
                                check3(&w, s.from, &want["from"]);
                                check3(&w, s.dir, &want["dir"]);
                                check(&w, s.dist, &want["dist"]);
                                check3(&w, s.to, &want["to"]);
                            }
                        }
                    }
                    for (g, want) in gibs.iter().zip(fr["gibs"].as_array().unwrap()) {
                        check_gib(&w, g, want);
                    }
                }
            }
            "dripFrom" => check_gib(&w, &drip_from(v3(&a[0])), r),
            "gibSprayOrigin" => check3(&w, gib_spray_origin(&drip_from(v3(&a[0]))), r),
            "dryStage" => check(&w, dry_stage(n(&a[0])), r),
            "wetAt" => check(&w, wet_at(n(&a[0])), r),
            other => panic!("unknown case {other}"),
        }
    }
    assert_eq!(seen.len(), 29, "every law was recorded: {seen:?}");
}

#[test]
fn shift_moves_every_gib() {
    let mut gibs = [drip_from([0.0; 3]), drip_from([1.0, 1.0, 1.0])];
    assert_eq!(shift_gibs(&mut gibs, [1.0, 2.0, 3.0]), 2);
    assert_eq!(gibs[1].pos, [2.0, 3.0, 4.0]);
}
