//! Fork B's display ports held to the JS (conformance/renderb.fixture.mjs writes fixtures/renderb/).

use dfo_render::armory_pose::*;
use serde_json::Value;

fn fixture(name: &str) -> Value {
    let p = format!("{}/../../conformance/fixtures/renderb/{name}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e} (run node conformance/run-all.mjs)"));
    serde_json::from_str(&text).unwrap()
}

fn opt(v: &Value) -> Option<f64> {
    v.as_f64()
}

fn paint(f: &Value) -> (Vec<u32>, usize, usize) {
    let (w, h) = (f["w"].as_u64().unwrap() as usize, f["h"].as_u64().unwrap() as usize);
    let mut px = vec![0u32; w * h];
    for r in f["rects"].as_array().unwrap() {
        let r: Vec<u64> = r.as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
        for row in r[2]..=r[3] {
            for x in r[0]..=r[1] {
                px[row as usize * w + x as usize] = r[4] as u32;
            }
        }
    }
    (px, w, h)
}

fn read_of(v: &Value) -> MarkRead {
    MarkRead { top: opt(&v["top"]), head: opt(&v["head"]), chest: opt(&v["chest"]), pelvis: opt(&v["pelvis"]) }
}

fn check_pose(p: &Pose, want: &Value, what: &str) {
    for (i, v) in want["pts"].as_array().unwrap().iter().enumerate() {
        assert_eq!(p.pts[i], v.as_f64().unwrap() as f32, "{what} pts[{i}]");
    }
    for (i, v) in want["dx"].as_array().unwrap().iter().enumerate() {
        assert_eq!(p.dx[i], v.as_f64().unwrap() as f32, "{what} dx[{i}]");
    }
    assert_eq!(p.card, want["card"].as_bool().unwrap(), "{what} card");
    assert_eq!(p.limbs == Limbs::Upper, want["limbs"] == "upper", "{what} limbs");
    assert_eq!(p.sunk, want["sunk"].as_bool().unwrap(), "{what} sunk");
    assert_eq!(p.scale, want["scale"].as_f64().unwrap(), "{what} scale");
    assert_eq!(p.arms_turned, want["armsTurned"].as_bool().unwrap(), "{what} armsTurned");
    assert_eq!(p.back, want["back"].as_f64().unwrap(), "{what} back");
    assert_eq!(p.arm, want["arm"].as_f64().unwrap(), "{what} arm");
    assert_eq!(p.hock, want["hock"].as_bool().unwrap(), "{what} hock");
    let band = |b: &Option<PoseBand>, v: &Value| match b {
        None => assert!(v.is_null(), "{what} band"),
        Some(b) => assert_eq!([b.y, b.dx, b.w], ["y", "dx", "w"].map(|k| v[k].as_f64().unwrap()), "{what} band"),
    };
    match &p.bands {
        None => assert!(want["bands"].is_null(), "{what} bands"),
        Some([l, r]) => {
            band(l, &want["bands"]["L"]);
            band(r, &want["bands"]["R"]);
        }
    }
    match &p.flank {
        None => assert!(want["flank"].is_null(), "{what} flank"),
        Some(f) => assert_eq!([f.y, f.lo, f.hi], ["y", "lo", "hi"].map(|k| want["flank"][k].as_f64().unwrap())),
    }
    match &p.chest_span {
        None => assert!(want["chestSpan"].is_null(), "{what} chestSpan"),
        Some(s) => {
            assert_eq!(s.to_vec(), vec![want["chestSpan"][0].as_f64().unwrap(), want["chestSpan"][1].as_f64().unwrap()])
        }
    }
}

