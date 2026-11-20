//! The play group against the JS (conformance/assets/enh_play.mjs): the pure helpers over the same sample inputs,
//! the constants and the words. Skips without the fixture.
use dfo_ui_enhanced::play::helm::{self, Dir, Gesture, Helm, PadIo};
use dfo_ui_enhanced::play::hotbar;
use dfo_ui_enhanced::play::hud::{self, StatusTile};
use dfo_ui_enhanced::play::hud_text::mid_text_top_px;
use dfo_ui_enhanced::play::notice;
use dfo_ui_enhanced::play::overlays::{OverlayStack, TAP_CLICK_MS};
use dfo_ui_enhanced::play::saddle::{self, Horse, Saddle, Show, Tone, Wagon};
use dfo_ui_enhanced::play::stranded;
use dfo_ui_enhanced::play::text_layer::TEXT_LAYER_FIT;
use dfo_ui_enhanced::play::timers;
use dfo_ui_enhanced::play::travel;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/enh_play.json");
    let Ok(text) = std::fs::read_to_string(&p) else {
        eprintln!("no {}, skipped", p.display());
        return None;
    };
    Some(serde_json::from_str(&text).unwrap())
}

/// A JSON number; null (how JSON writes NaN) and absence read NaN.
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn opt(v: &Value) -> Option<f64> {
    v.as_f64()
}
fn b(v: &Value) -> bool {
    v.as_bool().unwrap_or(false)
}
fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn hud_matches() {
    let Some(fx) = fixture() else { return };
    let h = &fx["hud"];
    for (i, (name, at)) in hud::COMPASS_POINTS.iter().enumerate() {
        assert_eq!(h["compassPoints"][i][0], *name);
        assert_eq!(f(&h["compassPoints"][i][1]), *at);
    }
    assert_eq!(f(&h["compassSpan"]), hud::COMPASS_SPAN);
    for (hi, heading) in h["headings"].as_array().unwrap().iter().enumerate() {
        for (pi, (_, at)) in hud::COMPASS_POINTS.iter().enumerate() {
            let js = opt(&h["compass"][hi][pi]);
            let rs = hud::compass_place(*at, f(heading), hud::COMPASS_SPAN);
            assert!(
                js.zip(rs).map_or(js.is_none() && rs.is_none(), |(a, b)| close(a, b)),
                "{heading} {pi}: {js:?} {rs:?}"
            );
        }
    }
    for (i, pct) in [-10.0, 0.0, 25.0, 50.0, 99.5, 100.0, 140.0].into_iter().enumerate() {
        assert_eq!(hud::blade_inset(pct), f(&h["blade"][i]), "{pct}");
    }
    assert_eq!(f(&h["lowHealthPct"]), hud::LOW_HEALTH_PCT);
    assert_eq!(f(&h["chunkMinLoss"]), hud::CHUNK_MIN_LOSS);
    assert_eq!(f(&h["foeChunkMinLoss"]), hud::FOE_CHUNK_MIN_LOSS);
    assert_eq!(f(&h["ghostHold"]), hud::GHOST_HOLD);
    assert_eq!(f(&h["ghostRate"]), hud::GHOST_RATE);
    assert_eq!(f(&h["quickWornPct"]), hud::QUICK_WORN_PCT);
    assert_eq!(f(&h["vitalsRestS"]), hud::VITALS_REST_S);
    assert_eq!(f(&h["scaleMin"]), hud::HUD_SCALE_MIN);
    assert_eq!(f(&h["scaleMax"]), hud::HUD_SCALE_MAX);
    assert_eq!(h["endSpellHint"], hud::END_SPELL_HINT);

    let mut g = None;
    for (i, pct) in h["ghostSteps"].as_array().unwrap().iter().enumerate() {
        let n = hud::step_ghost(g, f(pct), 0.1);
        let js = &h["ghosts"][i];
        for (k, rs) in [("at", n.at), ("pct", n.pct), ("hold", n.hold), ("stood", n.stood)] {
            assert!(close(f(&js[k]), rs), "ghost {i} {k}: {} {rs}", js[k]);
        }
        g = Some(n);
    }
    for n in 0..6u32 {
        let (index, fb) = hud::chunk_frame(n);
        let js = &h["chunkFrames"][n as usize];
        assert_eq!((f(&js["index"]) as u32, js["cls"].as_str().unwrap()), (index, if fb { "fb" } else { "fa" }));
    }

    let metrics = |m: &Value| hud::StatMetrics {
        tile: f(&m["tile"]),
        pic: f(&m["pic"]),
        gap: f(&m["gap"]),
        col_gap: f(&m["colGap"]),
    };
    assert_eq!(metrics(&h["statMetrics"]["full"]), hud::STAT_FULL);
    assert_eq!(metrics(&h["statMetrics"]["short"]), hud::STAT_SHORT);
    for (i, c) in h["statCases"].as_array().unwrap().iter().enumerate() {
        let m = if c["metrics"].is_object() { metrics(&c["metrics"]) } else { hud::STAT_FULL };
        let or_inf = |v: &Value| v.as_f64().unwrap_or(f64::INFINITY);
        let rs = hud::stat_place(
            f(&c["room"]),
            c["sideRoom"].as_f64().unwrap_or(0.0),
            f(&c["count"]) as usize,
            m,
            or_inf(&c["aboveWidth"]),
            or_inf(&c["sideWidth"]),
        );
        let js = &h["statPlace"][i];
        let js = hud::StatPlace {
            side: b(&js["side"]),
            rows: f(&js["rows"]) as usize,
            columns: f(&js["columns"]) as usize,
            tight: b(&js["tight"]),
            none: b(&js["none"]),
        };
        assert_eq!(rs, js, "stat case {i}");
    }
    for (i, (n, rows, columns)) in [(3, 2, 2), (7, 2, 2), (10, 3, 3)].into_iter().enumerate() {
        let tiles: Vec<StatusTile> = (0..n)
            .map(|t| StatusTile { key: format!("t{t}"), name: format!("T{t}"), ..StatusTile::default() })
            .collect();
        let rs: Vec<(String, String, Option<String>)> =
            hud::stat_overflow(&tiles, rows, columns).into_iter().map(|t| (t.key, t.name, t.foot)).collect();
        let js: Vec<(String, String, Option<String>)> = h["statOverflow"][i]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| (s(&t[0]), s(&t[1]), t[2].as_str().map(String::from)))
            .collect();
        assert_eq!(rs, js);
    }
}

