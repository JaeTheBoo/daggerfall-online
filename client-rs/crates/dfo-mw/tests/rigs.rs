//! The climb's IK and the second hand's mirror match the JS (conformance/assets/heldrigs.mjs): src/combat/climbRig.js
//! and src/combat/twoHands/mirrorRig.js posed on retail's vendored skeleton from the same start poses and requests.
//! The rigs take acos, tan and pow from the platform, which V8 may round one ulp apart, so poses are compared within a
//! tolerance far below what a screen shows (a thousandth of a unit, a millionth of a rotation entry).
//! Without the fixture (`node conformance/run-part.mjs heldrigs` not run) each test passes empty.
use dfo_mw::affine::Affine;
use dfo_mw::climb_rig as cr;
use dfo_mw::mirror_rig as mr;
use dfo_mw::nif::{parse_nif, Nif, Ref};
use dfo_mw::skin::{build_skeleton, skeleton_space_matrices, Local, Pose, Skeleton, GRAPH_ROOT};
use serde_json::Value;
use std::collections::HashMap;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn fixture() -> Option<Value> {
    let p = root().join("client-rs/conformance/fixtures/assets/heldrigs.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}
fn retail() -> (Nif, Skeleton) {
    let bytes =
        std::fs::read(root().join("vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif"))
            .unwrap();
    let nif = parse_nif(&bytes).unwrap();
    let sk = build_skeleton(&nif);
    (nif, sk)
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [f(&a[0]), f(&a[1]), f(&a[2])])
}
fn opt(v: &Value) -> Option<f64> {
    v.as_f64()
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

/// The largest gaps between two poses over every bone either holds: (translation and scale, rotation).
fn gap(sk: &Skeleton, a: &Pose, want: &Value) -> (f64, f64) {
    let b = pose_of(want);
    assert_eq!(a.len(), b.len(), "the same bones are written");
    let (mut dt, mut dr) = (0f64, 0f64);
    for n in &sk.nodes {
        let (Some(p), Some(q)) = (a.get(&n.node), b.get(&n.node)) else {
            assert_eq!(a.contains_key(&n.node), b.contains_key(&n.node), "bone {}", n.name);
            continue;
        };
        for i in 0..3 {
            dt = dt.max((p.translation[i] - q.translation[i]).abs());
        }
        dt = dt.max((p.scale - q.scale).abs());
        for i in 0..9 {
            dr = dr.max((p.rotation[i] as f64 - q.rotation[i] as f64).abs());
        }
    }
    (dt, dr)
}

fn limb(v: &Value) -> Option<cr::Limb> {
    if v.is_null() {
        return None;
    }
    Some(cr::Limb {
        at: v3(&v["at"]),
        ray: if v["ray"].is_object() {
            Some(cr::Ray { from: v3(&v["ray"]["from"]).unwrap(), dir: v3(&v["ray"]["dir"]).unwrap() })
        } else {
            None
        },
        fingers: v3(&v["fingers"]),
        palm: v3(&v["palm"]),
        toe: v3(&v["toe"]),
        pole: v3(&v["pole"]),
        w: opt(&v["w"]),
        curl: opt(&v["curl"]),
        shrug: opt(&v["shrug"]),
        hang: opt(&v["hang"]),
        release_at_reach: v["releaseAtReach"].as_bool().unwrap_or(false),
        reach_at: v3(&v["reachAt"]),
    })
}
fn pair(v: &Value, a: &str, b: &str) -> Option<(f64, f64)> {
    v.is_object().then(|| (opt(&v[a]).unwrap_or(0.0), opt(&v[b]).unwrap_or(0.0)))
}
fn climb_req(v: &Value) -> cr::ClimbReq {
    cr::ClimbReq {
        w: opt(&v["w"]).unwrap_or(0.0),
        offset: v3(&v["offset"]),
        fit: v["fit"].is_object().then(|| (opt(&v["fit"]["up"]), opt(&v["fit"]["down"]))),
        swing: pair(&v["swing"], "pitch", "roll"),
        lean: pair(&v["lean"], "pitch", "roll"),
        hands: [limb(&v["hands"]["L"]), limb(&v["hands"]["R"])],
        feet: [limb(&v["feet"]["L"]), limb(&v["feet"]["R"])],
        look: v["look"]["at"].is_array().then(|| (v3(&v["look"]["at"]).unwrap(), opt(&v["look"]["w"]))),
    }
}
fn close(a: f64, b: &Value, tol: f64, what: &str) {
    assert!((a - f(b)).abs() <= tol * (1.0 + a.abs()), "{what}: {a} against {b}");
}
fn close3(a: Option<[f64; 3]>, b: &Value, what: &str) {
    match a {
        None => assert!(b.is_null(), "{what}: none against {b}"),
        Some(a) => (0..3).for_each(|i| close(a[i], &b[i], 1e-9, what)),
    }
}

#[test]
fn the_climb_poses_the_skeleton_as_the_js() {
    let Some(fx) = fixture() else { return };
    let (_, sk) = retail();
    let bones = cr::climb_bones(&sk);
    assert_eq!(bones.sides[0].fingers.len(), 2, "two fingers and a thumb on each hand");
    assert!(bones.sides[1].thumb.as_ref().is_some_and(|t| t.len() == 2));
    let (mut wt, mut wr) = (0f64, 0f64);
    for c in fx["climb"]["cases"].as_array().unwrap() {
        let mut pose = pose_of(&c["start"]);
        let mats = skeleton_space_matrices(&sk, &pose, GRAPH_ROOT);
        let res = cr::apply_climb_rig(&sk, &mut pose, mats, &bones, &climb_req(&c["req"]));
        match res {
            None => assert!(c["res"].is_null()),
            Some(o) => {
                close(o.fit, &c["res"]["fit"], 1e-6, "fit");
                for (s, k) in ["L", "R"].iter().enumerate() {
                    match o.reach[s] {
                        None => assert!(c["res"]["reach"][k].is_null()),
                        Some(r) => assert!((r - f(&c["res"]["reach"][k])).abs() < 1e-3, "reach {k}: {r}"),
                    }
                }
            }
        }
        let (dt, dr) = gap(&sk, &pose, &c["pose"]);
        wt = wt.max(dt);
        wr = wr.max(dr);
    }
    println!("climb: worst translation gap {wt:e}, rotation gap {wr:e}");
    assert!(wt < 1e-3 && wr < 1e-5, "climb poses off the JS: {wt:e} {wr:e}");
}

#[test]
fn the_climb_requests_map_into_the_rigs_as_the_js() {
    let Some(fx) = fixture() else { return };
    let m = &fx["climb"]["maps"];
    let wq = &m["wq"];
    let world = cr::WorldReq {
        w: f(&wq["w"]),
        offset: v3(&wq["offset"]),
        fit: Some((opt(&wq["fit"]["up"]), opt(&wq["fit"]["down"]))),
        swing: pair(&wq["swing"], "pitch", "roll"),
        lean: pair(&wq["lean"], "pitch", "roll"),
        hands: [limb(&wq["hands"]["L"]), limb(&wq["hands"]["R"])],
        feet: [limb(&wq["feet"]["L"]), limb(&wq["feet"]["R"])],
        look: Some((v3(&wq["look"]["at"]).unwrap(), opt(&wq["look"]["w"]))),
    };
    let same_limb = |a: &Option<cr::Limb>, b: &Value, what: &str| match a {
        None => assert!(b.is_null(), "{what}"),
        Some(a) => {
            close3(a.at, &b["at"], what);
            close3(a.fingers, &b["fingers"], what);
            close3(a.palm, &b["palm"], what);
            close3(a.pole, &b["pole"], what);
            if b["ray"].is_object() {
                close3(Some(a.ray.unwrap().dir), &b["ray"]["dir"], what);
                close3(Some(a.ray.unwrap().from), &b["ray"]["from"], what);
            }
            close3(a.reach_at, &b["reachAt"], what);
            close(a.w.unwrap(), &b["w"], 1e-12, what);
        }
    };
    for t in m["third"].as_array().unwrap() {
        let out = cr::climb_request_to_rig(&world, [1.0, 0.0, 2.5], f(&t["yaw"]), 70.4, 1.05, 0.97).unwrap();
        let o = &t["out"];
        close3(out.offset, &o["offset"], "offset");
        close(out.fit.unwrap().0.unwrap(), &o["fit"]["up"], 1e-12, "fit up");
        close(out.fit.unwrap().1.unwrap(), &o["fit"]["down"], 1e-12, "fit down");
        close3(Some(out.look.unwrap().0), &o["look"]["at"], "look");
        for (s, k) in ["L", "R"].iter().enumerate() {
            same_limb(&out.hands[s], &o["hands"][k], "hand");
            same_limb(&out.feet[s], &o["feet"][k], "foot");
        }
    }
    for t in m["first"].as_array().unwrap() {
        let o = &t["o"];
        let lens = cr::FirstPersonLens {
            eye: v3(&o["eye"]).unwrap(),
            yaw: f(&o["yaw"]),
            pitch: f(&o["pitch"]),
            fov: f(&o["fov"]),
            lens_fov: f(&o["lensFov"]),
            lens_pitch: f(&o["lensPitch"]),
            rig_eye: v3(&o["rigEye"]).unwrap(),
            units_per_metre: f(&o["unitsPerMetre"]),
        };
        let out = cr::climb_request_to_first_person(&world, &lens);
        match out {
            None => assert!(t["out"].is_null()),
            Some(out) => {
                for (s, k) in ["L", "R"].iter().enumerate() {
                    same_limb(&out.hands[s], &t["out"]["hands"][k], "fp hand");
                }
            }
        }
    }
}

fn binds_of(v: &Value) -> Vec<HashMap<Ref, Affine>> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|m| {
            m.as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    let a = e["a"].as_array().unwrap();
                    let mut aa = [0f32; 9];
                    for i in 0..9 {
                        aa[i] = f(&a[i]) as f32;
                    }
                    (e["ref"].as_i64().unwrap() as Ref, Affine { a: aa, t: v3(&e["t"]).unwrap() })
                })
                .collect()
        })
        .collect()
}

