//! The climbing hands, the pistol's stances and the widgets' pictures match the JS (conformance/assets/guns2.mjs).
//! Without the fixture (`node conformance/run-part.mjs guns2` not run) each test passes empty.
use dfo_fpview::climb_hands as ch;
use dfo_fpview::gun as g;
use dfo_fpview::pistol_stance as ps;
use dfo_fpview::widget_assets as wa;
use dfo_motor::climb::{HoldMode, MoveKind};
use dfo_mw::nif::{parse_nif, Ref};
use dfo_mw::skin::{build_skeleton, skeleton_space_matrices, Local, Pose, Skeleton, GRAPH_ROOT};
use serde_json::Value;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn fixture() -> Option<Value> {
    static F: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let p = root().join("client-rs/conformance/fixtures/assets/guns2.json");
        let text = std::fs::read_to_string(p).ok()?;
        Some(serde_json::from_str(&text).expect("fixture is JSON"))
    })
    .clone()
}

/// A JS number; null (or absent) is NaN.
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}
fn of(v: &Value) -> Option<f64> {
    v.as_f64()
}
/// Equal as JS doubles: bit for bit, NaN equal to null.
fn same(a: f64, v: &Value, what: &str) {
    if v.is_null() {
        assert!(a.is_nan(), "{what}: {a} vs null");
    } else {
        assert!(a == f(v), "{what}: {a:?} vs {:?}", f(v));
    }
}

// ---- the climbing hands --------------------------------------------------------------------------------------------

fn kind(s: &str) -> MoveKind {
    match s {
        "catch" => MoveKind::Catch,
        "reach" => MoveKind::Reach,
        "leap" => MoveKind::Leap,
        "mantle" => MoveKind::Mantle,
        "vault" => MoveKind::Vault,
        "lower" => MoveKind::Lower,
        "corner" => MoveKind::Corner,
        "wallrun" => MoveKind::Wallrun,
        _ => panic!("move kind {s}"),
    }
}
fn climb_of(v: &Value) -> Option<ch::HandsClimb> {
    if v.is_null() {
        return None;
    }
    let m = &v["move"];
    Some(ch::HandsClimb {
        classic: v["classic"].as_bool().unwrap_or(false),
        mode: match v["mode"].as_str() {
            Some("hang") => Some(HoldMode::Hang),
            Some("climb") => Some(HoldMode::Climb),
            _ => None,
        },
        mv: (!m.is_null()).then(|| ch::HandsMove {
            id: m["id"].as_u64().unwrap(),
            kind: kind(m["kind"].as_str().unwrap()),
            t: of(&m["t"]),
            from: v3(&m["from"]),
            to: v3(&m["to"]),
            up: v3(&m["up"]),
            speed: of(&m["speed"]),
            dur: f(&m["dur"]),
            split: of(&m["split"]),
            exit: m["exit"].as_bool().unwrap_or(false),
            hang_normal: v3(&m["hang"]["normal"]),
            wall_normal: v3(&m["wall"]["normal"]),
        }),
        normal: v3(&v["normal"]),
        track: v3(&v["track"]),
        feet: v3(&v["feet"]),
        lip_y: of(&v["lipY"]),
        grip: f(&v["grip"]),
        yaw: f(&v["yaw"]),
    })
}
fn lens_of(v: &Value) -> Option<ch::Lens> {
    (!v.is_null()).then(|| ch::Lens {
        tan_x: f(&v["tanX"]),
        tan_y: f(&v["tanY"]),
        cx: f(&v["cx"]),
        cy: f(&v["cy"]),
        hx: f(&v["hx"]),
        hy: f(&v["hy"]),
    })
}
fn same_sprite(a: Option<&ch::HandSprite>, v: &Value, what: &str) {
    match a {
        None => assert!(v.is_null(), "{what}: none vs {v}"),
        Some(s) => {
            assert_eq!(s.side, if v["side"] == "R" { 1 } else { 0 }, "{what} side");
            assert_eq!(s.flip, v["flip"].as_bool().unwrap(), "{what} flip");
            for (k, x) in [("x", s.x), ("y", s.y), ("w", s.w), ("h", s.h)] {
                same(x, &v[k], &format!("{what} {k}"));
            }
        }
    }
}

