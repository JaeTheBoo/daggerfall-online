//! The guns and the bow against the JS: every number in conformance/fixtures/combat/gun, bit for bit.
//! The fixtures are written by `node conformance/combat_gun.fixture.mjs` (run-all.mjs runs it).

use dfo_combat::gun::*;
use serde_json::Value;
use std::path::PathBuf;

fn fixture(name: &str) -> Value {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/combat/gun").join(name);
    let text = std::fs::read_to_string(&p)
        .unwrap_or_else(|_| panic!("{name} missing: run `node conformance/combat_gun.fixture.mjs` in client-rs"));
    serde_json::from_str(&text).expect("fixture JSON")
}

/// A JSON number, or the string the fixture writes for -0, Infinity and NaN.
fn n(v: &Value) -> f64 {
    match v {
        Value::Number(x) => x.as_f64().unwrap(),
        Value::String(s) => match s.as_str() {
            "-0" => -0.0,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            "NaN" => f64::NAN,
            _ => panic!("not a number: {s}"),
        },
        Value::Null => f64::NAN,
        _ => panic!("not a number: {v}"),
    }
}

#[track_caller]
fn same(a: f64, b: &Value, what: &str) {
    let b = n(b);
    assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{what}: rust {a:?} js {b:?}");
}

fn hand(v: &Value) -> Hand {
    match v.as_str() {
        Some("L") => Hand::L,
        _ => Hand::R,
    }
}

fn hands(v: &Value) -> Vec<Hand> {
    v.as_array().unwrap().iter().map(hand).collect()
}

fn ev(e: Option<GunEvent>) -> Value {
    e.map_or(Value::Null, |e| Value::String(e.name().into()))
}

#[test]
fn gun_machine_matches_js() {
    for case in fixture("machine.json").as_array().unwrap() {
        let mut m = GunMachine::new(n(&case["fps"]), n(&case["cooldownMs"]), n(&case["hitFrame"]), n(&case["frames"]));
        for (i, s) in case["steps"].as_array().unwrap().iter().enumerate() {
            match s["k"].as_str().unwrap() {
                "fire" => assert_eq!(m.fire(), s["ok"].as_bool().unwrap(), "fire {i}"),
                "trigger" => m.trigger = s["on"].as_bool().unwrap(),
                _ => assert_eq!(ev(m.step(n(&s["dt"]))), s["ev"], "event {i}"),
            }
            assert_eq!(m.state.name(), s["state"].as_str().unwrap(), "state {i}");
            same(m.frame, &s["frame"], "frame");
            assert_eq!(m.shots, s["shots"].as_u64().unwrap());
            same(m.t, &s["t"], "t");
            same(m.cool, &s["cool"], "cool");
            same(m.cooled_ms(), &s["cooled"], "cooled");
            assert_eq!(m.hit_this_shot, s["hit"].as_bool().unwrap());
        }
    }
}

fn mstate(m: &GunMachine, v: &Value, what: &str) {
    assert_eq!(m.state.name(), v[0].as_str().unwrap(), "{what} state");
    same(m.frame, &v[1], what);
    assert_eq!(m.shots, v[2].as_u64().unwrap());
    same(m.t, &v[3], what);
    same(m.cool, &v[4], what);
}