#[test]
fn hotbar_matches() {
    let Some(fx) = fixture() else { return };
    let h = &fx["hotbar"];
    assert_eq!(f(&h["diamondSize"]) as usize, hotbar::DIAMOND_SIZE);
    assert_eq!(f(&h["size"]) as usize, hotbar::HOTBAR_SIZE);
    assert_eq!(f(&h["capacity"]) as usize, hotbar::HOTBAR_CAPACITY);
    assert_eq!(h["diamondPos"], serde_json::json!(hotbar::DIAMOND_POS));
    for (i, name) in h["spellNames"].as_array().unwrap().iter().enumerate() {
        let name = name.as_str().unwrap();
        assert_eq!(h["sigils"][i], hotbar::spell_sigil(name), "sigil {name:?}");
        assert_eq!(h["initials"][i], hotbar::spell_initials(name), "initials {name:?}");
    }
    let a = &h["arrange"];
    assert_eq!(a["choose"], hotbar::arrange_choose("Fireball"));
    assert_eq!(a["picked"], hotbar::arrange_picked("Fireball"));
    assert_eq!(a["hint"], hotbar::ARRANGE_HINT);
    assert_eq!(a["hintHand"], hotbar::ARRANGE_HINT_HAND);
    assert_eq!(a["hintHandRow"], hotbar::ARRANGE_HINT_HAND_ROW);
    assert_eq!(h["text"]["emptySlot"], hotbar::EMPTY_SLOT);
    assert_eq!(h["text"]["added"], hotbar::added_text("Fireball", 3));
    assert_eq!(h["text"]["full"], hotbar::HOTBAR_FULL);
    for k in h["captionFade"].as_array().unwrap() {
        let ms = f(&k["offset"]) * hotbar::CAPTION_MS;
        assert!(close(hotbar::caption_alpha(ms), f(&k["opacity"])), "caption at {ms}");
    }
}

