//! Eye Of The Beholder, the Morrowind view and weapon sheathing match the JS (conformance/assets/eotb.mjs).
//! Without the fixture (`node conformance/run-part.mjs eotb` not run) each test passes empty.
use dfo_fpview::eotb::back_shield as bs;
use dfo_fpview::eotb::billboard as bb;
use dfo_fpview::eotb::camera as cam;
use dfo_fpview::eotb::holster as ho;
use dfo_fpview::eotb::lantern as ln;
use dfo_fpview::eotb::layered_weapon as lw;
use dfo_fpview::eotb::sprite as sp;
use dfo_fpview::mw_camera as mwc;
use dfo_fpview::mw_view as mv;
use dfo_fpview::sheathing as ws;
use serde_json::Value;

fn fixture() -> Option<Value> {
    static F: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/eotb.json");
        let text = std::fs::read_to_string(p).ok()?;
        Some(serde_json::from_str(&text).expect("fixture is JSON"))
    })
    .clone()
}

/// A JS number; null is NaN.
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
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn ov3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}
/// Equal as JS doubles: bit for bit, NaN equal to NaN (null).
fn same(a: f64, v: &Value) -> bool {
    if v.is_null() {
        a.is_nan()
    } else {
        a == f(v)
    }
}
fn same3(a: [f64; 3], v: &Value) -> bool {
    (0..3).all(|k| same(a[k], &v[k]))
}
fn ints(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(i).collect()
}

/// 32-bit FNV-1a, as conformance/assets/_util.mjs.
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &x in bytes {
        h = (h ^ x as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn fnv32(words: &[u32]) -> String {
    fnv(&words.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<u8>>())
}

/// eotb.mjs bladePicture: a slanted blade with a wider hilt.
fn blade_picture(w: usize, h: usize, slant: f64, seed: i64) -> Vec<u8> {
    let mut c = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let along = y as f64 / h as f64;
            let mid = w as f64 / 2.0 + (along - 0.5) * slant * w as f64;
            let half = if along > 0.75 { 4.0 } else { 1.5 };
            if (x as f64 - mid).abs() <= half {
                let o = (y * w + x) * 4;
                let (x, y) = (x as i64, y as i64);
                c[o] = ((x * 7 + seed) & 255) as u8;
                c[o + 1] = ((y * 5 + seed * 3) & 255) as u8;
                c[o + 2] = ((x * y + seed) & 255) as u8;
                c[o + 3] = 255;
            }
        }
    }
    c
}