#[test]
fn pistol_pair_matches_js() {
    for case in fixture("pair.json").as_array().unwrap() {
        let trigger = match case["trigger"].as_str().unwrap() {
            "single" => PairTrigger::Single,
            "alternate" => PairTrigger::Alternate,
            "volley" => PairTrigger::Volley,
            _ => PairTrigger::PerHand,
        };
        let mut p = Pair::new(trigger, hand(&case["lead"]), PISTOLET_FEEL.fps, PISTOLET_FEEL.reload_ms, 1.0);
        for (i, s) in case["steps"].as_array().unwrap().iter().enumerate() {
            match s["k"].as_str().unwrap() {
                "pull" => {
                    let b = s["button"].as_u64().unwrap() as u8;
                    assert_eq!(p.pick(b), hands(&s["pick"]), "pick {i}");
                    assert_eq!(p.pull(b), hands(&s["fired"]), "pull {i}");
                }
                "fireHand" => assert_eq!(p.fire_hand(hand(&s["h"])), hands(&s["fired"]), "fireHand {i}"),
                _ => {
                    let e = p.step(n(&s["dt"]));
                    assert_eq!(ev(e[0]), s["ev"][0], "R event {i}");
                    assert_eq!(ev(e[1]), s["ev"][1], "L event {i}");
                }
            }
            mstate(&p.r, &s["R"], "R");
            mstate(&p.l, &s["L"], "L");
            same(p.t, &s["t"], "t");
            same(p.last_end, &s["lastEnd"], "lastEnd");
            assert_eq!(p.last.map(|h| h.name()), s["last"].as_str(), "last {i}");
            assert_eq!(p.order.to_vec(), hands(&s["order"]), "order {i}");
            assert_eq!(p.hands(), hands(&s["hands"]));
            match (&p.last_shot, &s["lastShot"]) {
                (None, Value::Null) => {}
                (Some(shot), v) => {
                    assert_eq!(shot.hand, hand(&v["hand"]));
                    assert_eq!(shot.off, v["off"].as_bool().unwrap(), "off {i}");
                    assert_eq!(shot.flurry, v["flurry"].as_bool().unwrap(), "flurry {i}");
                }
                (a, b) => panic!("lastShot {i}: {a:?} {b}"),
            }
        }
    }
}

fn feel_of(v: &Value, f: &GunFeel) {
    for (k, x) in [
        ("fps", f.fps),
        ("reloadMs", f.reload_ms),
        ("hitFrame", f.hit_frame),
        ("kick", f.kick),
        ("back", f.back),
        ("stiff", f.stiff),
        ("damp", f.damp),
        ("shake", f.shake),
        ("shakeRot", f.shake_rot),
        ("shakeFreq", f.shake_freq),
        ("shakeDecay", f.shake_decay),
        ("roomShake", f.room_shake),
        ("sfxVolume", f.sfx_volume),
        ("sfxVary", f.sfx_vary),
        ("raise", f.raise),
        ("flashLight", f.flash_light),
        ("flashGain", f.flash_gain),
        ("flashRange", f.flash_range),
    ] {
        same(x, &v[k], k);
    }
    same(f.hidden_target[1], &v["hiddenTarget"][1], "hiddenTarget");
    same(f.sheath_target[1], &v["sheathTarget"][1], "sheathTarget");
}