#[test]
fn notices_text_and_overlays_match() {
    let Some(fx) = fixture() else { return };
    let n = &fx["notice"];
    assert_eq!(n["hint"], notice::NOTICE_HINT);
    assert_eq!(f(&n["slideMs"]), notice::NOTICE_SLIDE_MS);
    assert_eq!(f(&n["watchdogMs"]), notice::NOTICE_WATCHDOG_MS);
    assert_eq!(f(&n["toastFadeMs"]), notice::TOAST_FADE_MS);

    for c in fx["hudText"]["midTop"].as_array().unwrap() {
        let rs = mid_text_top_px(f(&c[0]["width"]), f(&c[0]["height"]), f(&c[0]["clientWidth"]), f(&c[1]));
        assert_eq!(rs, opt(&c[2]), "{c}");
    }
    assert_eq!(f(&fx["textLayer"]["fit"]), TEXT_LAYER_FIT);

    let st = &fx["stranded"];
    assert_eq!(st["note"], stranded::STRANDED_NOTE);
    assert_eq!(st["recover"], stranded::STRANDED_RECOVER);
    assert_eq!(st["askTitle"], stranded::ask_title("Aldric"));
    assert_eq!(st["askBody"], stranded::ask_body("Aldric"));

    // the JS's register-three, close, unregister the middle, close, unregister the first
    let o = &fx["overlays"];
    assert_eq!(f(&o["tapClickMs"]), TAP_CLICK_MS);
    let mut stack = OverlayStack::default();
    let a = stack.register();
    let bb = stack.register();
    let c = stack.register();
    let name = |id| {
        if id == a {
            "a"
        } else if id == bb {
            "b"
        } else if id == c {
            "c"
        } else {
            "?"
        }
    };
    let mut said: Vec<&str> = Vec::new();
    let mut steps = Vec::new();
    steps.push(serde_json::json!(["open", stack.open()]));
    let mut close_top = |stack: &mut OverlayStack, steps: &mut Vec<Value>| {
        let top = stack.close_top();
        if let Some(id) = top {
            said.push(name(id));
        }
        steps.push(serde_json::json!(["close", top.is_some(), said.clone()]));
    };
    close_top(&mut stack, &mut steps);
    stack.unregister(bb);
    close_top(&mut stack, &mut steps);
    stack.unregister(a);
    steps.push(serde_json::json!(["open", stack.open()]));
    close_top(&mut stack, &mut steps);
    assert_eq!(Value::Array(steps), o["steps"]);
}

#[test]
fn timers_and_travel_match() {
    let Some(fx) = fixture() else { return };
    let t = &fx["timers"];
    assert_eq!(t["kinds"], serde_json::json!(timers::TIMER_KINDS));
    assert_eq!(t["doorText"]["board"], timers::door_text("board").unwrap());
    for (kind, colour) in t["kindColours"].as_object().unwrap() {
        assert_eq!(colour, timers::kind_colour(kind), "{kind}");
    }
    for row in t["titles"].as_array().unwrap() {
        assert_eq!(row[1], timers::timer_group_title(row[0].as_str().unwrap()));
    }
    for row in t["chips"].as_array().unwrap() {
        assert_eq!(row[1], timers::timer_group_chip(row[0].as_str().unwrap()));
    }

    let tr = &fx["travel"];
    for row in tr["eta"].as_array().unwrap() {
        assert_eq!(row[1], travel::eta_text(f(&row[0])), "{row}");
    }
    let pts = [
        (Some((0.0, 0.0)), Some((0.0, 0.0))),
        (Some((10.0, 10.0)), Some((11.0, 10.0))),
        (Some((100.0, 50.0)), Some((130.0, 90.0))),
        (None, Some((1.0, 1.0))),
        (Some((0.0, 0.0)), Some((0.3, 0.2))),
    ];
    for (i, (a, b)) in pts.into_iter().enumerate() {
        assert_eq!(tr["distance"][i], travel::distance_text(a, b), "distance {i}");
    }
    assert_eq!(tr["ground"]["road"], travel::GROUND_ROAD);
    assert_eq!(tr["ground"]["open"], travel::GROUND_OPEN);
    for (i, (n, of, why)) in [(5, 100, "load"), (1, 40, "ground"), (5, 100, "foes"), (10, 20, "town"), (2, 3, "what")]
        .into_iter()
        .enumerate()
    {
        assert_eq!(tr["held"][i], travel::held_text(n, of, why), "held {why}");
    }
    assert_eq!(tr["tips"]["map"], travel::TIP_MAP);
    assert_eq!(tr["tips"]["camp"], travel::TIP_CAMP);
}