#[test]
fn billboard_tables_and_laws() {
    let Some(fx) = fixture() else { return };
    let j = &fx["billboard"];
    for t in j["tables"].as_array().unwrap() {
        let name = s(&t["t"]);
        assert_eq!(bb::table_base(name), Some(i(&t["base"])), "{name}");
        assert_eq!(bb::frame_count(name), i(&t["frames"]), "{name}");
        for (k, (a, h, l)) in [(0, 0, 0), (3, 2, 1), (5, 1, 2)].into_iter().enumerate() {
            assert_eq!(bb::table_archive(name, a, h, l), i(&t["arch"][k]), "{name} archive {k}");
        }
        for (o, st) in t["states"].as_array().unwrap().iter().enumerate() {
            let got = bb::state_for(name, o as i32 - 1).map(|s| (s.record, s.mirror, s.frames));
            assert_eq!(got, Some((i(&st[0]), b(&st[1]), i(&st[2]))), "{name} state {o}");
        }
        for (a, row) in t["mirror"].as_array().unwrap().iter().enumerate() {
            for o in 0..8 {
                assert_eq!(bb::mirror_flips(a as i32, name, o, 1 + (o % 2)), b(&row[o as usize]), "{name} {a} {o}");
            }
        }
    }
    let dirs: [[f64; 3]; 7] = [
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [-1.0, 0.0, 0.3],
        [0.2, 0.0, -1.0],
        [0.0, 0.0, 0.0],
        [-0.7, 0.0, -0.7],
        [0.5, 0.0, 0.5],
    ];
    let mut k = 0;
    for a in dirs {
        for c in dirs {
            let r = &j["angles"][k];
            assert!(same(bb::signed_angle_y(a, c), &r[0]), "angle {a:?} {c:?}");
            assert_eq!(bb::orientation_for(a, c), i(&r[1]), "orientation {a:?} {c:?}");
            k += 1;
        }
    }
    let mut k = 0;
    for o in -1..9 {
        for d in dirs {
            let want = &j["yaws"][k];
            match bb::portrayed_yaw(o, d) {
                Some(y) => assert!(same(y, want), "yaw {o} {d:?}"),
                None => assert!(want.is_null(), "yaw {o} {d:?}"),
            }
            k += 1;
        }
    }
    for c in j["facing"].as_array().unwrap() {
        let st = &c["s"];
        let inp = bb::FacingInput {
            turn_to_view: i(&st["turnToView"]),
            floating: b(&st["floating"]),
            animating: b(&st["animating"]),
            sheathed: b(&st["sheathed"]),
            spellcasting: b(&st["spellcasting"]),
            stopped: b(&st["stopped"]),
            boat_forward: ov3(&st["boatForward"]),
        };
        assert!(same3(bb::facing_for(&inp, ov3(&c["mv"]), ov3(&c["last"]), v3(&c["cam"])), &c["out"]), "{c}");
    }
    for c in j["choose"].as_array().unwrap() {
        let st = &c[0];
        let inp = bb::TableInput {
            transformed: b(&st["transformed"]),
            riding: b(&st["riding"]),
            stopped: b(&st["stopped"]),
            sheathed: b(&st["sheathed"]),
            spellcasting: b(&st["spellcasting"]),
            using_bow: b(&st["usingBow"]),
            move_speed: f(&st["moveSpeed"]),
            ready_stance: i(&st["readyStance"]),
        };
        assert_eq!(bb::choose_table(&inp), s(&c[1]), "{st}");
    }
    for (k, c) in j["clocks"].as_array().unwrap().iter().enumerate() {
        let (kf, ki) = (k as f64, k as i32);
        let odd = k & 1 != 0;
        assert!(same(bb::frame_time(odd, 0.5 + kf / 8.0), &c[0]), "frame_time {k}");
        assert!(same(bb::speed_mod(odd, k & 2 != 0, k & 4 != 0), &c[1]), "speed_mod {k}");
        assert_eq!(bb::is_footstep_frame(ki, odd), b(&c[2]), "footstep {k}");
        assert!(same(bb::table_move_speed(odd, k & 2 != 0, kf * 1.3), &c[3]), "move speed {k}");
        assert!(same(bb::melee_anim_tick_time(0.3 + kf / 10.0, (1 + k % 6) as f64), &c[4]), "tick {k}");
        assert_eq!(bb::melee_stroke_frames(ki % 7, ki % 3), ints(&c[5]), "stroke {k}");
        assert_eq!(bb::forward_frames(ki % 6), ints(&c[6]), "forward {k}");
        assert_eq!(bb::hold_draw_frames(ki % 6), ints(&c[7]), "hold {k}");
        assert!(same(bb::mirror_revert_time(kf / 3.0, odd), &c[8]), "revert {k}");
    }
    let flags = |v: &Value| bb::ToggleFlags {
        transformed: b(&v["transformed"]),
        riding: b(&v["riding"]),
        spellcasting: b(&v["spellcasting"]),
        sheathed: b(&v["sheathed"]),
        ranged: b(&v["ranged"]),
    };
    for c in j["toggles"].as_array().unwrap() {
        let prev = (!c["prev"].is_null()).then(|| flags(&c["prev"]));
        let rows = bb::auto_toggle_rows(&flags(&c["now"]), prev.as_ref(), b(&c["forced"]));
        let want: Vec<&str> = c["rows"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(rows, want, "{c}");
    }
    for (k, v) in [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5, 3.49, -3.51].into_iter().enumerate() {
        assert!(same(bb::round_to_int(v), &j["round"][k]), "round {v}");
    }
}

#[test]
fn sprite_keys_offsets_and_rider_masks() {
    let Some(fx) = fixture() else { return };
    let j = &fx["sprite"];
    let looks = [
        sp::Look::default(),
        sp::Look { on_foot: 3, on_horse: 2, lycanthropy: 1, horse: 0 },
        sp::Look { on_foot: 7, on_horse: 4, lycanthropy: 2, horse: 0 },
    ];
    for c in j["fors"].as_array().unwrap() {
        let got = sp::sprite_for(s(&c["t"]), i(&c["o"]), i(&c["f"]), &looks[i(&c["look"]) as usize], b(&c["flip"]));
        let w = &c["s"];
        let g = got.unwrap_or_else(|| panic!("{c}"));
        assert_eq!(
            (g.archive, g.record, g.frame, g.mirror, g.key.as_str(), g.rec.as_str(), g.view),
            (
                i(&w["archive"]),
                i(&w["record"]),
                i(&w["frame"]),
                b(&w["mirror"]),
                s(&w["key"]),
                s(&w["rec"]),
                i(&w["view"])
            ),
            "{c}"
        );
    }
    for c in j["offsets"].as_array().unwrap() {
        let o = sp::sprite_offset(i(&c[0]), i(&c[1]), 1.0);
        let w = &c[2];
        assert!(same(o.scale, &w["scale"]) && same(o.x, &w["x"]) && same(o.y, &w["y"]), "{c}");
    }
    for (k, c) in j["sizes"].as_array().unwrap().iter().enumerate() {
        let st = &c[0];
        let m = sp::size_mod(b(&st["riding"]), b(&st["transformed"]), f(&st["scale"]));
        assert!(same(m, &c[1]), "size_mod {k}");
        let (w, h) = sp::sprite_size((40 + k) as f64, (90 - k) as f64, m, 1.0 + (k % 3) as f64 / 4.0);
        assert!(same(w, &c[2]["w"]) && same(h, &c[2]["h"]), "size {k}");
    }
    for c in j["keys"].as_array().unwrap() {
        let want: Vec<&str> = c[1].as_array().unwrap().iter().map(s).collect();
        assert_eq!(sp::table_keys(s(&c[0]), 1, &looks[1]), want, "{c}");
    }
    let masks = j["masks"].as_array().unwrap();
    assert_eq!(dfo_fpview::eotb::rider_masks::rider_masks().len(), masks.len(), "mask count");
    for c in masks {
        let (key, w, h) = (s(&c[0]), i(&c[1]) as usize, i(&c[2]) as usize);
        assert_eq!(fnv(&sp::rider_spare_of(key, w, h).unwrap()), s(&c[3]), "{key}");
        assert!(sp::rider_spare_of(key, w + 1, h).is_none(), "{key} wrong size");
    }
    let pic: Vec<u32> = (0..35u32).map(|k| k.wrapping_mul(2654435761)).collect();
    assert_eq!(fnv32(&sp::flip_rows(&pic, 5, 7)), s(&j["flip"]));
}

#[test]
fn lantern_swings_and_hangs() {
    let Some(fx) = fixture() else { return };
    let j = &fx["lantern"];
    for (k, r) in j["rear"].as_array().unwrap().iter().enumerate() {
        assert_eq!(ln::is_rear_view(k as i32 - 2), b(r), "rear {k}");
    }
    let mut l = ln::SpriteLantern::default();
    for (k, c) in j["frames"].as_array().unwrap().iter().enumerate() {
        let kf = k as f64;
        let (fxv, fz, speed) = (f(&c["fx"]), f(&c["fz"]), f(&c["speed"]));
        let stride = ln::sprite_stride(speed > 0.0, speed, (k % 4) as f64, 0.07 * (k % 3) as f64, 0.25, 4.0);
        match stride {
            Some(v) => assert!(same(v, &c["stride"]), "stride {k}"),
            None => assert!(c["stride"].is_null(), "stride {k}"),
        }
        if k == 30 {
            l.rest();
        }
        ln::step_sprite_lantern(&mut l, 1.0 / 30.0, fxv, fz, speed, stride);
        let base = [kf * 0.1, 0.0, 2.0];
        let eye = [kf * 0.1 - 2.0, 1.7, -1.0];
        ln::hang_sprite_lantern(
            &mut l,
            base,
            1.8,
            fxv,
            fz,
            eye,
            base,
            kf * 0.17,
            1.0 + (k % 3) as f64 / 5.0,
            (12.0, 30.0),
        );
        assert!(same3(l.hook, &c["hook"]), "hook {k}");
        assert!(same3(l.d, &c["d"]), "d {k}");
        assert!(same3(l.right, &c["right"]) && same3(l.up, &c["up"]), "basis {k}");
        assert!(same3(l.origin, &c["origin"]) && same3(l.mid, &c["mid"]), "origin {k}");
        assert!(same(l.w, &c["w"]) && same(l.h, &c["h"]) && same(l.full_h, &c["fullH"]), "size {k}");
    }
}

#[test]
fn back_shield_and_holster_pictures_and_hangs() {
    let Some(fx) = fixture() else { return };
    let j = &fx["backShield"];
    for c in j["pics"].as_array().unwrap() {
        let (w, h, sd) = (i(&c["w"]) as usize, i(&c["h"]) as usize, c["s"].as_i64().unwrap());
        let (face, inside) = (blade_picture(w, h, 0.4, sd), blade_picture(w, h, -0.3, sd + 1));
        let p = bs::back_shield_picture(&bs::ShieldPicture { width: w, height: h, face: &face, inside: &inside });
        assert_eq!((p.width, p.height), (i(&c["width"]) as usize, i(&c["height"]) as usize), "{c}");
        assert_eq!((fnv(&p.colors), fnv(&p.mirror)), (s(&c["colors"]).into(), s(&c["mirror"]).into()), "{c}");
        assert!(same(p.w, &c["mw"]) && same(p.h, &c["mh"]), "{c}");
    }
    for (v, want) in j["seen"].as_array().unwrap().iter().enumerate() {
        assert!(same(bs::back_shield_seen(0.5, v as i32 - 1), want), "seen {v}");
    }

    let j = &fx["holster"];
    for c in j["pics"].as_array().unwrap() {
        let (w, h) = (i(&c["w"]) as usize, i(&c["h"]) as usize);
        let colors = blade_picture(w, h, f(&c["sl"]), c["s"].as_i64().unwrap());
        let ax = ho::weapon_picture_axis(w, h, &colors);
        match (&ax, &c["ax"]) {
            (None, Value::Null) => {}
            (Some(a), want) => {
                let got = [a.mx, a.my, a.ux, a.uy, a.rx, a.ry, a.s0, a.s1, a.w0, a.w1, a.nx, a.ny, a.rho];
                let keys = ["mx", "my", "ux", "uy", "rx", "ry", "s0", "s1", "w0", "w1", "nx", "ny", "rho"];
                for (g, k) in got.iter().zip(keys) {
                    assert!(same(*g, &want[k]), "axis {k} {c}");
                }
            }
            _ => panic!("axis {c}"),
        }
        let up = ho::upright_weapon_picture(&ho::Picture { width: w, height: h, colors });
        match (up, &c["up"]) {
            (None, Value::Null) => {}
            (Some(u), want) => {
                assert_eq!((u.width, u.height), (i(&want["width"]) as usize, i(&want["height"]) as usize), "{c}");
                assert_eq!((fnv(&u.colors), fnv(&u.mirror)), (s(&want["colors"]).into(), s(&want["mirror"]).into()));
                assert!(same(u.w, &want["w"]) && same(u.h, &want["h"]), "{c}");
            }
            _ => panic!("upright {c}"),
        }
    }
    let figs = [
        ho::Figure { base: 0.0, mpp: 0.019, ..Default::default() },
        ho::Figure {
            base: 0.1,
            mpp: 0.029,
            shift: Some(0.05),
            art: Some(1.2),
            chest: Some(3.0),
            chest_half: Some(11.0),
            ..Default::default()
        },
        ho::Figure { base: 0.0, mpp: 0.019, head: Some(-2.0), chest_half: Some(9.0), ..Default::default() },
    ];
    let alt = ho::HangSpec { side: 0.07, ..bs::BACK_SHIELD };
    for c in j["hangs"].as_array().unwrap() {
        let spec = if b(&c["alt"]) { alt } else { ho::back_holster() };
        let got = ho::hang_sprite_holster(
            &figs[i(&c["fi"]) as usize],
            i(&c["view"]),
            [0.5, 0.2, -0.3],
            v3(&c["eye"]),
            v3(&c["cr"]),
            ho::HangArt { w: 0.2, h: 1.1 },
            &spec,
        );
        let w = &c["l"];
        let g = got.unwrap_or_else(|| panic!("{c}"));
        assert!(same3(g.right, &w["right"]) && same3(g.up, &w["up"]), "basis {c}");
        assert!(same3(g.origin, &w["origin"]) && same3(g.mid, &w["mid"]), "origin {c}");
        assert!(same(g.w, &w["w"]) && same(g.h, &w["h"]) && same(g.full_h, &w["fullH"]), "size {c}");
        assert_eq!(g.mirror, b(&w["mirror"]), "{c}");
    }
    for (k, want) in j["onBack"].as_array().unwrap().iter().enumerate() {
        assert_eq!(ho::holsters_on_back(k as i32 + 100), b(want), "template {}", k + 100);
    }
}

#[test]
fn sheathing_parts_of_the_vendored_meshes() {
    let Some(fx) = fixture() else { return };
    let j = &fx["sheathing"];
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let files = ws::sheathing_files(&root);
    let names: Vec<&str> = files.iter().map(|(n, _)| n.as_str()).collect();
    let want: Vec<&str> = j["files"].as_array().unwrap().iter().map(s).collect();
    assert_eq!(names, want);
    let find = |p: &str| -> Option<Vec<u8>> {
        let p = p.to_lowercase();
        files.iter().find(|(n, _)| *n == p).map(|(_, f)| std::fs::read(f).unwrap())
    };
    let weapon = [1u8, 2, 3, 4, 5];
    let ammo = [9u8, 9, 9];
    for c in j["cases"].as_array().unwrap() {
        let no_bone = b(&c["noBone"]);
        let has_bone = move |_: &str| !no_bone;
        let count = i(&c["count"]);
        let r = ws::resolve_holster_parts(&ws::HolsterIn {
            mw_type: Some(i(&c["mwType"])),
            weapon_model: s(&c["model"]),
            weapon_bytes: Some(&weapon),
            ammo: Some((&ammo, i(&c["ammoType"]))),
            ammo_count: if count < 0 { usize::MAX } else { count as usize },
            find: &find,
            has_bone: &has_bone,
        });
        let notes: Vec<&str> = c["notes"].as_array().unwrap().iter().map(s).collect();
        assert_eq!(r.notes.len(), notes.len(), "{c}");
        let info = r.info.as_ref().unwrap();
        let wi = &c["info"];
        assert_eq!(info.bone, s(&wi["bone"]), "{c}");
        let opt = |k: &str| wi.get(k).filter(|v| !v.is_null());
        assert_eq!(info.reason, opt("reason").map(s), "{c}");
        if wi.get("scabbard").is_some() {
            assert_eq!(info.scabbard.as_deref(), opt("scabbard").map(s), "{c}");
            assert_eq!(info.weapon_node, b(&wi["weaponNode"]), "{c}");
            assert_eq!(info.thrown, b(&wi["thrown"]), "{c}");
        }
        if let Some(e) = opt("weaponNodeEmpty") {
            assert_eq!(info.weapon_node_empty, b(e), "{c}");
            assert_eq!(info.quiver as i64, wi["quiver"].as_i64().unwrap(), "{c}");
        }
        let parts = c["parts"].as_array().unwrap();
        assert_eq!(r.parts.len(), parts.len(), "{c}");
        for (p, w) in r.parts.iter().zip(parts) {
            assert_eq!((p.slot, p.bone, fnv(&p.bytes)), (s(&w["slot"]), s(&w["bone"]), s(&w["bytes"]).into()), "{c}");
            assert_eq!(p.exclude_node, w["exclude"].as_str(), "{c}");
            assert_eq!(p.under_node, w["under"].as_str(), "{c}");
            assert_eq!(p.inherit_offset_from, w["inherit"].as_str(), "{c}");
            assert_eq!(
                p.tag.map(|(a, n)| [a as i64, n as i64]),
                w["tag"].as_array().map(|t| [t[0].as_i64().unwrap(), t[1].as_i64().unwrap()]),
                "{c}"
            );
            match (&p.pre_transform, &w["pre"]) {
                (None, Value::Null) => {}
                (Some(m), want) => {
                    let got: Vec<f64> = m.a.iter().map(|&x| x as f64).chain(m.t).collect();
                    assert!(got.iter().enumerate().all(|(k, g)| same(*g, &want[k])), "pre {c}");
                }
                _ => panic!("pre {c}"),
            }
        }
    }
    for (t, want) in j["bones"].as_array().unwrap().iter().enumerate() {
        let t = t as i32 - 2;
        assert_eq!(ws::sheathing_bone(t), want[0].as_str(), "bone {t}");
        assert_eq!(ws::holsters(t), b(&want[1]), "holsters {t}");
    }
    let paths = [
        "meshes/w/sword.nif",
        "meshes/w.x/sword",
        "sword",
        "",
        "Meshes\\Base_Anim.NIF",
        "meshes/xbase_anim.1st.nif",
        "a/b.c/d",
    ];
    for (p, w) in paths.iter().zip(j["paths"].as_array().unwrap()) {
        assert_eq!(ws::sheathed_mesh_path(p), s(&w[0]), "{p}");
        assert_eq!(ws::animations_dir_of(p), s(&w[1]), "{p}");
        assert_eq!(ws::vendored_data_path(p), s(&w[2]), "{p}");
        let hp: Vec<&str> = w[3].as_array().unwrap().iter().map(s).collect();
        assert_eq!(ws::holster_part_paths(p), hp, "{p}");
    }
    let archives: Vec<Vec<String>> = [
        vec![
            "animations/base_anim/a.nif",
            "Animations\\Base_Anim\\B.NIF",
            "animations/base_anim/c.kf",
            "animations/xbase_anim/d.nif",
        ],
        vec!["animations/xbase_anim/d.nif", "animations/xbase_anim/e.nif"],
    ]
    .iter()
    .map(|v| v.iter().map(|x| x.to_string()).collect())
    .collect();
    for (k, (base, skel)) in
        [("meshes/base_anim.nif", "meshes/xbase_anim.nif"), ("meshes/base_anim.nif", "meshes/base_anim.nif")]
            .into_iter()
            .enumerate()
    {
        let want: Vec<&str> = j["sources"][k].as_array().unwrap().iter().map(s).collect();
        assert_eq!(ws::bone_sources_for(base, skel, &archives), want, "sources {k}");
    }
    for c in j["hidden"].as_array().unwrap() {
        let tag = c[3].as_object().map(|t| (t["i"].as_u64().unwrap() as usize, t["n"].as_u64().unwrap() as usize));
        assert_eq!(ws::holster_hidden(s(&c[0]), b(&c[1]), b(&c[2]), tag), c[4].as_bool(), "{c}");
    }
}

/// eotb.mjs bodyCanvas: a body-like blob and a scatter of specks.
fn body_canvas(w: usize, h: usize, seed: usize) -> lw::Canvas {
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let dx = (x as f64 - w as f64 / 2.0) / (w as f64 / 4.0);
            let dy = (y as f64 - h as f64 / 2.0) / (h as f64 / 2.4);
            if dx * dx + dy * dy <= 1.0 || (x + y * 3 + seed).is_multiple_of(97) {
                let o = (y * w + x) * 4;
                data[o] = ((x * 3 + seed) & 255) as u8;
                data[o + 1] = ((y * 2 + seed) & 255) as u8;
                data[o + 2] = ((x ^ y) & 255) as u8;
                data[o + 3] = 255;
            }
        }
    }
    lw::Canvas { width: w, height: h, data }
}

