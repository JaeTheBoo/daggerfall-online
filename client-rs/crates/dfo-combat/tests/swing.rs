//! Replays conformance/fixtures/combat/swing/swing.json (written by conformance/combat_swing.fixture.mjs from the real
//! src/characters/weaponStates.js, src/combat/swingLaw.js, the two mods' swing laws and src/combat/fpsWeapon.js) and compares every number bit for bit.

use dfo_combat::swing::*;
use dfo_combat::view::*;
use serde_json::Value;

fn fixture() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/combat/swing/swing.json");
    let text = std::fs::read_to_string(p).expect("run `node conformance/run-all.mjs` first");
    serde_json::from_str(&text).unwrap()
}

/// A JSON number; the fixture writes NaN, the infinities and -0 as strings.
fn num(v: &Value) -> f64 {
    match v.as_str() {
        Some("NaN") => f64::NAN,
        Some("Infinity") => f64::INFINITY,
        Some("-Infinity") => f64::NEG_INFINITY,
        Some("-0") => -0.0,
        _ => v.as_f64().expect("a number"),
    }
}

fn same(a: f64, b: f64, what: &str) {
    assert!(a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()), "{what}: rust {a:?} js {b:?}");
}

fn law(s: &str) -> AnimLaw {
    match s {
        "port" => AnimLaw::Port,
        "itemsBalance" => AnimLaw::ItemsBalance,
        _ => AnimLaw::RealismSpeed,
    }
}

fn ctx_of(c: &Value) -> SwingCtx {
    let w = &c["wielder"];
    SwingCtx {
        weapon_type: c["weaponType"].as_i64().unwrap(),
        wielder: (!w.is_null()).then(|| Wielder {
            strength: num(&w["strength"]),
            item: (!w["item"].is_null()).then(|| HandWeapon {
                weight: num(&w["item"]["weight"]),
                two_handed: w["item"]["twoHanded"].as_bool().unwrap(),
                family: w["item"]["family"].as_str().map(str::to_string),
            }),
            pace: w["pace"].as_array().unwrap().iter().map(num).collect(),
            law: law(w["law"].as_str().unwrap()),
        }),
    }
}

#[test]
fn the_swing_clock_over_real_fighters() {
    let f = fixture();
    let cases = f["cases"].as_array().unwrap();
    assert!(cases.len() >= 600);
    for (i, c) in cases.iter().enumerate() {
        let ctx = ctx_of(c);
        let speed = num(&c["speed"]);
        let known = ctx.wielder.is_some();
        let arg = known.then_some(&ctx);
        same(melee_weapon_anim_time(speed, arg), num(&c["animTime"]), &format!("case {i} animTime"));
        same(bow_reload_seconds(speed, arg), num(&c["bowReload"]), &format!("case {i} bowReload"));
        let pace = ctx.wielder.as_ref().map_or(0.0, |w| swing_pace_pct(&w.pace));
        same(pace, num(&c["pacePct"]), &format!("case {i} pacePct"));
        if let Some(w) = &ctx.wielder {
            let r = read_swing(ctx.weapon_type, w);
            let js = &c["read"];
            same(r.weight, num(&js["weight"]), &format!("case {i} read.weight"));
            same(r.strength, num(&js["strength"]), &format!("case {i} read.strength"));
            assert_eq!(r.two_handed, js["twoHanded"].as_bool().unwrap(), "case {i} twoHanded");
            assert_eq!(r.short_blade, js["shortBlade"].as_bool().unwrap(), "case {i} shortBlade");
            assert_eq!(r.family.as_deref(), js["family"].as_str(), "case {i} family");
        }
    }
}

#[test]
fn the_plain_laws() {
    let f = fixture();
    for l in f["laws"].as_array().unwrap() {
        let k = l["kind"].as_str().unwrap();
        let a: Vec<f64> = l["in"].as_array().unwrap().iter().map(num).collect();
        let what = format!("{k} {a:?}");
        match k {
            "tempo" => same(swing_tempo(a[0]), num(&l["out"]), &what),
            "classic" => same(melee_weapon_anim_time(a[0], None), num(&l["out"]), &what),
            "bowCooldown" => same(bow_cooldown_time(a[0]), num(&l["out"]), &what),
            "frame" => same(swing_frame_seconds(a[0], a[1], a[2]), num(&l["out"]), &what),
            "heft" => same(swing_heft(a[0], a[1]), num(&l["out"]), &what),
            "handling" => same(swing_handling(a[0] as i64, a[1] == 1.0, a[2] == 1.0), num(&l["out"]), &what),
            "gesture" => assert_eq!(gesture_direction(a[0]), l["out"].as_str().unwrap(), "{what}"),
            _ => panic!("unknown law {k}"),
        }
    }
}

