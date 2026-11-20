//! The first-person view matches the JS (conformance/assets/fpview.mjs): the swing machine replayed op by op, the
//! swing and bow laws, the gesture sections, the animation tables and the item's set, the placement of every state
//! and frame, the metal dye over real WEAPON*.CIF frames, Weapon Widget's movement modules and the arm's tables.
//! Without the fixture (no ARENA2, or `node conformance/run-all.mjs` not run) each test passes empty.
use dfo_assets::cifrci::CifRciFile;
use dfo_assets::palette::DfPalette;
use dfo_fpview::arm;
use dfo_fpview::kind::{self, HeldItem, Kind};
use dfo_fpview::machine::{self as mc, Event, Machine, SwingCtx};
use dfo_fpview::widget as wd;
use dfo_render::fp_weapon::{weapon_record, weapon_sprite, weapon_tex_key, Align, WeaponState};
use dfo_ui::paperdoll::{apply_dye_to_index, DyeTarget};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/fpview.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}

/// A JS number; null is NaN (JSON writes NaN as null).
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn i(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}
fn s(v: &Value) -> &str {
    v.as_str().unwrap()
}
fn v2(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}
/// Equal as JS doubles: bit for bit, NaN equal to NaN (null in the fixture).
fn same(a: f64, v: &Value) -> bool {
    if v.is_null() {
        a.is_nan()
    } else {
        a == f(v)
    }
}
fn same2(a: [f64; 2], v: &Value) -> bool {
    same(a[0], &v[0]) && same(a[1], &v[1])
}

fn ctx_of(v: &Value) -> Option<SwingCtx> {
    if v.is_null() {
        return None;
    }
    let w = &v["w"];
    Some(SwingCtx {
        weapon_type: i(&v["weaponType"]),
        wield: w.is_object().then(|| mc::Wield {
            weight: f(&w["weight"]),
            strength: f(&w["strength"]),
            two_handed: b(&w["twoHanded"]),
            short_blade: b(&w["shortBlade"]),
        }),
        pace_pct: v.get("pace").map_or(0.0, f),
        override_tick: v.get("o").and_then(Value::as_f64),
    })
}

fn state(v: &Value) -> WeaponState {
    mc::state_named(s(v)).unwrap()
}

fn frames_of(v: &Value) -> mc::FrameTable {
    let mut t = [None; 7];
    for (k, slot) in t.iter_mut().enumerate() {
        *slot = v[STATES[k]].as_i64().map(|x| x as i32);
    }
    t
}
const STATES: [&str; 7] =
    ["Idle", "StrikeDown", "StrikeDownLeft", "StrikeLeft", "StrikeRight", "StrikeDownRight", "StrikeUp"];

fn event_name(e: &Event) -> &'static str {
    match e {
        Event::HitFrame => "hit",
        Event::Done => "done",
        Event::BowSound => "bowSound",
        Event::Undraw => "undraw",
    }
}

fn check_schedule(got: Option<mc::Schedule>, want: &Value, at: &str) {
    match got {
        None => assert!(want.is_null(), "{at}: schedule None, JS {want}"),
        Some(g) => {
            assert!(!want.is_null(), "{at}: schedule {g:?}, JS null");
            assert!(same(g.seconds, &want["seconds"]), "{at}: seconds {} vs {}", g.seconds, want["seconds"]);
            assert!(same(g.hit_at, &want["hitAt"]), "{at}: hitAt {} vs {}", g.hit_at, want["hitAt"]);
            assert!(same(g.step, &want["step"]), "{at}: step {} vs {}", g.step, want["step"]);
            assert_eq!(g.draw, b(&want["draw"]), "{at}: draw");
        }
    }
}