/// eotb.mjs bowPicture: a straight string and a bowed limb with a grip gap.
fn bow_picture(w: usize, h: usize) -> ho::Picture {
    let mut c = vec![0u8; w * h * 4];
    let mut put = |x: i64, y: usize| {
        if x >= 0 && (x as usize) < w {
            let o = (y * w + x as usize) * 4;
            c[o] = (120 + y) as u8;
            c[o + 1] = 80;
            c[o + 2] = (x * 9) as u8;
            c[o + 3] = 255;
        }
    };
    for y in 0..h {
        put(2, y);
        let t = y as f64 / (h - 1) as f64;
        let x = dfo_mw::jsmath::js_round(2.0 + 9.0 * dfo_mw::jsmath::v8math::sin(std::f64::consts::PI * t)) as i64;
        if (t - 0.5).abs() > 0.06 {
            put(x, y);
            put(x + 1, y);
        }
    }
    ho::Picture { width: w, height: h, colors: c }
}

fn same_fields(got: &[(&str, f64)], want: &Value, what: &str) {
    for (k, g) in got {
        assert!(same(*g, &want[*k]), "{what} {k}: {g} vs {}", want[*k]);
    }
}

fn rig_out(fr: &lw::RigFrame) -> (Vec<f64>, String, f64) {
    let w = fr.w.map(|w| w.to_vec()).unwrap_or_else(|| vec![fr.q[0], fr.q[1], fr.t[0], fr.t[1]]);
    (w, fr.d.clone(), fr.side)
}