#[test]
fn the_mirror_poses_the_second_hand_as_the_js() {
    let Some(fx) = fixture() else { return };
    let (nif, sk) = retail();
    let m = &fx["mirror"];
    for n in m["names"].as_array().unwrap() {
        assert_eq!(mr::counterpart_name(n[0].as_str().unwrap()), n[1].as_str().unwrap());
    }
    let plan = mr::MirrorPlan::build(&sk, GRAPH_ROOT);
    assert!(plan.is_some());
    let binds = mr::mirror_bind_sources(Some(&nif), &[]);
    let want = binds_of(&m["binds"]);
    assert_eq!(binds.len(), want.len());
    for (a, b) in binds.iter().zip(&want) {
        assert_eq!(a.len(), b.len());
        for (r, x) in a {
            assert_eq!(x.a, b[r].a, "bind {r}");
            (0..3).for_each(|i| assert!((x.t[i] - b[r].t[i]).abs() < 1e-9));
        }
    }
    let (mut wt, mut wr) = (0f64, 0f64);
    let mut keep = |dt: f64, dr: f64| {
        wt = wt.max(dt);
        wr = wr.max(dr);
    };
    for c in m["cases"].as_array().unwrap() {
        let mut pose = pose_of(&c["start"]);
        let other = pose_of(&c["other"]);
        let r = &c["req"];
        let limb_req = |k: &str| {
            let l = &r["limbs"][k];
            l.is_object().then(|| mr::LimbReq {
                pose: (l["pose"] == "other").then_some(&other),
                side: match l["side"].as_str() {
                    Some("L") => Some(0),
                    Some("R") => Some(1),
                    _ => None,
                },
                mirror: l["mirror"].as_bool().unwrap_or(false),
            })
        };
        let req = mr::MirrorReq {
            full: r["full"].as_bool().unwrap_or(false),
            limbs: [limb_req("L"), limb_req("R")],
            plane: r["plane"].is_object().then(|| mr::Plane {
                eye: r["plane"]["ref"].as_i64().unwrap() as Ref,
                dx: opt(&r["plane"]["dx"]).unwrap_or(0.0),
                binds: if r["plane"]["binds"].is_string() { &binds } else { &[] },
            }),
            dip: [opt(&r["dip"]["L"]).unwrap_or(0.0), opt(&r["dip"]["R"]).unwrap_or(0.0)],
            spread: opt(&r["spread"]).unwrap_or(0.0),
            carry: None,
        };
        let wrote = mr::apply_mirror_rig(&sk, plan.as_ref(), &mut pose, GRAPH_ROOT, Some(req));
        let name = c["name"].as_str().unwrap();
        match &wrote {
            None => assert!(c["wrote"].is_null(), "{name}"),
            Some(w) => {
                let want: Vec<Ref> =
                    c["wrote"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap() as Ref).collect();
                assert_eq!(w, &want, "{name}");
            }
        }
        let (dt, dr) = gap(&sk, &pose, &c["pose"]);
        assert!(dt < 1e-3 && dr < 1e-5, "{name}: {dt:e} {dr:e}");
        keep(dt, dr);
    }
    // the carry over frames
    let start = pose_of(&m["carryStart"]);
    let mut st = mr::CarryState::default();
    for s in m["carry"].as_array().unwrap() {
        let mut pose = start.clone();
        let r = &s["req"];
        let req = mr::MirrorReq {
            full: r["full"].as_bool().unwrap_or(false),
            dip: [opt(&r["dip"]["L"]).unwrap_or(0.0), opt(&r["dip"]["R"]).unwrap_or(0.0)],
            carry: Some(mr::Carry { key: s["key"].as_str().unwrap().into(), dt: 0.05, tau: 0.06, state: &mut st }),
            ..Default::default()
        };
        let wrote = mr::apply_mirror_rig(&sk, plan.as_ref(), &mut pose, GRAPH_ROOT, Some(req));
        assert_eq!(wrote.is_none(), s["wrote"].is_null(), "carry {}", s["key"]);
        if let Some(k) = s["k"].as_f64() {
            assert!((st.k - k).abs() < 1e-12, "carry weight {} against {k}", st.k);
        }
        let (dt, dr) = gap(&sk, &pose, &s["pose"]);
        keep(dt, dr);
    }
    println!("mirror: worst translation gap {wt:e}, rotation gap {wr:e}");
    assert!(wt < 1e-3 && wr < 1e-5, "mirror off the JS: {wt:e} {wr:e}");

    let side =
        mr::striking_side(&sk, plan.as_ref(), GRAPH_ROOT, &pose_of(&m["striking"]["a"]), &pose_of(&m["striking"]["b"]));
    assert_eq!(side.map(|s| ["L", "R"][s]), m["striking"]["side"].as_str());
    for (got, want) in [
        (mr::off_weapon_bone(&sk, GRAPH_ROOT, Some(&nif)), &m["addon"]),
        (mr::off_weapon_bone(&sk, GRAPH_ROOT, None), &m["addonRest"]),
    ] {
        let got = got.expect("retail's skeleton has no Weapon Bone Left");
        assert_eq!(got.parent_name, want["parent"].as_str().unwrap());
        assert_eq!(got.name, want["name"].as_str().unwrap());
        let w = pose_of(&Value::Array(vec![want.clone()]))[&-1];
        (0..3).for_each(|i| assert!((got.local.translation[i] - w.translation[i]).abs() < 1e-9, "addon translation"));
        assert!((got.local.scale - w.scale).abs() < 1e-12, "addon scale");
        assert_eq!(got.local.rotation, pose_of(&Value::Array(vec![want.clone()]))[&-1].rotation);
    }
}