#[test]
fn the_machine_replays_the_js_frame_for_frame() {
    let Some(x) = fixture() else { return };
    let runs = x["machines"].as_array().unwrap();
    assert!(runs.len() > 300);
    let mut ops_seen = 0;
    for (ri, run) in runs.iter().enumerate() {
        let init = &run["init"];
        let speed = f(&run["speed"]);
        let ctx = ctx_of(&run["ctx"]);
        let mut m = Machine::new(b(&init["isBow"]), b(&init["isUnarmed"]));
        if let Some(set) = init.get("set") {
            if let Some(v) = set.get("bowIdleDrawn") {
                m.bow_idle_drawn = b(v);
            }
            if let Some(v) = set.get("ranged") {
                m.ranged = b(v);
            }
            if let Some(v) = set.get("frames") {
                m.frames = Some(frames_of(v));
            }
            m.tick = set.get("tick").and_then(Value::as_f64);
            m.cooldown = set.get("cooldown").and_then(Value::as_f64);
            m.hit_frame = set.get("hitFrame").and_then(Value::as_i64).map(|h| h as i32);
        }
        let mut dt = 0.0;
        for (oi, (op, want)) in run["ops"].as_array().unwrap().iter().zip(run["trace"].as_array().unwrap()).enumerate()
        {
            let at = format!("run {ri} op {oi} {op}");
            let result = &want["result"];
            match s(&op["op"]) {
                "attack" => assert_eq!(m.attack(state(&op["state"])), b(result), "{at}"),
                "step" => {
                    dt = f(&op["dt"]);
                    let ev: Vec<&str> = m.step(dt, speed, ctx.as_ref()).iter().map(event_name).collect();
                    let js: Vec<&str> = result.as_array().unwrap().iter().map(s).collect();
                    assert_eq!(ev, js, "{at}");
                }
                "cut" => assert_eq!(m.cut().is_some(), b(result), "{at}"),
                "cancel" => assert_eq!(m.cancel_bow_draw(speed), b(result), "{at}"),
                "set" => {
                    assert_eq!(s(&op["field"]), "hold");
                    m.hold = i(&op["value"]);
                }
                other => panic!("unknown op {other}"),
            }
            let j = &want["m"];
            assert_eq!(mc::state_name(m.state), s(&j["state"]), "{at}: state");
            assert_eq!(m.frame, i(&j["frame"]), "{at}: frame");
            assert_eq!(m.ticks, i(&j["ticks"]), "{at}: ticks");
            assert!(same(m.acc, &j["acc"]), "{at}: acc {} vs {}", m.acc, j["acc"]);
            assert!(same(m.cooldown_until, &j["cooldownUntil"]), "{at}: cooldownUntil");
            assert!(same(m.now, &j["now"]), "{at}: now");
            assert_eq!(m.anim_index as i32, i(&j["animIndex"]), "{at}: animIndex");
            assert_eq!(m.damage_done, b(&j["damageDone"]), "{at}: damageDone");
            assert_eq!(m.hold, i(&j["hold"]), "{at}: hold");
            check_schedule(m.blow_schedule(speed, ctx.as_ref(), dt), &want["blow"], &at);
            check_schedule(m.shot_schedule(dt), &want["shot"], &at);
            let left = if m.state == WeaponState::Idle { None } else { Some(m.strike_ticks()) };
            assert_eq!(left, want["ticksLeft"].as_i64().map(|t| t as i32), "{at}: strikeTicks");
            assert_eq!(m.gun_busy(), b(&want["busy"]), "{at}: busy");
            ops_seen += 1;
        }
    }
    assert!(ops_seen > 10_000, "{ops_seen}");
}