#[test]
fn layered_weapon_drawn_into_the_hand() {
    let Some(fx) = fixture() else { return };
    let j = &fx["layered"];
    for c in j["of"].as_array().unwrap() {
        let item = lw::HeldItem { group: c[2].as_str(), template: i(&c[0]), material: Some(f(&c[1])) };
        assert_eq!(lw::layered_weapon_of(Some(&item)).as_deref(), c[3].as_str(), "{c}");
    }
    for c in j["shown"].as_array().unwrap() {
        assert_eq!(lw::weapon_shown_for(s(&c[0]), c[1].as_str(), b(&c[2])).as_deref(), c[3].as_str(), "{c}");
    }
    for c in j["cuts"].as_array().unwrap() {
        let code = c[0].as_str();
        assert_eq!(lw::swing_kind_of(code), s(&c[1]), "{c}");
        assert_eq!(lw::swing_cut_of(code, false), ints(&c[2]), "{c}");
        assert_eq!(lw::swing_cut_of(code, true), ints(&c[3]), "{c}");
        assert_eq!(code.is_some_and(lw::is_bow_code), b(&c[4]), "{c}");
        assert_eq!(code.is_some_and(lw::is_gun_code), b(&c[5]), "{c}");
    }
    let blade = ho::Picture { width: 14, height: 40, colors: blade_picture(14, 40, 0.3, 7) };
    let bow = bow_picture(16, 50);
    let pb = lw::held_picture(&blade).expect("blade held");
    let pc = lw::held_chain(pb.clone());
    let pw = lw::held_bow(&bow).expect("bow held");
    let held_fields = |p: &lw::HeldPicture| {
        vec![
            ("gx", p.gx),
            ("gy", p.gy),
            ("ux", p.ux),
            ("uy", p.uy),
            ("rx", p.rx),
            ("ry", p.ry),
            ("from", p.from),
            ("to", p.to),
            ("half", p.half),
        ]
    };
    same_fields(&held_fields(&pb), &j["pics"]["blade"], "blade");
    same_fields(&held_fields(&pc), &j["pics"]["chain"], "chain");
    if let Some(ch) = &pc.chain {
        let w = &j["pics"]["chain"]["chain"];
        same_fields(
            &[
                ("x", ch.x),
                ("y", ch.y),
                ("dx", ch.dx),
                ("dy", ch.dy),
                ("lead", ch.lead),
                ("len", ch.len),
                ("half", ch.half),
            ],
            w,
            "chain",
        );
        assert_eq!(fnv(&ch.img.colors), s(&w["img"]));
    } else {
        assert!(j["pics"]["chain"]["chain"].is_null());
    }
    same_fields(
        &[
            ("gx", pw.gx),
            ("gy", pw.gy),
            ("ux", pw.ux),
            ("uy", pw.uy),
            ("rx", pw.rx),
            ("ry", pw.ry),
            ("long", pw.long),
            ("reach", pw.reach),
            ("back", pw.back),
        ],
        &j["pics"]["bow"],
        "bow",
    );
    let (hb, hc, hw) = (lw::Held::Weapon(pb), lw::Held::Weapon(pc), lw::Held::Bow(pw));
    let mut k = 0;
    let draws = j["draws"].as_array().unwrap();
    let thrusts = j["thrusts"].as_array().unwrap();
    for body in ["male", "female"] {
        let (len, cm) = (lw::weapon_len(body), lw::weapon_cm(body));
        for d in draws.iter().filter(|d| s(&d[0]) == body) {
            let (rf, top, code, view) = (s(&d[1]), s(&d[2]), s(&d[3]), i(&d[4]));
            let (swing, mirror, has_pic) = (b(&d[5]), b(&d[6]), b(&d[7]));
            let fr = lw::weapon_rig_of(body, rf, top).unwrap_or_else(|| panic!("{d}"));
            let frame: i32 = rf.split('-').nth(1).unwrap().parse().unwrap();
            let pic = has_pic.then(|| {
                if lw::is_bow_code(code) {
                    &hw
                } else if code.starts_with("fl") {
                    &hc
                } else {
                    &hb
                }
            });
            let seed = (frame as usize) + draws_ci(code);
            let mut out = body_canvas(132, 104, seed);
            let art = lw::Art { bow: Some(lw::bow_len(body)), pic, cm, swing, mirror, frame: swing.then_some(frame) };
            lw::draw_weapon(&mut out, fr, code, len, view, &art);
            assert_eq!(fnv(&out.data), s(&d[8]), "draw {d}");
            k += 1;
        }
        for t in thrusts.iter().filter(|t| s(&t[0]) == body) {
            let (rf, top, code, view) = (s(&t[1]), s(&t[2]), s(&t[3]), i(&t[4]));
            let fr = lw::weapon_rig_of(body, rf, top);
            let frame: i32 = rf.split('-').nth(1).unwrap().parse().unwrap();
            let got = lw::thrust_rig_of(fr, Some(code), view, frame, len);
            match (got, &t[5]) {
                (None, Value::Null) => {}
                (Some(g), w) => {
                    let (gw, gd, gs) = rig_out(&g);
                    assert!(gw.iter().enumerate().all(|(n, v)| same(*v, &w["w"][n])), "thrust w {t}");
                    assert_eq!((gd.as_str(), gs), (s(&w["d"]), f(&w["side"])), "thrust {t}");
                }
                _ => panic!("thrust {t}"),
            }
        }
    }
    assert_eq!(k, draws.len());
    for o in j["offs"].as_array().unwrap() {
        let fr = lw::weapon_rig_of(s(&o[0]), s(&o[1]), s(&o[2]));
        match (lw::off_rig_of(fr), &o[3]) {
            (None, Value::Null) => {}
            (Some(g), w) => {
                let (gw, gd, gs) = rig_out(&g);
                assert!(gw.iter().enumerate().all(|(n, v)| same(*v, &w["w"][n])), "off w {o}");
                assert_eq!((gd.as_str(), gs), (s(&w["d"]), f(&w["side"])), "off {o}");
                assert_eq!(
                    g.cv.map(|c| c.to_vec()),
                    w["cv"].as_array().map(|a| a.iter().map(f).collect()),
                    "off cv {o}"
                );
            }
            _ => panic!("off {o}"),
        }
    }

    let (sw, sh) = (132 * 3, 104);
    let mut strip = lw::Canvas { width: sw, height: sh, data: vec![0u8; sw * sh * 4] };
    for y in 0..sh {
        for x in 0..sw {
            let o = (y * sw + x) * 4;
            let tx = x % 132;
            if (tx as f64 - 60.0 - y as f64 * 0.3).abs() < (3 + x / 132) as f64 {
                strip.data[o] = (128 + (tx + y) % 9 - 4) as u8;
                strip.data[o + 1] = (128 + (tx * y) % 7 - 3) as u8;
                strip.data[o + 2] = if (tx + y) % 11 == 0 { 40 } else { 255 };
                strip.data[o + 3] = 200;
            }
        }
    }
    let removes = j["removes"].as_array().unwrap();
    let mut r = 0;
    for (k, top) in ["l", "c", "p"].into_iter().enumerate() {
        let mask = lw::mask_tile(&strip, top);
        let from = lw::fill_from(&strip, top);
        let from_bytes: Vec<u8> = from.iter().flat_map(|v| v.to_le_bytes()).collect();
        for fill in [None, Some([0.0, 3.0, -2.0]), Some([1.0, 64.0, 1.0])] {
            for use_from in [false, true] {
                let w = &removes[r];
                r += 1;
                let mut out = body_canvas(132, 104, k);
                lw::remove_weapon(&mut out, &mask, fill, use_from.then_some(from.as_slice()));
                assert_eq!(fnv(&mask), s(&w[3]), "mask {w}");
                assert_eq!(fnv(&from_bytes), s(&w[4]), "from {w}");
                assert_eq!(fnv(&out.data), s(&w[5]), "remove {w}");
            }
        }
    }
    for (k, w) in j["misc"].as_array().unwrap().iter().enumerate() {
        let a = body_canvas(60, 50, k * 11);
        let mut rf = body_canvas(60, 50, k * 11 + 3);
        for n in 0..40 {
            let o = (((n * 7 + k) % 50) * 60 + (n * 13) % 60) * 4;
            rf.data[o + 3] = 255 - rf.data[o + 3];
        }
        assert_eq!(fnv(&lw::art_bow_px(&a)), s(&w[0]), "art_bow_px {k}");
        let mut b2 = a.clone();
        lw::bow_from(&mut b2, &rf);
        assert_eq!(fnv(&b2.data), s(&w[1]), "bow_from {k}");
        let mut sp = a.clone();
        for n in 0..30 {
            let o = ((n * 37 + k * 5) % 3000) * 4;
            sp.data[o] = 7;
            sp.data[o + 3] = 255;
        }
        lw::drop_specks(&mut sp, &a.data);
        assert_eq!(fnv(&sp.data), s(&w[2]), "drop_specks {k}");
        let mut fr = lw::weapon_rig_of("male", "1-1", "l").unwrap().clone();
        fr.t = [30.0, 25.0];
        fr.hr = 9.0 + k as f64;
        let mut rh = a.clone();
        lw::recolour_hammer(&mut rh, &[1u8; 3000], &fr, k as i32);
        assert_eq!(fnv(&rh.data), s(&w[3]), "recolour {k}");
    }
    for c in j["chains"].as_array().unwrap() {
        let cv = c[0].as_array().map(|a| [f(&a[0]), f(&a[1])]);
        let frame = i(&c[4]);
        let got = lw::chain_way(cv, (f(&c[1]), f(&c[2])), b(&c[3]), (frame != 6).then_some(frame));
        let w = &c[5];
        let third = if w.get(2).is_some() { same(got[2], &w[2]) } else { got[2] == 0.0 };
        assert!(same(got[0], &w[0]) && same(got[1], &w[1]) && third, "{c}");
    }
    for (k, body) in ["male", "female", "other"].into_iter().enumerate() {
        let w = &j["bodies"][k];
        assert!(
            same(lw::weapon_len(body), &w[0]) && same(lw::bow_len(body), &w[1]) && same(lw::weapon_cm(body), &w[2])
        );
    }
    assert_eq!(lw::weapon_span().to_vec(), ints(&j["span"]));
}