fn snap_eq(m: &WeaponMachine, js: &Value, what: &str) {
    let s = js.as_array().unwrap();
    assert_eq!(m.state.index() as i64, s[0].as_i64().unwrap(), "{what} state");
    assert_eq!(m.frame, s[1].as_i64().unwrap(), "{what} frame");
    assert_eq!(m.ticks, s[2].as_i64().unwrap(), "{what} ticks");
    same(m.acc, num(&s[3]), &format!("{what} acc"));
    same(m.cooldown_until, num(&s[4]), &format!("{what} cooldownUntil"));
    same(m.now, num(&s[5]), &format!("{what} now"));
    assert_eq!(m.anim_index as i64, s[6].as_i64().unwrap(), "{what} animIndex");
    assert_eq!(m.damage_done, s[7].as_i64().unwrap() == 1, "{what} damageDone");
    assert_eq!(m.hold, s[8].as_i64().unwrap(), "{what} hold");
}

fn sched_eq(r: Option<Schedule>, js: &Value, what: &str) {
    match (r, js.as_array()) {
        (None, None) => {}
        (Some(s), Some(j)) => {
            same(s.seconds, num(&j[0]), &format!("{what} seconds"));
            same(s.hit_at, num(&j[1]), &format!("{what} hitAt"));
            same(s.step, num(&j[2]), &format!("{what} step"));
            assert_eq!(s.draw, j[3].as_i64() == Some(1), "{what} draw");
        }
        (r, _) => panic!("{what}: rust {r:?} js {js}"),
    }
}

fn state(v: &Value) -> WeaponState {
    WeaponState::from_name(v.as_str().unwrap()).unwrap()
}

fn records() -> Vec<RecordSize> {
    (0..7)
        .map(|i| RecordSize {
            width: 60.0 + i as f64 * 13.0,
            height: 40.0 + i as f64 * 7.0,
            frames: if i == 3 { 2 } else { 7 },
        })
        .collect()
}