#[test]
fn the_swing_and_bow_laws_match() {
    let Some(x) = fixture() else { return };
    let l = &x["laws"];
    for r in l["meleeTime"].as_array().unwrap() {
        let c = ctx_of(&r[1]);
        assert!(same(mc::melee_anim_time(f(&r[0]), c.as_ref()), &r[2]), "{r}");
    }
    for r in l["bowCooldown"].as_array().unwrap() {
        assert!(same(mc::bow_cooldown_time(f(&r[0])), &r[1]), "{r}");
    }
    for r in l["bowReload"].as_array().unwrap() {
        let c = ctx_of(&r[1]);
        assert!(same(mc::bow_reload_seconds(f(&r[0]), c.as_ref()), &r[2]), "{r}");
    }
    for r in l["tempo"].as_array().unwrap() {
        assert!(same(mc::swing_tempo(f(&r[0])), &r[1]), "{r}");
    }
    for r in l["heft"].as_array().unwrap() {
        assert!(same(mc::swing_heft(f(&r[0]), f(&r[1])), &r[2]), "{r}");
    }
    for r in l["handling"].as_array().unwrap() {
        assert!(same(mc::swing_handling(i(&r[0]), b(&r[1]), b(&r[2])), &r[3]), "{r}");
    }
    for r in l["frameSeconds"].as_array().unwrap() {
        assert!(same(mc::swing_frame_seconds(f(&r[0]), f(&r[1]), f(&r[2])), &r[3]), "{r}");
    }
    for r in l["gesture"].as_array().unwrap() {
        assert_eq!(mc::gesture_direction(f(&r[0])), s(&r[1]), "{r}");
    }
    for r in l["canChange"].as_array().unwrap() {
        assert_eq!(mc::can_change_state(b(&r[0]), state(&r[1]), state(&r[2])), b(&r[3]), "{r}");
    }
    // The reader's weapon, a pace modifier and a mod's override, as the JS registers them.
    let lc = &x["lawsCtx"];
    for r in lc["melee"].as_array().unwrap() {
        let c = ctx_of(&r[1]);
        assert!(same(mc::melee_anim_time(f(&r[0]), c.as_ref()), &r[2]), "{r}");
    }
    for r in lc["bowReload"].as_array().unwrap() {
        let c = ctx_of(&r[1]);
        assert!(same(mc::bow_reload_seconds(f(&r[0]), c.as_ref()), &r[2]), "{r}");
    }
    let c = &l["consts"];
    let ints = |v: &Value| v.as_array().unwrap().iter().map(|n| n.as_i64().unwrap()).collect::<Vec<_>>();
    assert_eq!(ints(&c["EQUIP_DELAY_TIMES"]), mc::EQUIP_DELAY_TIMES.map(i64::from).to_vec());
    assert_eq!(ints(&c["LEFT_UNARMED_ANIMS"]), mc::LEFT_UNARMED_ANIMS.map(i64::from).to_vec());
    let dirs: Vec<&str> = c["CLICK_ATTACK_DIRECTIONS"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(dirs, mc::CLICK_ATTACK_DIRECTIONS.to_vec());
    assert!(same(mc::SWING_BASE_FRAME, &c["SWING_BASE_FRAME"]));
    assert!(same(mc::SWING_FLOOR_S, &c["SWING_FLOOR_S"]));
    assert!(same(mc::MELEE_HIT_SHARE, &c["MELEE_HIT_SHARE"]));
    assert!(same(mc::MAX_GESTURE_SECONDS, &c["MAX_GESTURE_SECONDS"]));
    assert!(same(mc::ATTACK_THRESHOLD, &c["ATTACK_THRESHOLD"]));
}

fn align_name(a: Align) -> i64 {
    // src/combat/weapon/weaponAlign.js ALIGN: Left 0, Center 1, Right 2.
    match a {
        Align::Left => 0,
        Align::Center => 1,
        Align::Right => 2,
    }
}

#[test]
fn the_animation_tables_and_the_items_sets_match() {
    let Some(x) = fixture() else { return };
    let t = &x["tables"];
    let rows = t["anims"].as_array().unwrap();
    assert_eq!(rows.len(), 21);
    for r in rows {
        let k = Kind::from_id(i(&r[0])).unwrap();
        let anims = kind::anims(k);
        for (a, j) in anims.iter().zip(r[2].as_array().unwrap()) {
            assert_eq!(a.record as i64, j["Record"].as_i64().unwrap(), "{r}");
            assert_eq!(a.num_frames as i64, j["NumFrames"].as_i64().unwrap(), "{r}");
            assert_eq!(a.fps as f64, f(&j["FramePerSecond"]), "{r}");
            assert_eq!(align_name(a.align), j["Alignment"].as_i64().unwrap(), "{r}");
            assert_eq!(a.offset, f(&j["Offset"]) as f32, "{r}");
        }
        assert_eq!(k.file_name(), r[3].as_str(), "{r}");
        assert_eq!(kind::plain(k).id(), i(&r[4]), "{r}");
    }
    for r in t["itemTypes"].as_array().unwrap() {
        let it = &r[0];
        let held = (!it.is_null()).then(|| HeldItem {
            template_index: it.get("templateIndex").and_then(Value::as_i64).unwrap_or(-1) as i32,
            enchanted: it.get("enchantments").is_some(),
            werecreature_claws: it.get("werecreatureClaws").is_some(),
            custom: None,
        });
        assert_eq!(kind::kind_for_item(held.as_ref()).id(), i(&r[1]), "{r}");
    }
}

#[test]
fn every_state_and_frame_is_placed_as_the_js_places_it() {
    let Some(x) = fixture() else { return };
    let mut n = 0;
    for q in x["tables"]["quads"].as_array().unwrap() {
        let Some(Kind::Cif(t)) = Kind::from_id(i(&q[0])) else { continue };
        let canvas = [f(&q[1][0]) as f32, f(&q[1][1]) as f32];
        let st = state(&q[2]);
        let frame = i(&q[3]) as u16;
        let rec = weapon_record(t, st);
        // The fixture's synthetic art: record r is (60 + 13r) x (50 + 9r), one frame for record 0, else five.
        let size = [60.0 + 13.0 * rec as f32, 50.0 + 9.0 * rec as f32];
        let count = if rec == 0 { 1 } else { 5 };
        let sp = weapon_sprite(canvas, t, st, frame, size, count, b(&q[4]), f(&q[5]) as f32, None);
        let want = &q[6];
        let tex: Vec<u16> = s(&want["tex"]).split(':').map(|p| p.parse().unwrap()).collect();
        assert_eq!(sp.texture, Some(weapon_tex_key(t, tex[0], tex[1])), "{q}");
        let r = &want["rect"];
        for (k, key) in ["x", "y", "w", "h"].iter().enumerate() {
            let js = f(&r[key]);
            assert!((sp.rect[k] as f64 - js).abs() < 1e-3, "{q}: {key} {} vs {js}", sp.rect[k]);
        }
        assert_eq!(sp.uv[0] > sp.uv[2], b(&want["mirrored"]), "{q}");
        n += 1;
    }
    assert!(n > 2800, "{n}");
}

#[test]
fn the_metal_dye_matches_on_real_frames() {
    let Some(x) = fixture() else { return };
    let d = &x["dyes"];
    for r in d["materialDyes"].as_array().unwrap() {
        let want = r[2].as_i64().unwrap() as u8;
        // Steel bakes undyed: the files' own colour; weaponDyeColor still names it.
        let got = kind::weapon_dye(i(&r[0])).unwrap_or(16);
        assert_eq!(got, want, "{r}");
    }
    for r in d["dyeIndex"].as_array().unwrap() {
        let dye = r[0].as_i64().unwrap() as u8;
        for (idx, want) in r[1].as_array().unwrap().iter().enumerate() {
            assert_eq!(apply_dye_to_index(idx as u8, dye, DyeTarget::WeaponsAndArmor) as i64, want.as_i64().unwrap());
        }
    }
    let Some(arena2) = dfo_assets::arena2_path() else { return };
    let read = |name: &str| {
        let hit = std::fs::read_dir(&arena2)
            .unwrap()
            .filter_map(Result::ok)
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
            .unwrap();
        std::fs::read(hit.path()).unwrap()
    };
    let pal = DfPalette::from_file(&read("ART_PAL.COL"), "ART_PAL.COL").unwrap();
    let frames = d["frames"].as_array().unwrap();
    assert!(frames.len() >= 60, "{}", frames.len());
    for r in frames {
        let file = s(&r["file"]);
        let bytes = read(file);
        let c = CifRciFile::load(&bytes, file, Some(pal.clone())).unwrap();
        let bmp = c.bitmap(i(&r["record"]), i(&r["frame"])).unwrap().unwrap();
        let (w, h) = (bmp.width as usize, bmp.height as usize);
        assert_eq!((w as i64, h as i64), (r["width"].as_i64().unwrap(), r["height"].as_i64().unwrap()), "{r}");
        let up = kind::frame_rgba(w, h, &bmp.data, &pal, kind::weapon_dye(i(&r["material"])));
        // The store's rows run bottom-up; the JS hashes them top-down.
        let mut down = Vec::with_capacity(up.len());
        for row in (0..h).rev() {
            down.extend_from_slice(&up[row * w * 4..(row + 1) * w * 4]);
        }
        assert_eq!(fnv(&down), s(&r["hash"]), "{r}");
    }
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &x in bytes {
        h = (h ^ x as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn settings() -> wd::MotionSettings {
    wd::MotionSettings {
        bob_shape: 0.5,
        move_smooth_speed: 4.0,
        bob_while_idle: true,
        bob_length: 1.0,
        bob_size_x_mod: 2.0,
        bob_size_y_mod: 2.0,
        bob_offset: 0.3,
        bob_smooth_speed: 500.0,
        inertia_scale: 500.0,
        inertia_speed: 500.0,
        inertia_forward_scale: 0.2,
        inertia_forward_speed: 0.2,
    }
}

fn motor(m: &Value) -> wd::MotorFrame {
    wd::MotorFrame {
        grounded: m.get("grounded").is_none_or(|g| g.as_bool() != Some(false)),
        crouching: m.get("crouching").is_some_and(b),
        riding: m.get("riding").is_some_and(b),
        standing: m.get("standing").is_some_and(b),
        // A NaN speed ratio is written as null; a missing base speed is left out.
        speed_ratio: m.get("speedRatio").map(f),
        base_speed: m.get("baseSpeed").map(f),
        local_vel: m.get("localVel").map(|v| [f(&v[0]), f(&v[1]), f(&v[2])]),
    }
}

#[test]
fn weapon_widgets_sheathe_bob_inertia_and_rect_match() {
    let Some(x) = fixture() else { return };
    let w = &x["widget"];
    assert_eq!(w["SHEATHE_CLIP"].as_u64().unwrap() as u32, wd::SHEATHE_CLIP);
    let mut o = wd::OffsetIn {
        offset_current: [0.0; 2],
        offset_target: [0.0; 2],
        animating: false,
        shown: true,
        equip_countdown: 0.0,
        hidden_target: wd::HIDDEN_TARGET,
    };
    for r in w["offset"].as_array().unwrap() {
        let p = &r[0];
        o.shown = p.get("shown").is_none_or(b);
        o.animating = p.get("animating").is_some_and(b);
        o.equip_countdown = p.get("equipCountdown").map_or(0.0, f);
        o.hidden_target = p.get("hiddenTarget").map_or(wd::HIDDEN_TARGET, v2);
        let n = wd::offset_step(&o, f(&r[1]), f(&r[2]));
        assert!(same2(n.offset_current, &r[3]["offsetCurrent"]), "{r}: {:?}", n.offset_current);
        assert!(same2(n.offset_target, &r[3]["offsetTarget"]), "{r}");
        assert!(same2(n.offset_current, &r[3]["delta"]), "{r}");
        o.offset_current = n.offset_current;
        o.offset_target = n.offset_target;
    }
    let st = settings();
    for r in w["bob"].as_array().unwrap() {
        let j = &r[0];
        let bin = wd::BobIn {
            move_smooth: f(&j["moveSmooth"]),
            bob_smooth: v2(&j["bobSmooth"]),
            time: f(&j["time"]),
            screen: [f(&j["screenRect"]["width"]), f(&j["screenRect"]["height"])],
            double_scale_idle: b(&j["doubleScaleIdle"]),
        };
        let n = wd::bob_step(&bin, &st, &motor(&r[1]), 1.0 / 30.0);
        assert!(same(n.move_smooth, &r[2]["moveSmooth"]), "{r}");
        assert!(same2(n.bob_smooth, &r[2]["bobSmooth"]), "{r}: {:?}", n.bob_smooth);
    }
    for r in w["inertia"].as_array().unwrap() {
        let j = &r[0];
        let nin = wd::InertiaIn {
            inertia_current: v2(&j["inertiaCurrent"]),
            inertia_target: v2(&j["inertiaTarget"]),
            inertia_forward_current: v2(&j["inertiaForwardCurrent"]),
            inertia_forward_target: v2(&j["inertiaForwardTarget"]),
            screen: [f(&j["screenRect"]["width"]), f(&j["screenRect"]["height"])],
            flip: b(&j["flip"]),
            look: v2(&j["look"]),
            cursor_active: b(&j["cursorActive"]),
            swing_held: b(&j["swingHeld"]),
        };
        let sv = wd::MotionSettings { inertia_scale: f(&r[2]), ..st };
        let n = wd::inertia_step(&nin, &sv, &motor(&r[1]), 1.0 / 60.0);
        let want = &r[3];
        assert!(same2(n.inertia_current, &want["inertiaCurrent"]), "{r}: {:?}", n.inertia_current);
        assert!(same2(n.inertia_target, &want["inertiaTarget"]), "{r}");
        assert!(same(n.inertia_speed_mod, &want["inertiaSpeedMod"]), "{r}");
        assert!(same2(n.inertia_forward_current, &want["inertiaForwardCurrent"]), "{r}");
        assert!(same2(n.inertia_forward_target, &want["inertiaForwardTarget"]), "{r}");
        assert!(same2(n.delta, &want["delta"]), "{r}");
        assert!(same2(n.scale, &want["scale"]), "{r}");
    }
    for r in w["rects"].as_array().unwrap() {
        let bse = &r[0];
        let o = &r[1];
        let opts = wd::RectOpts {
            position: v2(&o["position"]),
            scale: v2(&o["scale"]),
            offset: v2(&o["offset"]),
            flip: b(&o["flip"]),
            scale_it: b(&o["scaleIt"]),
            with_offset: b(&o["withOffset"]),
            step_interval: f(&o["stepInterval"]),
            screen_height: f(&o["screenHeight"]),
            weapon_offset_height: f(&o["weaponOffsetHeight"]),
        };
        let got = wd::widget_transform_rect([f(&bse["x"]), f(&bse["y"]), f(&bse["w"]), f(&bse["h"])], &opts);
        for (k, key) in ["x", "y", "w", "h"].iter().enumerate() {
            assert!(same(got[k], &r[2][key]), "{r}: {key} {}", got[k]);
        }
    }
    let p = &w["prims"];
    for r in p["roundHalfEven"].as_array().unwrap() {
        assert!(same(wd::round_half_even(f(&r[0])), &r[1]), "{r}");
    }
    for r in p["snap"].as_array().unwrap() {
        assert!(same(wd::snap(f(&r[0]), f(&r[1])), &r[2]), "{r}");
    }
    for r in p["moveTowards"].as_array().unwrap() {
        assert!(same(wd::move_towards(f(&r[0]), f(&r[1]), f(&r[2])), &r[3]), "{r}");
    }
    for r in p["moveTowards2"].as_array().unwrap() {
        assert!(same2(wd::move_towards2(v2(&r[0]), v2(&r[1]), f(&r[2])), &r[3]), "{r}");
    }
    for r in w["tick"].as_array().unwrap() {
        assert!(same(wd::widget_anim_tick_time(i(&r[0]), f(&r[1]), b(&r[2]), None), &r[3]), "{r}");
    }
}

fn window(v: &Value) -> arm::ClipWindow {
    arm::ClipWindow {
        start_time: f(&v["startTime"]),
        stop_time: f(&v["stopTime"]),
        time: f(&v["time"]),
        playing: v.get("playing").is_some_and(b),
    }
}

#[test]
fn the_arms_tables_match() {
    let Some(x) = fixture() else { return };
    let a = &x["arm"];
    let t = &a["mwTypes"];
    assert_eq!(i(&t["PickProbe"]), arm::mw_type::PICK_PROBE);
    assert_eq!(i(&t["HandToHand"]), arm::mw_type::HAND_TO_HAND);
    assert_eq!(i(&t["Spell"]), arm::mw_type::SPELL);
    assert_eq!(i(&t["None"]), arm::mw_type::NONE);
    for r in a["animType"].as_array().unwrap() {
        assert_eq!(arm::anim_weapon_type(i(&r[0]), b(&r[1]), b(&r[2])), i(&r[3]), "{r}");
    }
    for r in a["blowRate"].as_array().unwrap() {
        assert!(same(arm::blow_rate(f(&r[0]), f(&r[1])), &r[2]), "{r}");
    }
    let c = a["blowConsts"].as_array().unwrap();
    assert!(same(arm::BLOW_RATE_MAX, &c[0]) && same(arm::BLOW_RATE_MIN, &c[1]) && same(arm::BLOW_LEFT_MIN, &c[2]));
    for r in a["idle"].as_array().unwrap() {
        let has = b(&r[2]);
        assert_eq!(arm::idle_base_for(b(&r[0]), b(&r[1]), |_| has), s(&r[3]), "{r}");
    }
    for r in a["spell"].as_array().unwrap() {
        assert_eq!(arm::spell_attack_type(i(&r[0])), s(&r[1]), "{r}");
    }
    for r in a["completion"].as_array().unwrap() {
        let w = (!r[0].is_null()).then(|| window(&r[0]));
        assert!(same(arm::clip_completion(w.as_ref()), &r[1]), "{r}");
    }
    for r in a["stride"].as_array().unwrap() {
        if r[0].is_null() {
            assert!(r[3].is_null());
            continue;
        }
        let keys: Vec<arm::TextKey> = r[2]
            .as_array()
            .map(|ks| ks.iter().map(|k| arm::TextKey { text: s(&k["text"]).into(), time: f(&k["time"]) }).collect())
            .unwrap_or_default();
        let got = arm::stride_opposite_time(s(&r[0]["group"]), &window(&r[0]), f(&r[1]), &keys);
        match got {
            None => assert!(r[3].is_null(), "{r}"),
            Some(g) => assert!(same(g, &r[3]), "{r}: {g}"),
        }
    }
    for r in a["windows"].as_array().unwrap() {
        let rc = &r[0];
        let w = arm::fp_frame_window(
            [f(&rc["x"]), f(&rc["y"]), f(&rc["w"]), f(&rc["h"])],
            f(&r[1]),
            f(&r[2]),
            f(&r[3]),
            f(&r[4]),
            r[5].as_i64().unwrap(),
        );
        let j = &r[6];
        assert_eq!([w.k0, w.r0, w.nx, w.ny], ["k0", "r0", "nx", "ny"].map(|k| j[k].as_i64().unwrap()), "{r}");
        for (k, key) in ["x", "y", "w", "h"].iter().enumerate() {
            assert!(same(w.dst[k], &j["dst"][key]), "{r}: {key}");
        }
    }
}