/// The code's index in eotb.mjs's code list, which seeds the canvas.
fn draws_ci(code: &str) -> usize {
    const SHAPES: [&str; 22] = [
        "dg", "tn", "sf", "ss", "wk", "bs", "sa", "ls", "kt", "cm", "dk", "mc", "fl", "wh", "ba", "wa", "sb", "lb",
        "ha", "lf", "tl", "pt",
    ];
    match code {
        "0" => 22,
        "ls" => 23,
        "xx3" => 24,
        _ => SHAPES.iter().position(|s| code.starts_with(s)).unwrap_or_else(|| panic!("code {code}")),
    }
}

/// eotb.mjs wallCast: the plane z = c, hit from either side.
fn wall_cast(c: f64) -> impl Fn([f64; 3], [f64; 3], f64) -> Option<f64> {
    move |o, d, m| {
        if d[2].abs() < 1e-9 {
            return None;
        }
        let t = (c - o[2]) / d[2];
        (t >= 0.0 && t <= m).then_some(t)
    }
}

fn event_json(e: &cam::CameraEvent) -> Value {
    use cam::CameraEvent as E;
    match e {
        E::Billboard { active, first_person } => serde_json::json!(["billboard", active, first_person]),
        E::TorchDefault => serde_json::json!(["torch"]),
        E::Reload => serde_json::json!(["reload"]),
        E::Offset(on) => serde_json::json!(["offset", on]),
        E::Popup(m) => serde_json::json!(["popup", m]),
        E::Log(m) => serde_json::json!(["log", m]),
    }
}