#[test]
fn gun_feel_matches_js() {
    let f = fixture("feel.json");
    let c = &f["consts"];
    same(GUN_TICK_SECONDS, &c["GUN_TICK_SECONDS"], "tick");
    same(GUN_COOLDOWN_SECONDS, &c["GUN_COOLDOWN_SECONDS"], "cool");
    same(PISTOLET_TICK_SECONDS, &c["PISTOLET_TICK_SECONDS"], "ptick");
    same(PISTOLET_COOLDOWN_SECONDS, &c["PISTOLET_COOLDOWN_SECONDS"], "pcool");
    same(RELOAD_CLOSE_LEAD, &c["RELOAD_CLOSE_LEAD"], "lead");
    feel_of(&c["GUN_FEEL"], &GUN_FEEL);
    feel_of(&c["PISTOLET_FEEL"], &PISTOLET_FEEL);
    same(GUN_FEEL.width_pct, &c["GUN_FEEL"]["widthPct"], "widthPct");
    same(PISTOLET_FEEL.scale, &c["PISTOLET_FEEL"]["scale"], "scale");
    same(PISTOLET_FEEL.alpha_cut, &c["PISTOLET_FEEL"]["alphaCut"], "alphaCut");
    let a = &c["ARM_GUN_FEEL"];
    same(ARM_GUN_FEEL.kick_deg_per_px, &a["kickDegPerPx"], "arm");
    same(ARM_GUN_FEEL.reload_out, &a["reloadOut"], "arm");
    for (i, p) in ARM_GUN_FEEL.pivot.iter().enumerate() {
        same(*p, &a["pivot"][i], "pivot");
    }
    for r in f["reload"].as_array().unwrap() {
        same(thunderlock_reload_seconds(n(&r[0])), &r[1], "reload");
    }
    for g in f["glow"].as_array().unwrap() {
        let on = g[0].as_bool().unwrap();
        let fr = n(&g[1]);
        same(muzzle_glow(on, fr, &MUZZLE_CURVE), &g[2], "glow default");
        same(muzzle_glow(on, fr, &MUZZLE_CURVE), &g[3], "glow");
        same(muzzle_glow(on, fr, &THUNDERLOCK_MUZZLE_CURVE), &g[4], "glow tl");
    }
    for p in f["pitch"].as_array().unwrap() {
        same(gun_pitch(n(&p[0]), &GUN_FEEL), &p[1], "pitch");
        same(gun_pitch(n(&p[0]), &PISTOLET_FEEL), &p[2], "pitch p");
    }
    for p in f["noise"].as_array().unwrap() {
        same(shake_noise(n(&p[0]), n(&p[1])), &p[2], "noise");
    }
    for t in f["recoil"].as_array().unwrap() {
        let mut rc = Recoil::with(n(&t["kick"]), n(&t["stiff"]), n(&t["damp"]), n(&t["back"]));
        for s in t["steps"].as_array().unwrap() {
            if s["k"] == "punch" {
                rc.punch(n(&s["a"]));
                same(rc.x, &s["x"], "rx");
                same(rc.y, &s["y"], "ry");
            } else {
                let o = rc.step(n(&s["dt"]));
                same(o[0], &s["ox"], "ox");
                same(o[1], &s["oy"], "oy");
                same(rc.vx, &s["vx"], "vx");
                same(rc.vy, &s["vy"], "vy");
            }
        }
    }
    for t in f["shake"].as_array().unwrap() {
        let mut sh = ScreenShake::with(n(&t["amount"]), n(&t["decay"]), n(&t["freq"]), n(&t["rot"]));
        for s in t["steps"].as_array().unwrap() {
            if s["k"] == "punch" {
                sh.punch(n(&s["a"]));
            } else {
                let o = sh.step(n(&s["dt"]));
                same(o.x, &s["x"], "sx");
                same(o.y, &s["y"], "sy");
                same(o.rot, &s["rot"], "srot");
                same(sh.t, &s["t"], "st");
            }
            same(sh.trauma, &s["trauma"], "trauma");
        }
    }
    let share = |v: &Value| if v.is_null() { None } else { Some(n(v)) };
    for d in f["dip"].as_array().unwrap() {
        same(reload_dip(share(&d[0]), &ARM_GUN_FEEL), &d[1], "dip");
    }
    for p in f["pose"].as_array().unwrap() {
        let o = arm_gun_pose(n(&p[0]), share(&p[1]), &ARM_GUN_FEEL);
        same(o.pitch, &p[2], "pose pitch");
        same(o.back, &p[3], "pose back");
        same(o.down, &p[4], "pose down");
    }
    for m in f["matrix"].as_array().unwrap() {
        let pose = arm_gun_pose(n(&m[0]), share(&m[1]), &ARM_GUN_FEEL);
        let k = arm_kick_matrix(pose, n(&m[2]), ARM_GUN_FEEL.pivot);
        for (i, x) in k.iter().enumerate() {
            same(*x, &m[3][i], "matrix");
        }
    }
    for t in f["rifle"].as_array().unwrap() {
        let mut s = if t["start"].is_null() {
            RifleStance::default()
        } else {
            RifleStance {
                w: n(&t["start"]["w"]),
                ready: n(&t["start"]["ready"]),
                since: n(&t["start"]["since"]),
                free: None,
            }
        };
        for st in t["steps"].as_array().unwrap() {
            let i = &st["in"];
            s = rifle_stance_step(
                s,
                RifleInput {
                    wanted: i["wanted"].as_bool().unwrap(),
                    shooting: i["shooting"].as_bool().unwrap(),
                    combat: i["combat"].as_bool().unwrap(),
                    free: i["free"].as_bool().unwrap(),
                    dt: n(&i["dt"]),
                },
            );
            same(s.w, &st["w"], "rifle w");
            same(s.ready, &st["ready"], "rifle ready");
            same(s.since, &st["since"], "rifle since");
            same(s.free.unwrap(), &st["free"], "rifle free");
        }
    }
}