#[test]
fn sprite_marks_and_figure_poses_match_js() {
    let fx = fixture("armory_pose.json");
    let figs = fx["figures"].as_array().unwrap();
    for c in fx["cases"].as_array().unwrap() {
        let (px, w, h) = paint(&figs[c["fig"].as_u64().unwrap() as usize]);
        let (arms, art) = (c["arms"].as_bool().unwrap(), c["art"].as_f64().unwrap());
        let what = format!("fig {} arms {arms} art {art}", c["fig"]);
        let m = sprite_marks(&px, w, h, arms, art).expect("marks");
        let want = &c["marks"];
        assert_eq!(m.own, read_of(want), "{what} own");
        assert_eq!(m.beast, read_of(&want["beast"]), "{what} beast");
        assert_eq!(m.chest_half, opt(&want["chestHalf"]), "{what} chestHalf");
        assert_eq!(m.art, want["art"].as_f64().unwrap());
        match (&m.arms, &want["arms"]) {
            (None, Value::Null) => {}
            (Some(a), v) => {
                for (k, s) in ["L", "R"].iter().enumerate() {
                    let wa = &v[s];
                    assert_eq!(
                        [a[k].sh, a[k].el, a[k].wa],
                        ["sh", "el", "wa"].map(|n| wa[n].as_f64().unwrap()),
                        "{what} arm {s}"
                    );
                    match a[k].band {
                        None => assert!(wa["band"].is_null(), "{what} band {s}"),
                        Some(b) => assert_eq!(
                            [b.row, b.c, b.wd],
                            ["row", "c", "wd"].map(|n| wa["band"][n].as_f64().unwrap()),
                            "{what} band {s}"
                        ),
                    }
                }
            }
            (None, v) => panic!("{what}: arms missing, JS {v}"),
        }
        match (&m.legs, &want["legs"]) {
            (None, Value::Null) => {}
            (Some((k, a)), v) => {
                let two = |x: &Value| [x[0].as_f64().unwrap(), x[1].as_f64().unwrap()];
                assert_eq!((*k, *a), (two(&v["knee"]), two(&v["ankle"])), "{what} legs");
            }
            (None, v) => panic!("{what}: legs missing, JS {v}"),
        }
        match (&m.flank, &want["flank"]) {
            (None, Value::Null) => {}
            (Some(f), v) => assert_eq!([f.row, f.lo, f.hi], ["row", "lo", "hi"].map(|n| v[n].as_f64().unwrap())),
            (None, v) => panic!("{what}: flank missing, JS {v}"),
        }
        for p in c["poses"].as_array().unwrap() {
            let fig = Figure {
                base: 0.1,
                mpp: 0.017,
                beast: p["beast"].as_bool().unwrap(),
                marks: Some(m.clone()),
                shift: opt(&p["shift"]),
            };
            let mut pose = Pose::default();
            assert!(pose_from_figure(&fig, &mut pose));
            check_pose(&pose, &p["pose"], &format!("{what} beast {} shift {}", p["beast"], p["shift"]));
        }
    }
}