fn cam_state(v: &Value) -> cam::CamState {
    cam::CamState {
        riding: b(&v["riding"]),
        weapon_ready: b(&v["weaponReady"]),
        transformed: b(&v["transformed"]),
        spellcasting: b(&v["spellcasting"]),
        sheathed: v["sheathed"].as_bool(),
        using_bow: b(&v["usingBow"]),
    }
}

fn same_eye(o: &cam::EyeOut, w: &Value, what: &str) {
    assert!(same3(o.eye, &w["eye"]), "{what} eye {:?} vs {}", o.eye, w["eye"]);
    assert_eq!(o.third_person, b(&w["third"]), "{what} third");
    assert!(same(o.distance, &w["distance"]), "{what} distance {} vs {}", o.distance, w["distance"]);
    match (o.focal, &w["focal"]) {
        (None, Value::Null) => {}
        (Some(f), wf) => assert!(same3(f, wf), "{what} focal {f:?} vs {wf}"),
        _ => panic!("{what} focal"),
    }
}

#[test]
fn eotb_camera_session() {
    let Some(fx) = fixture() else { return };
    let j = &fx["cameras"];
    let sets = j["settingsIn"].as_array().unwrap();
    let getter = |set: &Value| {
        let set = set.clone();
        move |k: &str| set.get(k).cloned()
    };
    for (k, set) in sets.iter().enumerate() {
        let g = getter(set);
        let c = if set.is_null() { cam::read_camera_settings(None) } else { cam::read_camera_settings(Some(&g)) };
        let w = &j["settings"][k];
        assert_eq!(c.start_in_third, b(&w["startInThird"]), "settings {k}");
        same_fields(
            &[
                ("x", c.x),
                ("y", c.y),
                ("z", c.z),
                ("minZ", c.min_z),
                ("riding", c.riding),
                ("speed", c.speed),
                ("dampen", c.dampen),
                ("mirrorTime", c.mirror_time),
                ("increment", c.increment),
                ("boatTarget", c.boat_target),
                ("firstPersonBillboard", c.first_person_billboard),
            ],
            w,
            "settings",
        );
        assert_eq!(
            (c.mirror_auto, c.scrollable, c.auto_pov_switch, c.billboard, c.debug_messages),
            (
                b(&w["mirrorAuto"]),
                b(&w["scrollable"]),
                b(&w["autoPOVSwitch"]),
                b(&w["billboard"]),
                b(&w["debugMessages"])
            ),
            "settings {k}"
        );
        for (row, v) in w["auto"].as_object().unwrap() {
            assert_eq!(c.auto[row], i(v), "settings {k} {row}");
        }
        for (name, o) in [("Boat", c.boat), ("Mount", c.mount), ("Weapon", c.weapon)] {
            let wo = &w["overrides"][name];
            assert_eq!(o.enabled, b(&wo["enabled"]), "{name}");
            same_fields(&[("x", o.x), ("y", o.y), ("z", o.z)], wo, name);
        }
    }
    for (k, w) in j["basis"].as_array().unwrap().iter().enumerate() {
        let (yaw, pitch) = (k as f64 * 0.6, k as f64 * 0.1 - 0.5);
        assert!(same3(cam::body_vector([1.0, 2.0, 3.0], yaw), &w[0]), "body {k}");
        let bs = cam::eye_basis(yaw, pitch);
        assert!(same3(bs.right, &w[1]["right"]) && same3(bs.up, &w[1]["up"]) && same3(bs.forward, &w[1]["forward"]));
        assert!(same3(cam::eye_vector([0.3, -1.0, 2.0], yaw, pitch), &w[2]), "eye vector {k}");
    }
    for (k, w) in j["sea"].as_array().unwrap().iter().enumerate() {
        assert!(same(mwc::sea_zoom_reach(k as f64 * 1.7), &w[0]), "sea reach {k}");
        assert!(same(mwc::sea_zoom_step(1.0 + k as f64, ((k % 5) as f64) - 2.0, 3.0, 40.0), &w[1]), "sea step {k}");
    }
    for (k, w) in j["ease"].as_array().unwrap().iter().enumerate() {
        let kf = k as f64;
        let prev = (k % 4 != 0).then_some(kf * 0.2);
        assert!(same(mv::spire_camera_ease(prev, kf * 0.17, 2.0, 0.03 * kf), &w[0]), "ease {k}");
        assert_eq!(mv::spire_shaft_facing([kf.sin(), kf.cos()], kf * 0.4, k % 2 == 0), b(&w[1]), "facing {k}");
        assert!(same(mv::spire_shaft_ease(kf * 0.03, (k % 3) as f64 * 0.2, 0.05, k % 7 == 0), &w[2]), "shaft ease {k}");
    }

    let boat = &j["boat"];
    let (pos, centre) = (v3(&boat["position"]), v3(&boat["center"]));
    let the_boat = cam::Boat {
        position: pos,
        center_local: [centre[0] - pos[0], centre[1] - pos[1], centre[2] - pos[2]],
        extents: v3(&boat["extents"]),
        flag_position: Some(v3(&boat["flag"])),
    };
    let mut c = cam::EotbCamera::new();
    for (n, step) in j["eotb"].as_array().unwrap().iter().enumerate() {
        let op = &step["op"];
        let what = format!("op {n} {op}");
        let r: Value = match s(&op[0]) {
            "load" => {
                let idx = i(&op[1]) - 1;
                let set = if idx >= 0 { sets[idx as usize].clone() } else { Value::Null };
                let g = getter(&set);
                if set.is_null() {
                    c.load_settings(None);
                } else {
                    c.load_settings(Some(&g));
                }
                Value::Null
            }
            "start" => c.start().into(),
            "wheel" => c.wheel(i(&op[1])).into(),
            "switch" => c.switch_shoulder().into(),
            "toggleAuto" => c.toggle_auto().into(),
            "transition" => {
                let k = s(&op[1]);
                serde_json::json!([c.transition(k), c.transition_decides(k)])
            }
            "pos" => {
                c.on_position_update(v3(&op[1]));
                Value::Null
            }
            "newGame" => c.on_new_game(b(&op[1])).into(),
            "loadGame" => c.on_load(b(&op[1])).into(),
            "seaReach" => {
                c.set_sea_reach(f(&op[1]));
                Value::Null
            }
            "sail" => {
                c.on_update_sailing(b(&op[1]), b(&op[1]).then_some(the_boat));
                c.is_sailing().into()
            }
            "toggleOffset" => c.toggle_offset(b(&op[1])).into(),
            "tick" => {
                let t = c.tick(&cam_state(&op[1]));
                serde_json::json!([t, c.scroll(), c.mirrored(), c.auto_armed()])
            }
            "eye" => {
                let e = &op[1];
                let wall = (!e["wall"].is_null()).then(|| wall_cast(f(&e["wall"])));
                let o = c.eye(&cam::EyeIn {
                    fp_eye: v3(&e["fpEye"]),
                    feet: v3(&e["feet"]),
                    yaw: f(&e["yaw"]),
                    pitch: f(&e["pitch"]),
                    dt: f(&e["dt"]),
                    raycast: wall.as_ref().map(|w| w as cam::Raycast),
                    pivot_floor: e["pivotFloor"].as_f64(),
                    state: cam_state(&e["state"]),
                });
                same_eye(&o, &step["r"], &what);
                let bd = c.bounds();
                assert!(same3(bd, &step["r"]["bounds"]), "{what} bounds {bd:?}");
                step["r"].clone()
            }
            other => panic!("op {other}"),
        };
        if s(&op[0]) != "eye" {
            match (&r, &step["r"]) {
                (Value::Array(a), Value::Array(w)) => {
                    assert_eq!(a.len(), w.len(), "{what}");
                    for (x, y) in a.iter().zip(w) {
                        if y.is_number() {
                            assert!(same(f(x), y), "{what}: {r} vs {}", step["r"]);
                        } else {
                            assert_eq!(x, y, "{what}");
                        }
                    }
                }
                (a, w) => assert_eq!(a, w, "{what}"),
            }
        }
        let ev: Vec<Value> = c.drain_events().iter().map(event_json).collect();
        assert_eq!(Value::Array(ev), step["ev"], "{what} events");
    }
}