#[test]
fn the_climbing_hands_follow_the_js_frame_for_frame() {
    let Some(fx) = fixture() else { return };
    let c = &fx["climb"];
    let mut law = ch::ClimbHands::new();
    for (n, fr) in c["frames"].as_array().unwrap().iter().enumerate() {
        let climb = climb_of(&fr["climb"]);
        let view = ch::HandsView { yaw: f(&fr["view"]["yaw"]), pitch: f(&fr["view"]["pitch"]), lens: None };
        let out = law.update(f(&fr["dt"]), climb.as_ref(), &view).clone();
        let what = format!("frame {n}");
        same(out.present, &fr["present"], &format!("{what} present"));
        let grips = fr["grips"].as_array().unwrap();
        assert_eq!(out.grips.len(), grips.len(), "{what} grips");
        for (g, v) in out.grips.iter().zip(grips) {
            same_sprite(Some(g), v, &format!("{what} grip"));
        }
        same_sprite(out.reach.as_ref(), &fr["reach"], &format!("{what} reach"));
    }
}

#[test]
fn the_lenses_and_the_pins_are_the_js() {
    let Some(fx) = fixture() else { return };
    let c = &fx["climb"];
    let d = ch::design_lens();
    let want = lens_of(&c["design"]).unwrap();
    assert_eq!(d, want, "DFU's lens");
    for l in c["lenses"].as_array().unwrap() {
        let w = &l["world"];
        let got = ch::climb_lens(
            [f(&l["size"][0]), f(&l["size"][1])],
            [f(&l["at"][0]), f(&l["at"][1])],
            ch::PxRect { x: f(&w["x"]), y: f(&w["y"]), w: f(&w["w"]), h: f(&w["h"]) },
            f(&l["fov"]),
            of(&l["aspect"]),
            f(&l["offsetHeight"]),
        );
        assert_eq!(got, lens_of(&l["lens"]), "lens {l}");
    }
    for p in c["pins"].as_array().unwrap() {
        let lens = lens_of(&p["lens"]).unwrap();
        let got = ch::pin_to_view(f(&p["x"]), f(&p["y"]), &lens, f(&p["turn"]), f(&p["pitch"]));
        match got {
            None => assert!(p["at"].is_null(), "pin {p}"),
            Some(a) => {
                same(a[0], &p["at"][0], "pin x");
                same(a[1], &p["at"][1], "pin y");
            }
        }
    }
}

// ---- the pistol's stances ------------------------------------------------------------------------------------------

fn retail() -> Skeleton {
    let bytes =
        std::fs::read(root().join("vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif"))
            .unwrap();
    build_skeleton(&parse_nif(&bytes).unwrap())
}
fn pose_of(v: &Value) -> Pose {
    let mut p = Pose::new();
    for e in v.as_array().unwrap() {
        let r = e["rotation"].as_array().unwrap();
        let mut rotation = [0f32; 9];
        for i in 0..9 {
            rotation[i] = f(&r[i]) as f32;
        }
        p.insert(
            e["ref"].as_i64().unwrap() as Ref,
            Local { rotation, translation: v3(&e["translation"]).unwrap(), scale: f(&e["scale"]) },
        );
    }
    p
}
fn opts_of(v: &Value) -> ps::StanceOpts {
    let side = |s: &Value| match s.as_str() {
        Some("L") => Some(0),
        Some("R") => Some(1),
        _ => None,
    };
    let att = &v["attitude"];
    ps::StanceOpts {
        w: of(&v["w"]).unwrap_or(1.0),
        ready: of(&v["ready"]).unwrap_or(0.0),
        view: if v["view"] == "first" { ps::StanceView::First } else { ps::StanceView::Third },
        eye: v["eyeRef"].as_i64().map(|r| r as Ref),
        attitude: (!att.is_null()).then(|| {
            let a = att["a"].as_array().unwrap();
            (std::array::from_fn(|i| f(&a[i])), v3(&att["t"]).unwrap())
        }),
        pair: v["pair"].as_bool().unwrap_or(false),
        only: side(&v["only"]),
        free: of(&v["free"]),
        stances: ps::PISTOL_STANCES,
    }
}
fn close3(a: Option<[f64; 3]>, v: &Value, what: &str) {
    match a {
        None => assert!(v.is_null(), "{what}: none vs {v}"),
        Some(a) => {
            for i in 0..3 {
                assert!((a[i] - f(&v[i])).abs() < 1e-9, "{what}[{i}]: {} vs {}", a[i], f(&v[i]));
            }
        }
    }
}