#[test]
fn rig_and_rest_poses_match_js() {
    let fx = fixture("armory_pose.json");
    for (n, r) in fx["rigs"].as_array().unwrap().iter().enumerate() {
        let bones: Vec<Option<[f64; 3]>> = r["bones"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b.as_array().map(|b| [0, 1, 2].map(|k| b[k].as_f64().unwrap())))
            .collect();
        let mut pose = Pose::default();
        let ok = pose_from_bones(&bones.try_into().unwrap(), &mut pose, r["beast"].as_bool().unwrap());
        assert_eq!(ok, r["ok"].as_bool().unwrap(), "rig {n}");
        check_pose(&pose, &r["pose"], &format!("rig {n}"));
    }
    for r in fx["rests"].as_array().unwrap() {
        let mut pose = Pose::default();
        pose_at_rest(&mut pose, opt(&r["crouch"]).unwrap_or(f64::NAN), r["mounted"].as_bool().unwrap());
        check_pose(&pose, &r["pose"], "rest");
        let w = pose_world(&pose, "waR", [10.0, 2.0, -4.0], 0.6, Some([0.8, 0.0, 0.6]));
        assert_eq!(w.to_vec(), r["waR"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<_>>());
    }
}

#[test]
fn far_landmarks_match_js() {
    use dfo_render::far_landmarks::*;
    let fx = fixture("far_landmarks.json");
    let nums = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
    let b = [
        landmark_box(LandmarkBox { x: 100.0, z: 200.0, w: 30.0, d: 12.0, y: 40.5, h: 22.0, color: LANDMARK_GREY }),
        landmark_box(LandmarkBox { x: 400.25, z: 600.0, w: 8.0, d: 8.0, y: 10.0, h: 90.0, color: [10, 20, 30] }),
    ];
    for (got, want) in b.iter().zip(fx["boxes"].as_array().unwrap()) {
        assert_eq!(got.positions, nums(&want["positions"]).iter().map(|&v| v as f32).collect::<Vec<_>>());
        assert_eq!(got.indices.clone().unwrap(), nums(&want["indices"]).iter().map(|&v| v as u32).collect::<Vec<_>>());
        assert_eq!(got.colors.clone().unwrap(), nums(&want["colors"]).iter().map(|&v| v as u8).collect::<Vec<_>>());
    }
    let positions = [b[0].positions.clone(), b[1].positions.clone()].concat();
    let indices: Vec<u32> = b[0]
        .indices
        .clone()
        .unwrap()
        .into_iter()
        .chain(b[1].indices.clone().unwrap().into_iter().map(|i| i + 8))
        .collect();
    let mut mesh =
        LandmarkMesh::new(3, 7, LandmarkInput { positions, indices: Some(indices), normals: None, colors: None }, None);
    assert_eq!(mesh.key, "3,7");
    assert_eq!(mesh.normals, nums(&fx["normals"]).iter().map(|&v| v as f32).collect::<Vec<_>>());
    assert_eq!(mesh.colors[..3], LANDMARK_GREY);
    for o in fx["orders"].as_array().unwrap() {
        let cur = nums(&o["cur"]);
        assert!(mesh.reorder(cur[0] as i32, cur[1] as i32));
        assert_eq!(mesh.order, nums(&o["order"]).iter().map(|&v| v as u32).collect::<Vec<_>>(), "from {cur:?}");
    }
    assert!(!mesh.reorder(-2, 30), "the same pixel keeps its order");
    assert_eq!(landmark_distance(3.0, 7.0, -1.5, 2.25), fx["dist"].as_f64().unwrap());
}

#[test]
fn moons_off_the_mods_state_match_js() {
    use dfo_render::dynamic_skies::{DynamicSkies, SkyAssets, SkyFrame, SkySettings};
    use dfo_render::dynamic_skies_bridge::{dynamic_moon_state, MoonView};
    let fx = fixture("dynskies_bridge.json");
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../vendor/dynamic-skies");
    let assets = SkyAssets::from_dir(&dir).unwrap();
    let mut a = fx["seed"].as_u64().unwrap() as u32;
    let rng = Box::new(move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = a;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        (t ^ (t >> 14)) as f64 / 4294967296.0
    });
    let mut sky = DynamicSkies::new(&assets, SkySettings::default(), rng, fx["base"].as_f64()).unwrap();
    let nums = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
    let moon_eq = |m: &MoonView, w: &Value, what: &str| {
        // the moon's place is made with sin and cos (dynamic_skies' own port, held to 1e-12 there too)
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12;
        assert!(m.dir.iter().zip(nums(&w["dir"])).all(|(a, b)| near(*a, b)), "{what} dir {:?} {}", m.dir, w["dir"]);
        assert!(near(m.vis, w["vis"].as_f64().unwrap()), "{what} vis {} {}", m.vis, w["vis"]);
        assert_eq!(f64::from(m.phase), w["phase"].as_f64().unwrap(), "{what} phase");
        assert_eq!(m.color.to_vec(), nums(&w["color"]), "{what} color");
    };
    for (i, f) in fx["frames"].as_array().unwrap().iter().enumerate() {
        let j = &f["frame"];
        let tick = sky.tick(&SkyFrame {
            minute_of_day: j["minuteOfDay"].as_f64().unwrap(),
            classic_minutes: j["classicMinutes"].as_f64().unwrap(),
            weather: j["weather"].as_str().unwrap(),
            seconds: j["seconds"].as_f64().unwrap(),
            dt: j["dt"].as_f64().unwrap(),
            weather_scale: j["weatherScale"].as_f64().unwrap(),
            player_pos: None,
        });
        let w = &f["moons"];
        let night = w["night"].as_bool().unwrap();
        let daylight = w["daylight"].as_f64().unwrap();
        let m = dynamic_moon_state(&sky, Some(tick.sun_dir), night, daylight, f["cover"].as_f64().unwrap());
        assert_eq!((m.night, m.daylight), (night, daylight));
        moon_eq(&m.masser, &w["masser"], &format!("frame {i} masser"));
        moon_eq(&m.secunda, &w["secunda"], &format!("frame {i} secunda"));
    }
}