fn rect(r: Rect, v: &Value, what: &str) {
    same(r.x, &v["x"], what);
    same(r.y, &v["y"], what);
    same(r.w, &v["w"], what);
    same(r.h, &v["h"], what);
}

fn rect_of(v: &Value) -> Rect {
    Rect { x: n(&v["x"]), y: n(&v["y"]), w: n(&v["w"]), h: n(&v["h"]) }
}

#[test]
fn gun_sheet_matches_js() {
    let f = fixture("sheet.json");
    same(FIRE_FRAMES, &f["fireFrames"], "frames");
    same(SHEET_GRID.badge_gutter, &f["grid"]["badgeGutter"], "gutter");
    let other = SheetGrid { cols: 4.0, rows: 3.0, badge_gutter: 0.125 };
    for r in f["rects"].as_array().unwrap() {
        let (i, w, h) = (n(&r[0]), n(&r[1]), n(&r[2]));
        rect(cell_rect(i, w, h, SHEET_GRID), &r[3], "cell");
        rect(cell_rect(i, w, h, other), &r[4], "cell other");
    }
    for b in f["boxes"].as_array().unwrap() {
        let list: Vec<Option<Rect>> =
            b["list"].as_array().unwrap().iter().map(|v| if v.is_null() { None } else { Some(rect_of(v)) }).collect();
        let u = union_box(&list);
        match (&u, &b["union"]) {
            (None, Value::Null) => {}
            (Some(u), v) => rect(*u, v, "union"),
            (a, v) => panic!("union {a:?} {v}"),
        }
        if let Some(u) = u {
            rect(union_draw_rect(rect_of(&b["anchorRect"]), rect_of(&b["anchor"]), u), &b["draw"], "draw");
        }
    }
    for p in f["places"].as_array().unwrap() {
        let i = &p["in"];
        let pl = Placement {
            canvas_w: n(&i["canvasW"]),
            canvas_h: n(&i["canvasH"]),
            frame_w: n(&i["frameW"]),
            frame_h: n(&i["frameH"]),
            width_pct: n(&i["widthPct"]),
            align: Align::from_index(i["align"].as_i64().unwrap()).unwrap(),
            offset: n(&i["offset"]),
            flip: i["flip"].as_bool().unwrap(),
            offset_height: n(&i["offsetHeight"]),
        };
        rect(place_sprite(pl), &p["out"], "place");
    }
    for (s, strip) in f["strips"].as_array().unwrap().iter().zip([PISTOL_STRIP, THUNDERLOCK_STRIP]) {
        same(strip.frames, &s["frames"], "strip frames");
        assert_eq!(strip.file, s["file"].as_str().unwrap());
        for (k, i) in [0.0, 1.0, 5.0, 6.0, 9.0].iter().enumerate() {
            rect(strip_cell_rect(*i, strip), &s["cells"][k], "strip cell");
        }
    }
}

fn kind_of(tpl: &Value) -> BowKind {
    bow_kind_of(tpl.as_i64())
}

