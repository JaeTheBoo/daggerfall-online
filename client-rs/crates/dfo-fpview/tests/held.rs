//! What the hands hold matches the JS (conformance/assets/heldrigs.mjs): Shield Widget's sprite pick, its settings
//! reader and the component traced frame by frame (src/combat/shieldWidget.js), the two hands' law
//! (src/combat/twoHands/handsLaw.js, as src/combat/twoHands/twoHands.js reads it) and the Thunderlock's frame (src/combat/gun/
//! src/combat/gun/gunViewmodel.js). Bit for bit. Without the fixture (`node conformance/run-part.mjs heldrigs`) each test passes empty.
use dfo_fpview::gun as g;
use dfo_fpview::shield_widget as sw;
use dfo_fpview::two_hands as th;
use dfo_fpview::widget::{MotionSettings, MotorFrame};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/heldrigs.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn i(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn same(a: f64, v: &Value, what: &str) {
    assert!(a == f(v) || (a.is_nan() && v.is_null()), "{what}: {a} against {v}");
}

#[test]
fn the_shield_sprite_is_picked_as_the_js() {
    let Some(fx) = fixture() else { return };
    let t = &fx["shield"]["tables"];
    for p in t["picks"].as_array().unwrap() {
        let item = sw::ShieldItem {
            is_shield: true,
            template_index: i(&p[0]),
            native_material_value: i(&p[1]),
            condition_percentage: f(&p[2]),
            cover_template: None,
        };
        assert_eq!(sw::shield_texture_index(Some(&item), 60, 30), i(&p[3]), "{p}");
    }
    for n in t["names"].as_array().unwrap() {
        assert_eq!(sw::shield_texture_name(i(&n[0])), (i(&n[1]), i(&n[2]), i(&n[3])));
    }
    for p in t["parts"].as_array().unwrap() {
        let item = sw::ShieldItem {
            is_shield: true,
            template_index: i(&p[0]),
            native_material_value: 0,
            condition_percentage: 100.0,
            cover_template: None,
        };
        let want: Vec<i32> = p[1].as_array().unwrap().iter().map(i).collect();
        let got: Vec<i32> = (0..7).filter(|bp| sw::is_part_shielded(&item, *bp)).collect();
        assert_eq!(got, want);
    }
    for g in t["groups"].as_array().unwrap() {
        let item = g[0].as_i64().map(|t| sw::ShieldItem {
            is_shield: true,
            template_index: t as i32,
            native_material_value: 0,
            condition_percentage: 100.0,
            cover_template: None,
        });
        assert_eq!(sw::shield_animation_group(item.as_ref()), g[1].as_str().unwrap());
    }
}

fn settings_of(obj: &Value) -> sw::ShieldSettings {
    sw::read_shield_settings(&|k| match &obj[k] {
        Value::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
        Value::Number(n) => n.as_f64(),
        _ => None,
    })
}
fn item_of(v: &Value) -> Option<sw::ShieldItem> {
    v.is_object().then(|| sw::ShieldItem {
        is_shield: b(&v["isShield"]),
        template_index: i(&v["templateIndex"]),
        native_material_value: i(&v["nativeMaterialValue"]),
        condition_percentage: f(&v["conditionPercentage"]),
        cover_template: v["coverTemplate"].as_i64().map(|t| t as i32),
    })
}
fn rect_of(v: &Value) -> sw::Rect {
    sw::Rect { x: f(&v["x"]), y: f(&v["y"]), width: f(&v["width"]), height: f(&v["height"]) }
}
fn same_rect(a: sw::Rect, v: &Value, what: &str) {
    same(a.x, &v["x"], what);
    same(a.y, &v["y"], what);
    same(a.width, &v["width"], what);
    same(a.height, &v["height"], what);
}

#[test]
fn the_shield_widget_steps_as_the_js() {
    let Some(fx) = fixture() else { return };
    let live = f(&fx["liveSpeed"]);
    for tr in fx["shield"]["traces"].as_array().unwrap() {
        let name = tr["name"].as_str().unwrap();
        let s = settings_of(&tr["settings"]);
        let d = &tr["derived"];
        same(s.offset_speed, &d["offsetSpeed"], "offsetSpeed");
        same(s.animation_time, &d["animationTime"], "animationTime");
        same(s.bob_length, &d["bobLength"], "bobLength");
        same(s.bob_shape, &d["bobShape"], "bobShape");
        same(s.inertia_forward_scale, &d["inertiaForwardScale"], "inertiaForwardScale");
        same(s.recoil_speed, &d["recoilSpeed"], "recoilSpeed");
        assert_eq!(s.scale_texture_factor, i(&d["scaleTextureFactor"]));
        assert_eq!(s.when_sheathed, i(&d["whenSheathed"]));
        assert_eq!(
            (s.animated, s.recoil_offset, s.lock_aspect_ratio),
            (b(&d["animated"]), b(&d["recoilOffset"]), b(&d["lockAspectRatio"]))
        );
        let mut k = 0u32;
        let mut w = sw::ShieldWidget::new(
            s.clone(),
            Box::new(|i| (0..600).contains(&i).then_some((60.0 + (i % 7) as f64, 50.0 + (i % 5) as f64))),
            Box::new(move || {
                k += 1;
                (k as f64 * 0.137) % 1.0
            }),
            b(&tr["leftHanded"]),
        );
        for (n, (fr, out)) in tr["frames"].as_array().unwrap().iter().zip(tr["out"].as_array().unwrap()).enumerate() {
            let what = format!("{name} frame {n}");
            if let Some(v) = fr["thirdPerson"].as_bool() {
                w.is_in_third_person = v;
            }
            if b(&fr["off"]) {
                sw::ShieldWidget::off_frame();
            }
            let c = &fr["ctx"];
            let m = &c["motor"];
            let l = &c["look"];
            let md = m["moveDirectionLocal"].as_array().unwrap();
            w.late_update(
                &s,
                sw::ShieldFrame {
                    dt: f(&c["dt"]),
                    time: f(&c["time"]),
                    screen_rect: c["screenRect"].is_object().then(|| rect_of(&c["screenRect"])),
                    large_hud_height: f(&c["largeHudHeight"]),
                    item: item_of(&c["item"]),
                    attacking: b(&c["attacking"]),
                    sheathed: b(&c["sheathed"]),
                    casting_anim: b(&c["castingAnim"]),
                    has_ready_spell: b(&c["hasReadySpell"]),
                    equip_countdown_left_hand: f(&c["equipCountdownLeftHand"]),
                    is_climbing: b(&c["isClimbing"]),
                    is_paused: b(&c["isPaused"]),
                    load_in_progress: b(&c["loadInProgress"]),
                    live_speed: c["entity"].is_object().then_some(live),
                    motor: sw::ShieldMotor {
                        speed: f(&m["speed"]),
                        base_speed: f(&m["baseSpeed"]),
                        is_grounded: b(&m["isGrounded"]),
                        is_crouching: b(&m["isCrouching"]),
                        is_riding: b(&m["isRiding"]),
                        is_standing_still: b(&m["isStandingStill"]),
                        move_direction_local: [f(&md[0]), f(&md[1]), f(&md[2])],
                    },
                    look: sw::ShieldLook {
                        x: f(&l["x"]),
                        y: f(&l["y"]),
                        cursor_active: b(&l["cursorActive"]),
                        swing_action: b(&l["swingAction"]),
                    },
                },
            );
            let h = &fr["hit"];
            if h.is_object() {
                w.on_attack_damage_calculated(
                    b(&h["targetIsPlayer"]),
                    i(&h["bodyPart"]),
                    f(&h["damage"]),
                    item_of(&h["item"]).as_ref(),
                );
            }
            let dr = w.draw_rect();
            w.end_of_frame();
            assert_eq!(w.shield_texture, i(&out["textureIndex"]), "{what} texture");
            assert_eq!(w.frame_current, i(&out["frame"]), "{what} frame");
            assert_eq!(w.animating(), b(&out["animating"]), "{what} animating");
            assert_eq!(w.recoiling(), b(&out["recoiling"]), "{what} recoiling");
            same_rect(w.position_current, &out["rect"], &format!("{what} rect"));
            same_rect(w.position_target, &out["target"], &format!("{what} target"));
            match dr {
                None => assert!(out["drawRect"].is_null(), "{what}: no draw against {}", out["drawRect"]),
                Some(r) => same_rect(r, &out["drawRect"], &format!("{what} draw")),
            }
            for k in 0..2 {
                same(w.position[k], &out["position"][k], &format!("{what} position"));
                same(w.scale[k], &out["scale"][k], &format!("{what} scale"));
            }
            let sounds: Vec<u32> =
                out["sounds"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
            assert_eq!(w.sounds, sounds, "{what} sounds");
            w.sounds.clear();
        }
    }
}

fn hand(v: &Value) -> th::Hand {
    if v == "L" {
        th::Hand::L
    } else {
        th::Hand::R
    }
}

#[test]
fn the_two_hands_law_is_the_js() {
    let Some(fx) = fixture() else { return };
    let h = &fx["hands"];
    let painted =
        |s: &str| th::MELEE_STATES.iter().position(|x| *x == s).map_or(th::Hand::R, |r| th::MELEE_PAINTED_ARM[r]);
    for p in h["pictures"].as_array().unwrap() {
        let (hd, lh, st) = (hand(&p[0]), b(&p[1]), p[2].as_str().unwrap());
        let (s1, m1) = th::strike_picture(hd, st, lh, &painted);
        assert_eq!((s1, m1), (p[3]["state"].as_str().unwrap(), b(&p[3]["mirror"])), "{p}");
        let (s2, m2) = th::strike_picture(hd, st, lh, &|_| th::Hand::R);
        assert_eq!((s2, m2), (p[4]["state"].as_str().unwrap(), b(&p[4]["mirror"])), "{p}");
    }
    for e in h["eases"].as_array().unwrap() {
        same(th::guard_step(f(&e[0]), b(&e[1]), f(&e[2])), &e[3], "guard step");
    }
    for o in h["offsets"].as_array().unwrap() {
        let r = th::guard_offset(f(&o[0]), o[1] == "left", 1.37, 0.6, hand(&o[2]), o[3].as_f64());
        same(r[0], &o[4][0], "guard x");
        same(r[1], &o[4][1], "guard y");
    }
    for (n, s) in h["follow"].as_array().unwrap().iter().enumerate() {
        let bob = s[1].as_f64().map(th::run_phase_of_bob);
        same(th::run_phase_follow(f(&s[0]), bob, 5.3, 1.0 / 60.0, n == 0), &s[2], "phase follow");
    }
    for p in h["pumps"].as_array().unwrap() {
        let q = th::pump_of(f(&p[0]), hand(&p[1]));
        same(q.dx, &p[2]["dx"], "pump dx");
        same(q.dy, &p[2]["dy"], "pump dy");
        same(q.s, &p[2]["s"], "pump s");
        assert_eq!(q.frame as i32, i(&p[2]["frame"]));
    }
    let mut w = 0.0;
    for s in h["weights"].as_array().unwrap() {
        w = th::run_weight_step(w, b(&s[0]), b(&s[1]), 1.0 / 50.0);
        same(w, &s[2], "run weight");
    }
    for r in h["rects"].as_array().unwrap() {
        let a = &r[0];
        let m = th::mirror_rect(
            th::Rect { x: f(&a["x"]), y: f(&a["y"]), w: f(&a["w"]), h: f(&a["h"]) },
            f(&r[1]),
            f(&r[2]),
        );
        same(m.x, &r[3]["x"], "mirror x");
        same(m.w, &r[3]["w"], "mirror w");
    }
}

fn gun_settings(s: &Value) -> g::GunSettings {
    g::GunSettings {
        offset: b(&s["offset"]),
        bob: b(&s["bob"]),
        inertia: b(&s["inertia"]),
        offset_speed: f(&s["offsetSpeed"]),
        motion: MotionSettings {
            bob_shape: f(&s["bobShape"]),
            move_smooth_speed: f(&s["moveSmoothSpeed"]),
            bob_while_idle: b(&s["bobWhileIdle"]),
            bob_length: f(&s["bobLength"]),
            bob_size_x_mod: f(&s["bobSizeXMod"]),
            bob_size_y_mod: f(&s["bobSizeYMod"]),
            bob_offset: f(&s["bobOffset"]),
            bob_smooth_speed: f(&s["bobSmoothSpeed"]),
            inertia_scale: f(&s["inertiaScale"]),
            inertia_speed: f(&s["inertiaSpeed"]),
            inertia_forward_scale: f(&s["inertiaForwardScale"]),
            inertia_forward_speed: f(&s["inertiaForwardSpeed"]),
        },
    }
}

#[test]
fn the_thunderlock_frame_is_the_js() {
    let Some(fx) = fixture() else { return };
    let gx = &fx["gun"];
    let settings = gun_settings(&gx["settings"]);
    let motions = [
        g::gun_motion(true, false, false, 62.0, 0.0, None),
        g::gun_motion(true, true, false, 62.0, 1.0, None),
        g::gun_motion(true, false, true, 40.0, -1.0, None),
        g::gun_motion(false, false, false, 50.0, 0.0, Some(2.5)),
        g::gun_motion(false, false, false, 80.0, 0.0, None),
    ];
    for (m, v) in motions.iter().zip(gx["motions"].as_array().unwrap()) {
        assert_eq!((m.grounded, m.crouching, m.standing), (b(&v["grounded"]), b(&v["crouching"]), b(&v["standing"])));
        same(m.speed_ratio.unwrap(), &v["speedRatio"], "speedRatio");
        same(m.base_speed.unwrap(), &v["baseSpeed"], "baseSpeed");
        for k in 0..3 {
            same(m.local_vel.unwrap()[k], &v["localVel"][k], "localVel");
        }
    }
    let mut rig = g::GunRig::default();
    let anchor = g::Rect { x: 12.0, y: 6.0, w: 140.0, h: 90.0 };
    let union = g::Rect { x: 0.0, y: 0.0, w: 160.0, h: 98.0 };
    let pose = g::GunPose { width_pct: 0.44, align: g::Align::Right, offset: 0.085, raise: -11.0 };
    for (n, fr) in gx["frames"].as_array().unwrap().iter().enumerate() {
        let motion: MotorFrame = motions[n / 18];
        g::gun_rig_step(
            &mut rig,
            &settings,
            1.0 / 60.0,
            &g::GunFrame {
                screen: [1280.0, 800.0],
                motion,
                look: [dfo_mw::jsmath::v8math::sin(n as f64 * 0.2) * 0.3, 0.1],
                flip: false,
                idle: n % 30 < 25,
                shown: !(40..55).contains(&n),
                hidden_target: g::GUN_HIDDEN_TARGET,
                live_speed: 62.0,
                cursor_active: false,
                swing_held: false,
            },
        );
        let r = &fr["rig"];
        for k in 0..2 {
            same(rig.position[k], &r["position"][k], &format!("frame {n} position"));
            same(rig.scale[k], &r["scale"][k], &format!("frame {n} scale"));
            same(rig.offset[k], &r["offset"][k], &format!("frame {n} offset"));
        }
        let kick = [((n % 7) as f64) - 3.0, -((n % 5) as f64)];
        for (flip, want) in [false, true].iter().zip(fr["rects"].as_array().unwrap()) {
            let (rect, anchor_rect) = g::gun_frame_rect([1280.0, 800.0], anchor, union, &rig, kick, *flip, pose);
            for (got, v) in [(rect, &want["rect"]), (anchor_rect, &want["anchorRect"])] {
                same(got.x, &v["x"], "x");
                same(got.y, &v["y"], "y");
                same(got.w, &v["w"], "w");
                same(got.h, &v["h"], "h");
            }
        }
    }
    let aligns = [g::Align::Left, g::Align::Center, g::Align::Right];
    for p in gx["places"].as_array().unwrap() {
        let r = g::place_sprite(1024.0, 768.0, 160.0, 98.0, 0.44, aligns[i(&p[0]) as usize], 0.05, b(&p[1]), -12.0);
        same(r.x, &p[2]["x"], "place x");
        same(r.y, &p[2]["y"], "place y");
        same(r.w, &p[2]["w"], "place w");
    }
}

fn grect(v: &Value) -> g::Rect {
    g::Rect { x: f(&v["x"]), y: f(&v["y"]), w: f(&v["w"]), h: f(&v["h"]) }
}

#[test]
fn the_pistols_lane_is_the_js() {
    let Some(fx) = fixture() else { return };
    let p = &fx["pistols"];
    let settings = gun_settings(&p["settings"]);
    let art = &p["art"];
    let (anchor, union) = (grect(&art["anchor"]), grect(&art["unionBox"]));
    let mut lane = g::PistolLane::default();
    let hi = |v: &Value| if v == "L" { 1usize } else { 0 };
    for (n, fr) in p["frames"].as_array().unwrap().iter().enumerate() {
        let what = format!("pistol frame {n}");
        let m = |k: &str| {
            let v = &fr["machines"][k];
            g::PistolMachine {
                state: v["state"].as_str().unwrap(),
                frame: v["frame"].as_u64().unwrap() as u32,
                shots: v["shots"].as_u64().unwrap() as u32,
                cooled_ms: f(&v["cooledMs"]),
                cooldown_ms: v["cooldownMs"].as_f64(),
            }
        };
        let machines = [m("R"), m("L")];
        let drawn: Vec<usize> = fr["drawn"].as_array().unwrap().iter().map(hi).collect();
        let lh = b(&fr["leftHanded"]);
        let fired = lane.fired(1, &machines, g::PISTOLET_FEEL.kick);
        let want: Vec<usize> = fr["fired"].as_array().unwrap().iter().map(hi).collect();
        assert_eq!(fired, want, "{what} fired");
        let flip = [g::PistolLane::flip_of(&drawn, false, 0, lh), g::PistolLane::flip_of(&drawn, false, 1, lh)];
        g::pistol_hands_step(
            &mut lane.hands,
            1.0 / 60.0,
            &g::PistolStep {
                machines,
                drawn: &drawn,
                guard: true,
                spring: g::PISTOLET_FEEL,
                rest_frame: 0,
                settings,
                screen: [1280.0, 800.0],
                motion: g::gun_motion(n % 40 < 20, false, false, 55.0, 0.0, None),
                look: [0.1, -0.05],
                live_speed: 55.0,
                cursor_active: false,
                away: b(&fr["sheathed"]),
                flip,
                lowered: [false, (60..65).contains(&n)],
            },
        );
        let voice: Vec<(&str, f64)> = g::pistol_reload_voice(&mut lane.hands, &machines, g::PISTOLET_FEEL.reload_ms)
            .into_iter()
            .map(|(_, c, v)| (c, v))
            .collect();
        let want: Vec<(&str, f64)> =
            fr["voice"].as_array().unwrap().iter().map(|v| (v[0].as_str().unwrap(), f(&v[1]))).collect();
        assert_eq!(voice, want, "{what} voice");
        for (h, want) in fr["hands"].as_array().unwrap().iter().enumerate() {
            let s = &lane.hands[h];
            same(s.guard, &want["guard"], &format!("{what} guard"));
            same(s.kick[0], &want["kick"]["x"], &format!("{what} kick x"));
            same(s.kick[1], &want["kick"]["y"], &format!("{what} kick y"));
            assert_eq!(s.frame as i32, i(&want["frame"]), "{what} frame");
            for k in 0..2 {
                same(s.rig.offset[k], &want["offset"][k], &format!("{what} offset"));
                same(s.rig.position[k], &want["position"][k], &format!("{what} position"));
                same(s.rig.scale[k], &want["scale"][k], &format!("{what} scale"));
            }
            let pose = &art["pose"];
            let (rect, anchor_rect) = g::pistol_hand_rect(
                s,
                [1280.0, 800.0],
                anchor,
                union,
                f(&pose["widthPct"]),
                f(&pose["offset"]),
                f(&pose["raise"]),
                anchor.h,
                flip[h],
            );
            let wr = &fr["rects"][h];
            for (got, v) in [(rect, &wr["rect"]), (anchor_rect, &wr["anchorRect"])] {
                same(got.x, &v["x"], &format!("{what} rect x"));
                same(got.y, &v["y"], &format!("{what} rect y"));
                same(got.w, &v["w"], &format!("{what} rect w"));
            }
        }
        let order: Vec<usize> = fr["order"].as_array().unwrap().iter().map(hi).collect();
        assert_eq!(g::pistol_draw_order(&[1, 0], &drawn), order);
        same(g::PistolLane::glow(&machines, &drawn), &fr["glow"], "glow");
        let start = fr["last"].as_str().map_or(0, |l| hi(&Value::from(l)));
        assert_eq!(g::PistolLane::brightest(&machines, &drawn, start), hi(&fr["brightest"]), "{what} brightest");
        assert_eq!(lane.sliding(&drawn, &g::PISTOLET_FEEL), b(&fr["sliding"]), "{what} sliding");
    }
}

fn strip(name: &str) -> dfo_fpview::gun_art::Rgba {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../public/art").join(name);
    let file = std::io::BufReader::new(std::fs::File::open(path).expect("the owner's strip"));
    let mut r = png::Decoder::new(file).read_info().expect("png");
    let mut data = vec![0; r.output_buffer_size().expect("size")];
    let info = r.next_frame(&mut data).expect("frame");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    dfo_fpview::gun_art::Rgba { width: info.width as usize, height: info.height as usize, data }
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &x in bytes {
        h = (h ^ x as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

fn same_art(set: &dfo_fpview::gun_art::GunArtSet, v: &Value, what: &str) {
    let bx = |b: dfo_fpview::gun_art::Box2, v: &Value| {
        assert_eq!([b.x, b.y, b.w, b.h].map(|n| n as f64), ["x", "y", "w", "h"].map(|k| f(&v[k])), "{what}")
    };
    bx(set.anchor, &v["anchor"]);
    bx(set.union, &v["union"]);
    match set.muzzle {
        Some((x, y)) => {
            same(x, &v["muzzle"]["x"], what);
            same(y, &v["muzzle"]["y"], what);
        }
        None => assert!(v["muzzle"].is_null(), "{what}"),
    }
    match set.lean {
        Some([a, b]) => {
            same(a, &v["lean"][0], what);
            same(b, &v["lean"][1], what);
        }
        None => assert!(v["lean"].is_null(), "{what}"),
    }
    let want = v["frames"].as_array().expect("frames");
    assert_eq!(set.frames.len(), want.len(), "{what}");
    for (k, (fr, w)) in set.frames.iter().zip(want).enumerate() {
        assert_eq!((fr.width as f64, fr.height as f64), (f(&w["w"]), f(&w["h"])), "{what} frame {k}");
        assert_eq!(fnv(&fr.data), w["hash"].as_str().unwrap(), "{what} frame {k}");
    }
}

#[test]
fn the_guns_art_is_the_js() {
    use dfo_fpview::gun_art as ga;
    let Some(fx) = fixture() else { return };
    let (tl, pl) = (strip("thunderlock-frames.png"), strip("pistol-frames.png"));
    for (k, (gilded, magic)) in [(false, false), (true, false), (false, true)].into_iter().enumerate() {
        let t = ga::thunderlock_frames(&tl, gilded, magic).expect("thunderlock");
        same_art(&t, &fx["art"]["thunderlock"][k], &format!("thunderlock look {k}"));
        let p = ga::bled_frames(&pl, gilded, magic, ga::PISTOLET_ALPHA_CUT).expect("pistolet");
        same_art(&p, &fx["art"]["pistolet"][k], &format!("pistolet look {k}"));
    }
}