#[test]
fn the_pistol_stances_pose_the_skeleton_as_the_js() {
    let Some(fx) = fixture() else { return };
    let sk = retail();
    let (mut asked, mut worst) = (0, 0f64);
    for (n, c) in fx["pistols"].as_array().unwrap().iter().enumerate() {
        let o = opts_of(&c["opts"]);
        let start = pose_of(&c["start"]);
        let mats = skeleton_space_matrices(&sk, &start, GRAPH_ROOT);
        let req = ps::pistol_stance_request(&sk, &mats, &o);
        let what = format!("case {n}");
        match req {
            None => assert!(c["req"].is_null(), "{what}: no request vs {}", c["req"]),
            Some(r) => {
                asked += 1;
                assert_eq!(r.w, f(&c["req"]["w"]), "{what} w");
                for (s, k) in ["L", "R"].iter().enumerate() {
                    let want = &c["req"][k];
                    let Some(h) = r.hands[s] else {
                        assert!(want.is_null(), "{what} {k}: no hand vs {want}");
                        continue;
                    };
                    close3(h.at, &want["at"], &format!("{what} {k} at"));
                    close3(h.fingers, &want["fingers"], &format!("{what} {k} fingers"));
                    close3(h.palm, &want["palm"], &format!("{what} {k} palm"));
                    close3(h.pole, &want["pole"], &format!("{what} {k} pole"));
                    assert_eq!(h.curl, of(&want["curl"]), "{what} {k} curl");
                    assert_eq!(h.w, of(&want["w"]), "{what} {k} w");
                }
            }
        }
        let mut pose = start.clone();
        let res = ps::apply_pistol_stance(&sk, &mut pose, GRAPH_ROOT, &o);
        assert_eq!(res.is_some(), !c["res"].is_null(), "{what} solved");
        let want = pose_of(&c["pose"]);
        assert_eq!(pose.len(), want.len(), "{what}: the same bones are written");
        for (r, b) in &want {
            let a = pose.get(r).expect("bone posed");
            for i in 0..9 {
                worst = worst.max((a.rotation[i] - b.rotation[i]).abs() as f64);
            }
            for i in 0..3 {
                worst = worst.max((a.translation[i] - b.translation[i]).abs());
            }
        }
    }
    println!("pistol stances: {asked} requests, worst pose gap {worst:e}");
    assert!(asked > 0);
    assert!(worst < 1e-4, "pistol poses off the JS: {worst:e}");
}

// ---- the widgets' pictures -----------------------------------------------------------------------------------------