fn helm_of(j: &Value) -> Helm {
    Helm {
        hull: None,
        has_sails: b(&j["hasSails"]),
        sails_up: b(&j["sailsUp"]),
        square_toggle: b(&j["squareToggle"]),
        square_up: b(&j["squareUp"]),
        has_square: b(&j["hasSquare"]),
        square_only: b(&j["squareOnly"]),
        manual_trim: b(&j["manualTrim"]),
        light: b(&j["light"]),
        time_dial: b(&j["timeDial"]),
        time_scale: f(&j["timeScale"]),
        time_scale_index: f(&j["timeScaleIndex"]),
        time_scale_max: f(&j["timeScaleMax"]),
        orders: b(&j["orders"]),
        cargo: b(&j["cargo"]),
        shot: j["shot"].as_str().map(String::from),
        in_irons: b(&j["inIrons"]),
        way: opt(&j["way"]),
        heavy: b(&j["heavy"]),
    }
}

fn helm_buttons_json(bs: Vec<helm::Button>) -> Value {
    Value::Array(
        bs.into_iter()
            .map(|b| {
                let mut o = serde_json::json!({ "act": b.act, "label": b.label, "kind": match b.kind {
                    helm::Kind::Tap => "tap",
                    helm::Kind::Hold => "hold",
                    helm::Kind::Hook => "hook",
                }});
                if let Some(a) = b.action {
                    o["action"] = a.into();
                }
                if let Some(w) = b.with_held {
                    o["withHeld"] = w.into();
                }
                if b.act == "slower" || b.act == "normal" || b.act == "faster" {
                    o["disabled"] = b.disabled.into();
                }
                o
            })
            .collect(),
    )
}

fn prompts_json(rows: Vec<(Vec<&str>, String)>) -> Value {
    serde_json::json!(rows.into_iter().map(|(codes, word)| serde_json::json!([codes, word])).collect::<Vec<_>>())
}

/// The fixture's `keyOf`.
fn key_of(a: &str) -> String {
    match a {
        "MoveForwards" => "W",
        "MoveBackwards" => "S",
        "MoveLeft" => "A",
        "MoveRight" => "D",
        "BoatSailUp" => "Up",
        "BoatSailDown" => "Down",
        "TurnLeft" => "Left",
        "TurnRight" => "Right",
        "Run" => "Shift",
        "HorseMount" => "H",
        "TogglePerspective" => "F5",
        "SaddlePanel" => "F2",
        _ => "",
    }
    .into()
}

#[test]
fn helm_matches() {
    let Some(fx) = fixture() else { return };
    let h = &fx["helm"];
    let acts = &h["actions"];
    use helm::action as A;
    for (k, v) in [
        ("sail", A::SAIL),
        ("light", A::LIGHT),
        ("disembark", A::DISEMBARK),
        ("trimLeft", A::TRIM_LEFT),
        ("trimRight", A::TRIM_RIGHT),
        ("trimModifier", A::TRIM_MODIFIER),
        ("slower", A::SLOWER),
        ("faster", A::FASTER),
        ("normal", A::NORMAL),
        ("more", A::MORE),
        ("less", A::LESS),
    ] {
        assert_eq!(acts[k], v, "{k}");
    }
    assert!(close(f(&h["knots"]), helm::KNOTS_PER_MPS));
    for (i, way) in [Some(0.0), Some(1.0), Some(2.57), Some(-3.0), Some(f64::NAN), Some(10.0)].into_iter().enumerate() {
        assert_eq!(h["speed"][i], helm::helm_speed_text(way), "speed {way:?}");
    }
    assert_eq!(h["heavy"], helm::HELM_HEAVY);

    let states: Vec<Helm> = h["states"].as_array().unwrap().iter().map(helm_of).collect();
    let k = key_of;
    let keys = [
        helm::Keys::default(),
        helm::Keys { touch: true, ..Default::default() },
        helm::Keys { mouse_free: true, key_of: Some(&k), ..Default::default() },
        helm::Keys { key_of: Some(&k), free_key: Some("Q"), ..Default::default() },
    ];
    let glass = [(Dir::Up, Gesture::Hold), (Dir::Left, Gesture::Tap)];
    for (i, st) in states.iter().enumerate() {
        assert_eq!(helm_buttons_json(helm::helm_buttons(st)), h["buttons"][i], "buttons {i}");
        assert_eq!(prompts_json(helm::helm_pad_prompts(st, &[], false)), h["prompts"][i], "prompts {i}");
        assert_eq!(prompts_json(helm::helm_pad_prompts(st, &glass, false)), h["glassPrompts"][i], "glass {i}");
        assert_eq!(prompts_json(helm::helm_pad_prompts(st, &[], true)), h["passengerPrompts"][i], "passenger {i}");
        for (j, kk) in keys.iter().enumerate() {
            assert_eq!(h["hints"][i][j], helm::helm_hint(st, kk), "hint {i} {j}");
        }
    }
    let dials = [None, None, Some(states[0].clone()), Some(Helm::default())];
    for (i, d) in dials.iter().enumerate() {
        // the JS's null passage shows nothing: the host never asks then
        let rs = if i == 0 { Value::Array(vec![]) } else { helm_buttons_json(helm::passenger_buttons(d.as_ref())) };
        assert_eq!(rs, h["passenger"][i], "passenger {i}");
    }

    let mut g = h["gestures"].as_array().unwrap().iter();
    for st in &states {
        for dir in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            for kind in [Gesture::Tap, Gesture::Hold, Gesture::Release] {
                let js = g.next().unwrap();
                let (io, r) = helm::helm_pad_gesture(dir, kind, st);
                let out: Vec<Value> = io
                    .into_iter()
                    .map(|p| match p {
                        PadIo::Press(a, w) => serde_json::json!(["press", a, w]),
                        PadIo::Hold(a, on) => serde_json::json!(["hold", a, on]),
                    })
                    .collect();
                assert_eq!((Value::Array(out), r), (js["out"].clone(), b(&js["r"])), "{js}");
            }
        }
    }
}