#[test]
fn mw_camera_and_spire_session() {
    let Some(fx) = fixture() else { return };
    let j = &fx["cameras"]["mw"];
    let mut c = mwc::MwCamera::new();
    let mut spire = mv::Spire::default();
    for (k, (st, sw)) in j["out"].as_array().unwrap().iter().zip(j["spire"].as_array().unwrap()).enumerate() {
        let op = &st["op"];
        if let Some(w) = op.get("wheel") {
            c.wheel(i(&w[0]), b(&w[1]));
        }
        if let Some(sh) = op.get("shoulder") {
            c.set_shoulder(s(sh));
        }
        if let Some(m) = op.get("sea") {
            c.set_sea_reach(f(m));
        }
        if let Some(r) = op.get("restore") {
            c.restore(r[0].as_bool(), r[1].as_f64());
        }
        c.update(b(&op["ready"]));
        let dt = f(&op["dt"]);
        c.step_shoulder(dt, op["stance"].as_str());
        let e = &op["eye"];
        let cast = i(&e["cast"]);
        let wall = wall_cast(f(&e["wall"]));
        let sphere = |o: [f64; 3], r: f64, d: [f64; 3], m: f64| wall(o, d, m + r).map(|h| (h - r).max(0.0));
        let o = c.eye(&mwc::MwEyeIn {
            fp_eye: v3(&e["fpEye"]),
            feet: v3(&e["feet"]),
            yaw: f(&e["yaw"]),
            pitch: f(&e["pitch"]),
            height_scale: f(&e["heightScale"]),
            raycast: (cast == 1 || cast == 3).then_some(&wall as cam::Raycast),
            spherecast: (cast >= 3).then_some(&sphere as mwc::Spherecast),
            pivot_floor: e["pivotFloor"].as_f64(),
        });
        let what = format!("frame {k}");
        same_eye(&o, st, &what);
        assert_eq!(c.mode(), s(&st["mode"]), "{what}");
        assert_eq!(c.queued(), st["queued"].as_bool(), "{what}");
        assert!(same(c.base_distance(), &st["base"]) && same(c.camera_distance(), &st["dist"]), "{what} distances");
        assert_eq!((c.shoulder(), c.shoulder_state()), (s(&st["sh"]), st["shs"].as_str()), "{what} shoulder");
        let fo = c.focal_offset();
        assert!(same(fo[0], &st["fo"][0]) && same(fo[1], &st["fo"][1]), "{what} focal offset {fo:?}");
        assert!(same(c.sea_far(), &st["far"]), "{what} sea far");
        let p = c.state();
        assert_eq!(p.first_person, b(&st["state"]["firstPerson"]), "{what}");
        assert!(same(p.base_distance, &st["state"]["baseDistance"]), "{what}");

        let mut out = o;
        spire.camera_frame(&mut out, k % 30 < 20, mv::spire_eotb_full_m(), dt);
        let kf = k as f64;
        let word = (k % 40 < 25)
            .then(|| mv::ShaftWord { way: (k % 3 != 0).then(|| [kf.sin(), kf.cos()]), still: k % 13 == 0 });
        let pitch = spire.shaft_pitch(word, f(&e["pitch"]), f(&e["yaw"]), dt, o.third_person);
        spire.shaft_look(&mut out, f(&e["yaw"]), pitch);
        assert!(same3(out.eye, &sw["eye"]) && same(out.distance, &sw["distance"]), "{what} spire eye");
        assert!(same(pitch, &sw["pitch"]), "{what} spire pitch");
        let pivot = spire.shaft_pivot((k % 2 == 1).then_some(1.5), 1.2);
        assert!(same(pivot.unwrap_or(f64::NAN), &sw["pivot"]), "{what} pivot");
        match (out.look, &sw["look"]) {
            (None, Value::Null) => {}
            (Some(l), w) => assert!(same3(l, w), "{what} look"),
            _ => panic!("{what} look"),
        }
        assert!(same(spire.shaft_bias(), &sw["bias"]), "{what} bias");
    }
    let mut focal = mwc::FocalOffset::default();
    for (k, w) in j["fo"].as_array().unwrap().iter().enumerate() {
        let kf = k as f64;
        if k % 7 == 0 {
            focal.set_target([kf * 3.0 - 20.0, 15.0 - kf]);
        }
        if k % 11 == 5 {
            focal.set_speed(if k % 2 == 1 { 5.0 } else { 1.0 });
        }
        if k == 20 {
            focal.instant();
        }
        let v = focal.step(1.0 / 30.0 + kf / 1000.0);
        assert!(same(v[0], &w[0]) && same(v[1], &w[1]), "focal {k}");
    }
}