#[test]
fn the_widgets_pictures_are_named_as_the_js() {
    let Some(fx) = fixture() else { return };
    let w = &fx["widgets"];
    for n in w["names"].as_array().unwrap() {
        let m = n[3].as_i64().map(|m| m as i32);
        let name = wa::widget_texture_name(
            n[0].as_str().unwrap(),
            n[1].as_i64().unwrap(),
            n[2].as_i64().unwrap(),
            m,
            n[4].as_bool().unwrap(),
        );
        assert_eq!(name, n[5].as_str().unwrap(), "{n}");
        assert_eq!(wa::widget_metal_name(m), n[6].as_str(), "{n}");
    }
    let stored: Vec<&str> = w["stored"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    let kept: Vec<&str> = w["kept"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(wa::weapon_widget_source_names(&stored), kept);
    let mods = w["mods"].as_array().unwrap();
    for (m, v) in [wa::WEAPON_WIDGET_MOD, wa::SHIELD_WIDGET_MOD].iter().zip(mods) {
        assert_eq!(
            (m.guid, m.title, m.version, m.author),
            (
                v["guid"].as_str().unwrap(),
                v["title"].as_str().unwrap(),
                v["version"].as_str().unwrap(),
                v["author"].as_str().unwrap()
            )
        );
    }
    for s in w["shields"].as_array().unwrap() {
        let i = s[0].as_i64().unwrap() as i32;
        if let Some(name) = s[1].as_str() {
            assert_eq!(wa::shield_texture_file_name(i), name);
            assert_eq!(wa::shield_sprite_path(i), s[2].as_str().unwrap());
        }
        let size = wa::shield_widget_size(i);
        assert_eq!(size, (!s[3].is_null()).then(|| (f(&s[3]["width"]), f(&s[3]["height"]))), "size {i}");
    }
    let archives: Vec<i32> = wa::SHIELD_ARCHIVE_SIZES.iter().map(|(a, _)| *a).collect();
    assert_eq!(serde_json::json!(archives), w["archives"]);
    assert_eq!(w["sizeMisses"].as_array().unwrap().len(), 0, "every vendored sprite is its archive's size");
}

#[test]
fn a_widget_manifest_is_matched_by_guid_or_title() {
    let m = |s: &str| wa::widget_manifest_matches(&serde_json::from_str(s).unwrap());
    assert_eq!(m(r#"{"GUID":"9f301f2b-298b-43d8-8f3f-c54deaa841e0","ModVersion":"1.6"}"#), Some(false));
    assert_eq!(m(r#"{"ModTitle":"Weapon Widget","ModVersion":"1.7"}"#), Some(true));
    assert_eq!(m(r#"{"ModTitle":"Weapon Widget"}"#), Some(false));
    assert_eq!(m(r#"{"ModTitle":"Shield Widget"}"#), None);
    assert_eq!(
        wa::widget_loose_png(&["a/w_WEAPON04.CIF_0-0.PNG", "b.png"], "w_WEAPON04.CIF_0-0"),
        Some("a/w_WEAPON04.CIF_0-0.PNG")
    );
}

#[test]
fn the_pistol_page_opens_on_the_js_settings() {
    let Some(fx) = fixture() else { return };
    for c in fx["widgets"]["pistolSettings"].as_array().unwrap() {
        let sw = &c["switches"];
        let switches = (!sw.is_null()).then(|| (sw["offset"].as_bool().unwrap(), sw["bob"].as_bool().unwrap()));
        let got = g::pistol_widget_settings(switches);
        let s = &c["settings"];
        let b = |k: &str| s[k].as_bool().unwrap();
        assert_eq!((got.offset, got.bob, got.inertia), (b("offset"), b("bob"), b("inertia")), "{sw}");
        let m = &got.motion;
        for (k, v) in [
            ("offsetSpeed", got.offset_speed),
            ("bobShape", m.bob_shape),
            ("moveSmoothSpeed", m.move_smooth_speed),
            ("bobLength", m.bob_length),
            ("bobSizeXMod", m.bob_size_x_mod),
            ("bobSizeYMod", m.bob_size_y_mod),
            ("bobOffset", m.bob_offset),
            ("bobSmoothSpeed", m.bob_smooth_speed),
            ("inertiaScale", m.inertia_scale),
            ("inertiaSpeed", m.inertia_speed),
            ("inertiaForwardScale", m.inertia_forward_scale),
            ("inertiaForwardSpeed", m.inertia_forward_speed),
        ] {
            same(v, &s[k], k);
        }
        assert_eq!(m.bob_while_idle, b("bobWhileIdle"));
    }
}
