//! The gamepad and touch laws match the JS (conformance/assets/sysui_input.mjs): the movement and camera sticks, the
//! pad's Unity axes and buttons, the axis key names, the assisted cursor, the gesture recogniser, the analog stick,
//! the gyro, the look normalisation, the attack strokes, the corner layout and the touch door.
use dfo_ui_systems::gamepad::*;
use dfo_ui_systems::touch::*;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/sysui_input.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} != {b}");
}

#[test]
fn sticks_and_pads_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["movement"].as_array().unwrap() {
        let m = movement_axes(f(&c["h"]), f(&c["v"]), 0.1, 0.9, false, c["inv"].as_bool().unwrap(), false);
        match (&c["m"], m) {
            (Value::Null, None) => {}
            (j, Some(m)) => {
                close(m.x, f(&j["x"]));
                close(m.y, f(&j["y"]));
                let acts: Vec<&str> = j["actions"].as_array().unwrap().iter().map(|a| a.as_str().unwrap()).collect();
                assert_eq!(m.actions, acts);
                assert_eq!(m.clears_autorun, j["clears"].as_bool().unwrap());
            }
            (j, m) => panic!("{c}: {j} vs {m:?}"),
        }
    }
    for c in fx["camera"].as_array().unwrap() {
        let (x, y) = camera_axes(f(&c["h"]), f(&c["v"]), 0.25, false, c["inv"].as_bool().unwrap());
        close(x, f(&c["x"]));
        close(y, f(&c["y"]));
        close(ui_scroll_movement(f(&c["h"]), f(&c["v"]), 0.1, false, false), f(&c["scroll"]));
    }
    for c in fx["pads"].as_array().unwrap() {
        let pressed: Vec<usize> =
            c["pressed"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect();
        let pad = PadSnapshot {
            axes: c["axes"].as_array().unwrap().iter().map(f).collect(),
            buttons: (0..17)
                .map(|i| PadButton {
                    pressed: pressed.contains(&i),
                    value: if pressed.contains(&i) { 1.0 } else { 0.0 },
                })
                .collect(),
            ..Default::default()
        };
        let u = unity_axes(&pad);
        for (i, v) in c["unity"].as_array().unwrap().iter().enumerate() {
            // the JS keeps the axes in a Float32Array
            assert!((u[i] - f(v)).abs() < 1e-6, "axis {i}: {} vs {v}", u[i]);
        }
        let names: Vec<String> = unity_buttons(&pad).into_iter().collect();
        let want: Vec<String> = c["buttons"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
        assert_eq!(names, want);
    }
    for c in fx["keys"].as_array().unwrap() {
        let k = c["k"].as_i64().unwrap() as i32;
        assert_eq!(axis_key_name(k), c["name"].as_str().unwrap());
        assert_eq!(parse_axis_key_name(&axis_key_name(k)), c["parsed"].as_i64().map(|v| v as i32));
    }
}

#[test]
fn the_assisted_cursor_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let mut st = PadCursorState::default();
    for c in fx["cursor"].as_array().unwrap() {
        let target = c["target"].as_bool().unwrap().then_some(PullTarget { x: 120.0, y: 80.0, inside: false });
        let over = c["over"].as_bool().unwrap();
        let (dx, dy) = step_pad_cursor(&mut st, f(&c["h"]), f(&c["v"]), 0.016, 0.1, 900.0, over, target, (100.0, 70.0));
        close(dx, f(&c["dx"]));
        close(dy, f(&c["dy"]));
    }
}

#[test]
fn touch_laws_match_the_js() {
    let Some(fx) = fixture() else { return };
    for c in fx["gestures"].as_array().unwrap() {
        let mut g = GestureRecognizer::default();
        let mut evs = Vec::new();
        for s in c["steps"].as_array().unwrap() {
            let (x, y, t) = (f(&s[1]), f(&s[2]), f(&s[3]));
            evs.extend(match s[0].as_str().unwrap() {
                "b" => g.begin(x, y, t),
                "m" => g.move_to(x, y, t, false),
                "e" => g.end(t),
                _ => g.cancel(),
            });
        }
        let want: Vec<Gesture> = c["evs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| match e["type"].as_str().unwrap() {
                "tap" => Gesture::Tap { x: f(&e["x"]), y: f(&e["y"]) },
                "look" => Gesture::Look { dx: f(&e["dx"]), dy: f(&e["dy"]) },
                _ => Gesture::Swipe { dx: f(&e["dx"]), dy: f(&e["dy"]), held: e["held"].as_bool().unwrap() },
            })
            .collect();
        assert_eq!(evs, want, "{}", c["name"]);
    }
    for c in fx["analog"].as_array().unwrap() {
        let (x, y, mag) = analog_axes(f(&c["dx"]), f(&c["dy"]), 56.0, STICK_DEAD_ZONE);
        close(x, f(&c["a"]["x"]));
        close(y, f(&c["a"]["y"]));
        close(mag, f(&c["a"]["mag"]));
    }
    for c in fx["gyro"].as_array().unwrap() {
        let (dx, dy) = gyro_look_delta((30.0, -12.0), c["o"].as_str().unwrap(), 0.016, 0.0022, 1.5);
        close(dx, f(&c["d"]["dx"]));
        close(dy, f(&c["d"]["dy"]));
    }
    for c in fx["norms"].as_array().unwrap() {
        close(look_normalisation(f(&c["h"]), f(&c["s"])), f(&c["n"]));
    }
    for c in fx["strokes"].as_array().unwrap() {
        let (dx, dy) = attack_stroke(f(&c["r"]));
        close(dx, f(&c["s"]["dx"]));
        close(dy, f(&c["s"]["dy"]));
    }
    for c in fx["corner"].as_array().unwrap() {
        let acts: Vec<_> =
            c["ids"].as_array().unwrap().iter().map(|i| touch_button_action(i.as_str().unwrap()).unwrap()).collect();
        let l = layout_touch_corner(&acts, c["mode"].as_bool().unwrap(), c["social"].as_bool().unwrap());
        let slots: Vec<(String, f64)> = l.slots.iter().map(|(a, r)| (a.id.to_string(), *r)).collect();
        let want: Vec<(String, f64)> =
            c["slots"].as_array().unwrap().iter().map(|s| (s[0].as_str().unwrap().into(), f(&s[1]))).collect();
        assert_eq!(slots, want);
        assert_eq!(l.mode, c["modeAt"].as_f64());
        assert_eq!(l.social, c["socialAt"].as_f64());
        close(l.extent, f(&c["extent"]));
    }
    let acts = fx["actions"].as_array().unwrap();
    assert_eq!(acts.len(), TOUCH_BUTTON_ACTIONS.len());
    for (a, j) in TOUCH_BUTTON_ACTIONS.iter().zip(acts) {
        assert_eq!(
            (a.id, a.label, a.glyph),
            (j["id"].as_str().unwrap(), j["label"].as_str().unwrap(), j["glyph"].as_str().unwrap())
        );
        let kind = match a.kind {
            ButtonKind::None => "none",
            ButtonKind::Hold => "hold",
            ButtonKind::Tap => "tap",
            ButtonKind::Attack => "attack",
        };
        assert_eq!(kind, j["kind"].as_str().unwrap());
        close(a.w, f(&j["w"]));
    }
    close(touch_corner_max(), f(&fx["cornerMax"]));
    for c in fx["doors"].as_array().unwrap() {
        assert_eq!(touch_door(c["s"].as_str().unwrap()), c["d"].as_bool());
    }
}