fn saddle_of(j: &Value) -> Saddle {
    let horse = j["horse"].as_object().map(|_| {
        let h = &j["horse"];
        Horse {
            breath: opt(&h["breath"]),
            winded: b(&h["winded"]),
            hunger_key: s(&h["hungerKey"]),
            hunger: s(&h["hunger"]),
            fed_hours: f(&h["fedHours"]),
            team: f(&h["team"]) as u32,
            bond: f(&h["bond"]),
            tier_at: h["tierAt"].as_f64().unwrap_or(0.0),
            tier: s(&h["tier"]),
            next: h["next"].as_object().map(|_| (f(&h["next"]["at"]), s(&h["next"]["name"]))),
            hunger_costs: h["hungerCosts"].as_bool(),
        }
    });
    let wagon = j["wagon"].as_object().map(|_| {
        let w = &j["wagon"];
        Wagon {
            name: s(&w["name"]),
            state: s(&w["state"]),
            state_key: s(&w["stateKey"]),
            share: f(&w["share"]),
            kit_works: b(&w["kitWorks"]),
            wear_slows: w["wearSlows"].as_bool(),
        }
    });
    let count = |k: &str| j[k].as_f64().unwrap_or(0.0) as u32;
    Saddle {
        mode: s(&j["mode"]),
        name: s(&j["name"]),
        wagon_name: s(&j["wagonName"]),
        speed: opt(&j["speed"]),
        galloping: b(&j["galloping"]),
        walks: b(&j["walks"]),
        near: b(&j["near"]),
        oats: count("oats"),
        apples: count("apples"),
        kits: count("kits"),
        wagon_near: b(&j["wagonNear"]),
        cargo: j["cargo"].as_bool(),
        view: b(&j["view"]),
        hcc: b(&j["hcc"]),
        horse,
        wagon,
        load: j["load"].as_object().map(|_| (f(&j["load"]["kg"]), f(&j["load"]["limit"]))),
    }
}