#[test]
fn the_machine_attacked_stepped_cut_and_undrawn() {
    let f = fixture();
    let cases = f["cases"].as_array().unwrap();
    let recs = records();
    for (n, mc) in f["machines"].as_array().unwrap().iter().enumerate() {
        let init = &mc["init"];
        let mut m = WeaponMachine::new(init["isBow"].as_bool().unwrap(), init["isUnarmed"].as_bool().unwrap());
        m.bow_idle_drawn = init["bowIdleDrawn"].as_bool().unwrap();
        m.ranged = init["ranged"].as_bool().unwrap();
        m.frames = init["frames"].as_array().map(|a| {
            let mut t = [0i64; 7];
            for (i, v) in a.iter().enumerate() {
                t[i] = v.as_i64().unwrap();
            }
            t
        });
        m.tick = init["tick"].as_f64();
        m.cooldown = init["cooldown"].as_f64();
        m.hit_frame = init["hitFrame"].as_i64();
        snap_eq(&m, &init["m"], &format!("machine {n} init"));
        let ctx = mc["caseIx"].as_u64().map(|i| ctx_of(&cases[i as usize]));
        let ctx = ctx.as_ref().filter(|c| c.wielder.is_some());
        let speed = num(&mc["speed"]);
        let vt = mc["viewType"].as_i64().unwrap();
        let view = mc["view"].as_array().unwrap();
        let (vw, vh) = (num(&view[0]), num(&view[1]));
        let flip = mc["flip"].as_bool().unwrap();
        let oh = num(&mc["offsetHeight"]);
        for (k, op) in mc["ops"].as_array().unwrap().iter().enumerate() {
            let what = format!("machine {n} op {k} {}", op["op"]);
            match op["op"].as_str().unwrap() {
                "attack" => assert_eq!(m.attack(state(&op["arg"])), op["res"].as_bool().unwrap(), "{what}"),
                "cut" => match (m.cut(), op["res"].is_null()) {
                    (None, true) => {}
                    (Some(was), false) => snap_eq(&was, &op["res"], &format!("{what} was")),
                    (r, _) => panic!("{what}: rust {r:?} js {}", op["res"]),
                },
                "cancel" => assert_eq!(m.cancel_bow_draw(speed), op["res"].as_bool().unwrap(), "{what}"),
                "hold" => m.hold = op["arg"].as_i64().unwrap(),
                _ => {
                    let ev: Vec<&str> = m.step(num(&op["arg"]), speed, ctx).iter().map(|e| e.name()).collect();
                    let js: Vec<&str> = op["res"].as_array().unwrap().iter().map(|e| e.as_str().unwrap()).collect();
                    assert_eq!(ev, js, "{what} events");
                }
            }
            snap_eq(&m, &op["m"], &what);
            let dt = num(&op["dt"]);
            sched_eq(m.blow_schedule(speed, ctx, dt), &op["blow"], &format!("{what} blow"));
            sched_eq(m.shot_schedule(dt), &op["shot"], &format!("{what} shot"));
            assert_eq!(m.strike_ticks(), op["strikeTicks"].as_i64().unwrap(), "{what} strikeTicks");
            assert_eq!(m.gun_busy(), op["gunBusy"].as_bool().unwrap(), "{what} gunBusy");
            let q = weapon_quad(vw, vh, vt, &recs, m.state, m.frame, flip, oh);
            match (q, op["quad"].as_array()) {
                (None, None) => {}
                (Some(q), Some(j)) => {
                    same(q.rect.x, num(&j[0]), &format!("{what} quad x"));
                    same(q.rect.y, num(&j[1]), &format!("{what} quad y"));
                    same(q.rect.w, num(&j[2]), &format!("{what} quad w"));
                    same(q.rect.h, num(&j[3]), &format!("{what} quad h"));
                    assert_eq!(q.record as i64, j[4].as_i64().unwrap(), "{what} record");
                    assert_eq!(q.mirrored, j[5].as_i64() == Some(1), "{what} mirrored");
                }
                (q, _) => panic!("{what}: quad rust {q:?} js {}", op["quad"]),
            }
            // the view the drawing thread reads carries the machine and its clock unchanged
            let v = weapon_view(&m, vt, false, None, speed, ctx, dt);
            assert_eq!(v.state, m.state.name());
            assert_eq!(v.schedule.is_some(), !op["blow"].is_null() || !op["shot"].is_null(), "{what} view schedule");
        }
    }
}

#[test]
fn the_anim_tables() {
    let f = fixture();
    for a in f["anims"].as_array().unwrap() {
        let t = a["t"].as_i64().unwrap();
        assert_eq!(plain_weapon_type(t), a["plain"].as_i64().unwrap(), "plain {t}");
        let rows = weapon_anims(t);
        for (i, r) in a["rows"].as_array().unwrap().iter().enumerate() {
            let r = r.as_array().unwrap();
            let w = rows[i];
            assert_eq!(w.record as i64, r[0].as_i64().unwrap(), "type {t} row {i} record");
            assert_eq!(w.num_frames, r[1].as_i64().unwrap(), "type {t} row {i} frames");
            same(w.frame_per_second, num(&r[2]), &format!("type {t} row {i} fps"));
            assert_eq!(w.alignment as i64, r[3].as_i64().unwrap(), "type {t} row {i} align");
            same(w.offset, num(&r[4]), &format!("type {t} row {i} offset"));
        }
    }
}

#[test]
fn the_view_serializes_plainly() {
    let mut m = WeaponMachine::new(false, false);
    assert!(m.attack(WeaponState::StrikeRight));
    m.step(0.25, 50.0, None);
    let v = weapon_view(&m, weapon_types::LONG_BLADE, false, Some("cleave"), 50.0, None, 1.0 / 60.0);
    let j = serde_json::to_value(&v).unwrap();
    assert_eq!(j["state"], "StrikeRight");
    assert_eq!(j["frame"], 1);
    assert_eq!(j["technique"], "cleave");
    assert_eq!(j["anim"]["alignment"], "Left");
    assert!(j["schedule"]["hit_at"].as_f64().unwrap() > 0.0);
}