#[test]
fn bow_bloom_matches_js() {
    let f = fixture("bloom.json");
    for trace in f["bloom"].as_array().unwrap() {
        let mut b = BowBloom::default();
        for s in trace.as_array().unwrap() {
            let now = n(&s["now"]);
            same(b.now(now), &s["before"], "before");
            let kind = if s["kindGiven"].as_bool().unwrap() { Some(kind_of(&s["tpl"])) } else { None };
            let rolls: Vec<f64> = s["rolls"].as_array().unwrap().iter().map(n).collect();
            let mut k = 0;
            let mut rand = || {
                k += 1;
                rolls[k - 1]
            };
            let dir = [n(&s["dir"][0]), n(&s["dir"][1]), n(&s["dir"][2])];
            let shot = b.shot(dir, now, &mut rand, kind.as_ref());
            assert_eq!(k as u64, s["used"].as_u64().unwrap(), "rolls used");
            for (i, x) in shot.iter().enumerate() {
                same(*x, &s["shot"][i], "shot");
            }
            let stamp = b.shot_stamp(s["tpl"].as_i64(), now + 0.001);
            same(stamp.fast, &s["stamp"]["fast"], "fast");
            same(stamp.pull, &s["stamp"]["pull"], "pull");
            same(b.now(now + 0.3), &s["after"], "after");
        }
    }
    for x in f["fast"].as_array().unwrap() {
        let (st, since) = (n(&x[0]), n(&x[1]));
        same(bow_fast_stacks(st, since, None), &x[2], "stacks");
        same(bow_fast_stacks(st, since, Some(&SHORT_BOW)), &x[3], "stacks short");
        same(bow_fast_stacks(st, since, Some(&LONG_BOW)), &x[4], "stacks long");
    }
    let mut b = BowBloom::default();
    for x in f["fastShots"].as_array().unwrap() {
        let kind = if x[1].is_null() { None } else { Some(kind_of(&x[1])) };
        same(b.fast_shot(n(&x[0]), kind.as_ref()), &x[2], "fast shot");
    }
    // Number(null) is 0
    let num = |v: &Value| if v.is_null() { 0.0 } else { n(v) };
    for x in f["dmg"].as_array().unwrap() {
        same(bow_fast_damage(num(&x[0]), num(&x[1]), n(&x[2])), &x[3], "dmg");
    }
}

#[test]
fn arrow_rules_match_js() {
    let f = fixture("arrow.json");
    let kind = |v: &Value| ShaftKind {
        from_player: v["fromPlayer"].as_bool().unwrap_or(false),
        visual: v["visual"].as_bool().unwrap_or(false),
        summoned: v["summoned"].as_bool().unwrap(),
        gun_round: v["gun"].as_bool().unwrap(),
    };
    for k in f["kinds"].as_array().unwrap() {
        assert_eq!(stickable(kind(k), false), k["stick"].as_bool().unwrap(), "{k}");
    }
    let h = |x: f64, z: f64| 0.1 * x - 0.05 * z + 1.0;
    for e in f["entries"].as_array().unwrap() {
        let p = |v: &Value| [n(&v[0]), n(&v[1]), n(&v[2])];
        let g = ground_entry(p(&e[0]), p(&e[1]), &h);
        for i in 0..3 {
            same(g[i], &e[2][i], "entry");
        }
    }
    for s in f["setBack"].as_array().unwrap() {
        let b = s[0].as_array().map(|a| [n(&a[0]), n(&a[1]), n(&a[2]), n(&a[3])]);
        same(stuck_arrow_set_back(b), &s[1], "setBack");
    }
    for c in f["pierce"].as_array().unwrap() {
        let mut t = if c["pierce"].is_null() {
            None
        } else {
            Some(TechniqueShaft { pierce: n(&c["pierce"]), ..Default::default() })
        };
        for s in c["seq"].as_array().unwrap() {
            assert_eq!(technique_pierces(t.as_mut(), s[0].as_u64().unwrap()), s[1].as_bool().unwrap(), "pierce");
            same(shaft_sequence(t.as_mut(), n(&s[2])), &s[3], "seq");
        }
    }
    for s in f["shSeq"].as_array().unwrap() {
        let q = n(&s[0]);
        let mut t = TechniqueShaft { pierce: 3.0, struck: vec![1], seq: None };
        // the fixture's seq is (q - 1) & 0x7fffffff, the JS's own reading
        t.seq = Some(f64::from(((q - 1.0) as i64 as i32) & 0x7fffffff));
        same(shaft_sequence(Some(&mut t), q), &s[1], "shaft seq");
    }
    for l in f["lodge"].as_array().unwrap() {
        let roll = n(&l["roll"]);
        let mut used = 0;
        let mut rolls = || {
            used += 1;
            roll
        };
        let m = ShaftKind {
            summoned: l["summoned"].as_bool().unwrap(),
            gun_round: l["gun"].as_bool().unwrap(),
            ..Default::default()
        };
        assert_eq!(lodges(l["items"].as_bool().unwrap(), m, &mut rolls), l["did"].as_bool().unwrap(), "{l}");
        assert_eq!(used as u64, l["used"].as_u64().unwrap());
    }
}