#[test]
fn saddle_matches() {
    let Some(fx) = fixture() else { return };
    let sd = &fx["saddle"];
    assert_eq!(sd["actions"]["mount"], saddle::ACTION_MOUNT);
    assert_eq!(sd["actions"]["view"], saddle::ACTION_VIEW);
    assert_eq!(sd["actions"]["run"], saddle::ACTION_RUN);
    assert_eq!(f(&sd["standing"]), saddle::STANDING_MPS);
    assert_eq!(f(&sd["breathLow"]), saddle::SADDLE_BREATH_LOW);
    assert_eq!(f(&sd["helloMs"]), saddle::SADDLE_HELLO_MS);
    let gaits = [
        ("Horse", Some(0.1), false, false),
        ("Horse", Some(5.0), false, false),
        ("Horse", Some(5.0), true, false),
        ("Horse", Some(5.0), false, true),
        ("Cart", Some(5.0), false, false),
        ("Cart", None, false, false),
    ];
    for (i, (m, sp, g, w)) in gaits.into_iter().enumerate() {
        assert_eq!(sd["gaits"][i], saddle::saddle_gait(m, sp, g, w), "gait {i}");
    }
    for (i, sp) in [Some(0.0), Some(1.0), Some(5.5), Some(-2.0), None, Some(f64::NAN)].into_iter().enumerate() {
        assert_eq!(sd["speeds"][i], saddle::saddle_speed_text(sp), "speed {i}");
    }
    for (i, hours) in [0.0, 0.001, 0.5, 1.99, 2.0, 7.8].into_iter().enumerate() {
        assert_eq!(sd["fed"][i], saddle::fed_text(hours), "fed {hours}");
    }

    let states: Vec<Saddle> = sd["states"].as_array().unwrap().iter().map(saddle_of).collect();
    let k = key_of;
    let keys = [
        saddle::Keys::default(),
        saddle::Keys { touch: true, ..Default::default() },
        saddle::Keys { mouse_free: true, key_of: Some(&k), ..Default::default() },
        saddle::Keys { key_of: Some(&k), free_key: Some("Q"), ..Default::default() },
    ];
    let mut shown = sd["shown"].as_array().unwrap().iter();
    for (i, st) in states.iter().enumerate() {
        assert_eq!(sd["titles"][i], saddle::saddle_title(st), "title {i}");
        let meters: Vec<Value> = saddle::saddle_meters(st)
            .into_iter()
            .map(|m| {
                let mut o = serde_json::json!({ "key": m.key, "label": m.label, "text": m.text, "tone": match m.tone {
                    Tone::Ok => "ok",
                    Tone::Warn => "warn",
                    Tone::Low => "low",
                    Tone::Bond => "bond",
                }});
                if let Some(sh) = m.share {
                    // JSON writes a whole share as an integer
                    o["share"] = if sh.fract() == 0.0 { (sh as i64).into() } else { sh.into() };
                }
                if let Some(t) = m.title {
                    o["title"] = t.into();
                }
                o
            })
            .collect();
        assert_eq!(Value::Array(meters), sd["meters"][i], "meters {i}");
        let js_buttons = sd["buttons"][i].as_array().unwrap();
        let rs_buttons = saddle::saddle_buttons(st);
        assert_eq!(rs_buttons.len(), js_buttons.len(), "buttons {i}");
        for (rb, jb) in rs_buttons.iter().zip(js_buttons) {
            assert_eq!(jb["act"], rb.act);
            assert_eq!(jb["label"], rb.label.as_str());
            assert_eq!(b(&jb["disabled"]), rb.disabled, "{jb}");
            assert_eq!(s(&jb["why"]), rb.why, "{jb}");
            assert_eq!(jb["action"].as_str(), rb.action, "{jb}");
        }
        for (j, kk) in keys.iter().enumerate() {
            assert_eq!(sd["hints"][i][j], saddle::saddle_hint(st, kk), "hint {i} {j}");
        }
        assert_eq!(sd["alerts"][i].as_str(), saddle::saddle_alert(st), "alert {i}");
        assert_eq!(sd["notes"][i], saddle::saddle_note(st), "note {i}");
        for mode in ["auto", "always", "off"] {
            let cases = [
                (None, false, None),
                (Some(true), false, None),
                (Some(false), false, None),
                (None, true, None),
                (None, false, Some(1000.0)),
                (None, false, Some(9000.0)),
            ];
            for (open, touch, since) in cases {
                let rs = match saddle::saddle_shown(Some(st), open, touch, since, mode) {
                    Show::Full => "full",
                    Show::Note => "note",
                    Show::Hello => "hello",
                    Show::Chip => "chip",
                    Show::None => "none",
                };
                assert_eq!(shown.next().unwrap(), rs, "shown {i} {mode} {open:?} {touch} {since:?}");
            }
        }
    }
    assert_eq!(sd["hello"][0], saddle::saddle_hello("F2"));
    assert_eq!(sd["hello"][1], saddle::saddle_hello(""));
}
