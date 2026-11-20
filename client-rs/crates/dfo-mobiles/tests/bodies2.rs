//! The carry's arms and the body solve match the JS (conformance/assets/bodies2.mjs): src/characters/bodyMotion/carry.js
//! over scripted inputs, and src/characters/bodyMotion/bodyKit.js bodyOf, src/characters/bodyMotion/bodySolve.js and src/characters/bodyMotion/carry.js carryHands posed on retail's vendored
//! skeleton. acos, cos and sin come from the platform (V8 may round one ulp apart) and rotations are f32, so numbers are
//! compared within a tolerance far below what a screen shows. Without the fixture (`node conformance/run-part.mjs
//! bodies2` not run) each test passes empty.
use dfo_mobiles::motion::body_solve::{self as bs, FootReq, GripAsk, HandReq, HipReq, Plan, Turn, WeaponWays};
use dfo_mobiles::motion::carry::{self as ca, CarryClass, ChestFrame, GaitArm, GaitRead, Row, Slide, Steady};
use dfo_mw::nif::{parse_nif, Ref};
use dfo_mw::skin::{build_skeleton, Local, Pose, Skeleton, GRAPH_ROOT};
use serde_json::Value;
use std::cell::RefCell;

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}
fn fixture() -> Option<Value> {
    static F: std::sync::OnceLock<Option<Value>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let p = root().join("client-rs/conformance/fixtures/assets/bodies2.json");
        Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
    })
    .clone()
}
fn retail() -> Skeleton {
    let bytes =
        std::fs::read(root().join("vendor/weapon-sheathing/Data Files/Animations/xbase_anim/xbase_anim_sh.nif"))
            .unwrap();
    build_skeleton(&parse_nif(&bytes).unwrap())
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}
fn ov3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|_| v3(v))
}
fn of(v: &Value) -> Option<f64> {
    v.as_f64()
}
fn m3(v: &Value) -> [f32; 9] {
    std::array::from_fn(|i| f(&v[i]) as f32)
}
fn side(s: &str) -> usize {
    if s == "L" {
        bs::L
    } else {
        bs::R
    }
}
fn cls(v: &Value) -> CarryClass {
    CarryClass::from_name(v.as_str().unwrap()).unwrap()
}
fn shares(v: &Value) -> ca::Shares {
    [f(&v["idle"]), f(&v["walk"]), f(&v["run"]), f(&v["sneak"])]
}
fn gait(v: &Value) -> GaitRead {
    let a = &v["arm"];
    GaitRead {
        mv: f(&v["move"]),
        run: f(&v["run"]),
        sneak: f(&v["sneak"]),
        arm: GaitArm {
            swing: f(&a["swing"]),
            phase: f(&a["phase"]),
            elbow: [f(&a["elbow"][0]), f(&a["elbow"][1])],
            bias: f(&a["bias"]),
            abduct: f(&a["abduct"]),
        },
    }
}
fn ways(v: &Value) -> Option<WeaponWays> {
    (!v.is_null()).then(|| WeaponWays { blade: v3(&v["blade"]), edge: v3(&v["edge"]), flat: v3(&v["flat"]) })
}
fn hand(v: &Value) -> Option<HandReq> {
    (!v.is_null()).then(|| HandReq {
        at: ov3(&v["at"]),
        fingers: ov3(&v["fingers"]),
        palm: ov3(&v["palm"]),
        pole: ov3(&v["pole"]),
        w: of(&v["w"]),
        grip: ov3(&v["grip"]),
        frame: ways(&v["frame"]),
        along: of(&v["along"]),
    })
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= tol * (1.0 + b.abs())
}
fn near_v(a: Option<[f64; 3]>, b: Option<[f64; 3]>, tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => (0..3).all(|i| near(a[i], b[i], tol)),
        _ => false,
    }
}
fn near_o(a: Option<f64>, b: Option<f64>, tol: f64) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => near(a, b, tol),
        _ => false,
    }
}
fn same_hand(a: Option<&HandReq>, b: Option<&HandReq>, tol: f64) -> Result<(), String> {
    match (a, b) {
        (None, None) => Ok(()),
        (Some(a), Some(b)) => {
            let fr = |w: Option<WeaponWays>| w.map(|w| [w.blade, w.edge, w.flat]);
            let ok = near_v(a.at, b.at, tol)
                && near_v(a.fingers, b.fingers, tol)
                && near_v(a.palm, b.palm, tol)
                && near_v(a.pole, b.pole, tol)
                && near_o(a.w, b.w, tol)
                && near_v(a.grip, b.grip, tol)
                && near_o(a.along, b.along, tol)
                && match (fr(a.frame), fr(b.frame)) {
                    (None, None) => true,
                    (Some(x), Some(y)) => (0..3).all(|i| near_v(Some(x[i]), Some(y[i]), tol)),
                    _ => false,
                };
            if ok {
                Ok(())
            } else {
                Err(format!("{a:?}\n  want {b:?}"))
            }
        }
        _ => Err(format!("{a:?}\n  want {b:?}")),
    }
}

#[test]
fn carry_class_and_rows() {
    let Some(fx) = fixture() else { return };
    let c = &fx["carry"];
    for e in c["classOf"].as_array().unwrap() {
        let got = ca::carry_class_of(
            e[0].as_i64().unwrap() as i32,
            e[1].as_bool().unwrap(),
            e[2].as_str().unwrap(),
            e[3].as_bool().unwrap(),
        );
        assert_eq!(got.name(), e[4].as_str().unwrap(), "carryClassOf {e}");
    }
    for g in c["gps"].as_array().unwrap() {
        let _ = gait(g);
    }
    for e in c["rows"].as_array().unwrap() {
        let b = ca::blend_row(cls(&e[0]), side(e[1].as_str().unwrap()), &shares(&e[2]));
        let w = &e[3];
        let r = &b.row;
        let ok = [r.flex, r.abduct, r.elbow, r.twist, r.swing, r.gait_elbow, b.grip]
            .iter()
            .zip(["flex", "abduct", "elbow", "twist", "swing", "gaitElbow", "grip"])
            .all(|(x, k)| near(*x, f(&w[k]), 1e-12))
            && near_v(r.blade, ov3(&w["blade"]), 1e-12)
            && near_v(r.edge, ov3(&w["edge"]), 1e-12)
            && r.fist == w["fist"].as_bool().unwrap()
            && r.mirror == w["mirror"].as_bool().unwrap();
        assert!(ok, "blendRow {} {}: {b:?}\n want {w}", e[0], e[1]);
    }
    for e in c["rides"].as_array().unwrap() {
        let got = ca::stride_ride(cls(&e[0]), &shares(&e[1]), f(&e[2]));
        assert!(near(got, f(&e[3]), 1e-12), "strideRide {e}");
    }
}

#[test]
fn carry_geometry() {
    let Some(fx) = fixture() else { return };
    let c = &fx["carry"];
    for e in c["arms"].as_array().unwrap() {
        let fr = ChestFrame { right: v3(&e[2]["right"]), fwd: v3(&e[2]["fwd"]), up: v3(&e[2]["up"]) };
        let row = Row {
            flex: f(&e[5]["flex"]),
            abduct: f(&e[5]["abduct"]),
            elbow: f(&e[5]["elbow"]),
            twist: f(&e[5]["twist"]),
            ..Row::default()
        };
        let a = ca::arm_by_angles(side(e[0].as_str().unwrap()), v3(&e[1]), &fr, f(&e[3]), f(&e[4]), &row);
        let w = &e[6];
        for (got, k) in [
            (a.wrist, "wrist"),
            (a.elbow, "elbow"),
            (a.upper, "upper"),
            (a.fore, "fore"),
            (a.hinge, "hinge"),
            (a.pole, "pole"),
        ] {
            assert!(near_v(Some(got), Some(v3(&w[k])), 1e-6), "armByAngles {k}: {got:?} want {}", w[k]);
        }
    }
    for e in c["pushes"].as_array().unwrap() {
        let got = ca::trunk_push(v3(&e[0]), v3(&e[1]), v3(&e[2]), v3(&e[3]), f(&e[4]));
        assert!(near(got, f(&e[5]), 1e-9), "trunkPush {e}: {got}");
    }
    for e in c["turns"].as_array().unwrap() {
        let h = hand(&e[0]).unwrap();
        same_hand(Some(&ca::turn_about(&h, v3(&e[1]), &m3(&e[2]))), hand(&e[5]).as_ref(), 1e-9).expect("turnAbout");
        same_hand(Some(&ca::mirror_request(&h, v3(&e[3]), v3(&e[4]))), hand(&e[6]).as_ref(), 1e-12)
            .expect("mirrorRequest");
    }
    for e in c["hafs"].as_array().unwrap() {
        let h = hand(&e[0]).unwrap();
        let w = WeaponWays { blade: v3(&e[2]["blade"]), edge: v3(&e[2]["edge"]), flat: v3(&e[2]["flat"]) };
        let slide = (!e[5].is_null()).then(|| Slide {
            shoulder: v3(&e[5]["shoulder"]),
            reach: f(&e[5]["reach"]),
            range: [f(&e[5]["range"][0]), f(&e[5]["range"][1])],
        });
        let got = ca::haf_hand(&h, v3(&e[1]), &w, f(&e[3]), f(&e[4]), slide.as_ref());
        same_hand(Some(&got), hand(&e[6]).as_ref(), 1e-9).expect("hafHand");
    }
    for e in c["blends"].as_array().unwrap() {
        let (a, b) = (hand(&e[0]), hand(&e[1]));
        let got = ca::blend_hand(a.as_ref(), b.as_ref(), f(&e[2]));
        same_hand(got.as_ref(), hand(&e[3]).as_ref(), 1e-6).expect("blendHand");
    }
}

fn pose_of(v: &Value) -> Pose {
    let mut p = Pose::new();
    for e in v.as_array().unwrap() {
        p.insert(
            e["ref"].as_i64().unwrap() as Ref,
            Local { rotation: m3(&e["rotation"]), translation: v3(&e["translation"]), scale: f(&e["scale"]) },
        );
    }
    p
}

#[test]
fn body_measured() {
    let Some(fx) = fixture() else { return };
    let sk = retail();
    let b = bs::body_of(&sk, GRAPH_ROOT).expect("retail is a biped");
    let w = &fx["solve"]["body"];
    for (got, k) in [
        (b.leg, "leg"),
        (b.arm, "arm"),
        (b.hip_width, "hipWidth"),
        (b.shoulder_width, "shoulderWidth"),
        (b.ankle, "ankle"),
    ] {
        assert!(near(got, f(&w[k]), 1e-12), "{k}: {got} want {}", w[k]);
    }
    for i in 0..2 {
        assert!(near(b.legs[i], f(&w["legs"][i]), 1e-12) && near(b.arms[i], f(&w["arms"][i]), 1e-12));
        assert!(near(b.ankle_rest[i], f(&w["ankleRest"][i]), 1e-12), "ankleRest {i}");
    }
    assert_eq!(b.hip_bone as i64, w["hipBone"].as_i64().unwrap());
    assert_eq!(b.chest as i64, w["chest"].as_i64().unwrap());
    assert_eq!(
        b.trunk.iter().map(|&r| r as i64).collect::<Vec<_>>(),
        w["trunk"].as_array().unwrap().iter().map(|v| v.as_i64().unwrap()).collect::<Vec<_>>()
    );
    assert_eq!(b.hip_fix, m3(&w["hipFix"]));
    assert_eq!(b.chest_fix, m3(&w["chestFix"]));
    assert!(near_v(Some(b.rest_hip), Some(v3(&w["restHip"])), 1e-12));
    assert!(near_v(Some(b.rest_chest_up), Some(v3(&w["restChestUp"])), 1e-12));
    assert_eq!(b.wb.map(|r| r as i64), w["wb"].as_i64());
    assert_eq!(b.wb_l.map(|r| r as i64), w["wbL"].as_i64());
    let order: Vec<i64> = w["restRot"].as_array().unwrap().iter().map(|e| e[0].as_i64().unwrap()).collect();
    assert_eq!(b.rest_rot_order.iter().map(|&r| r as i64).collect::<Vec<_>>(), order);
    for e in w["restRot"].as_array().unwrap() {
        assert_eq!(b.rest_rot[&(e[0].as_i64().unwrap() as Ref)], m3(&e[1]));
    }
}

fn turn(v: &Value) -> Option<Turn> {
    (!v.is_null()).then(|| Turn { yaw: f(&v["yaw"]), roll: f(&v["roll"]), pitch: f(&v["pitch"]) })
}
fn foot(v: &Value) -> Option<FootReq> {
    (!v.is_null()).then(|| FootReq {
        at: ov3(&v["at"]),
        toe: ov3(&v["toe"]),
        up: ov3(&v["up"]),
        w: of(&v["w"]),
        stance: v["stance"].as_bool(),
    })
}

#[test]
fn solve_and_carry_on_retail() {
    let Some(fx) = fixture() else { return };
    let sk = retail();
    let body = bs::body_of(&sk, GRAPH_ROOT).unwrap();
    let mut worst = (0f64, 0f64);
    for (i, c) in fx["solve"]["cases"].as_array().unwrap().iter().enumerate() {
        let p = &c["plan"];
        let class = cls(&c["cls"]);
        let gp = gait(&c["gp"]);
        let arm_w = [f(&c["armW"]["L"]), f(&c["armW"]["R"])];
        let steady =
            (!c["steady"].is_null()).then(|| Steady { turn: m3(&c["steady"]["turn"]), ride: f(&c["steady"]["ride"]) });
        let hands = RefCell::new(None);
        let arms = |ctx: &bs::ArmCtx| {
            let h = ca::carry_hands(class, &gp, ctx, arm_w, None, steady.as_ref());
            *hands.borrow_mut() = Some(h);
            Some(h.hands)
        };
        let plan = Plan {
            w: f(&p["w"]),
            hip: (!p["hip"].is_null()).then(|| HipReq { at: ov3(&p["hip"]["at"]), turn: turn(&p["hip"]).unwrap() }),
            chest: turn(&p["chest"]),
            head: turn(&p["head"]),
            feet: (!p["feet"].is_null()).then(|| [foot(&p["feet"]["L"]), foot(&p["feet"]["R"])]),
            arm_w: [of(&p["armW"]["L"]), of(&p["armW"]["R"])],
            arms: Some(&arms),
        };
        let mut pose = pose_of(&c["start"]);
        let rep = bs::solve_body(&sk, &mut pose, GRAPH_ROOT, &plan).expect("posed");
        // the pose: the same bones written, each within the tolerance
        let want = pose_of(&c["pose"]);
        assert_eq!(pose.len(), want.len(), "case {i}: the same bones are written");
        for (r, w) in &want {
            let g = &pose[r];
            for k in 0..9 {
                let d = (g.rotation[k] as f64 - w.rotation[k] as f64).abs();
                worst.1 = worst.1.max(d);
                assert!(d < 1e-5, "case {i} bone {r} rotation[{k}]: {} want {}", g.rotation[k], w.rotation[k]);
            }
            for k in 0..3 {
                let d = (g.translation[k] - w.translation[k]).abs();
                worst.0 = worst.0.max(d);
                assert!(d < 1e-3, "case {i} bone {r} translation[{k}]");
            }
        }
        let r = &c["report"];
        assert!(near_v(rep.hip, ov3(&r["hip"]), 1e-6), "case {i} hip");
        for s in 0..2 {
            let wr = of(&r["reach"][s]);
            assert!(
                match (rep.reach[s], wr) {
                    (Some(a), Some(b)) => (a - b).abs() < 1e-3,
                    (a, b) => a.is_none() && b.is_none(),
                },
                "case {i} reach {s}: {:?} want {wr:?}",
                rep.reach[s]
            );
            assert!(near_v(rep.feet[s], ov3(&r["feet"][s]), 1e-6), "case {i} foot {s}");
        }
        let h = hands.borrow().expect("the arms were asked");
        let wh = &c["hands"];
        for (s, k) in [(bs::L, "L"), (bs::R, "R")] {
            same_hand(h.hands[s].as_ref(), hand(&wh[k]).as_ref(), 1e-6)
                .unwrap_or_else(|e| panic!("case {i} hand {k}: {e}"));
        }
        if !wh["grip"].is_null() {
            for s in 0..2 {
                assert!(near_v(h.grip[s], ov3(&wh["grip"][s]), 1e-6), "case {i} grip {s}");
            }
        }
        let wf = bs::weapon_frame(&rep.mats, body.wb).unwrap();
        let ww = &c["weapon"];
        assert!(
            near_v(Some(wf.0), ov3(&ww["grip"]), 1e-6) && near_v(Some(wf.1.blade), ov3(&ww["blade"]), 1e-6),
            "case {i} weapon"
        );
        for (ask, want) in [(&c["gripRIn"], &c["gripR"]), (&c["gripWIn"], &c["gripW"])] {
            let a = GripAsk {
                grip: ov3(&ask["grip"]),
                wrist: ov3(&ask["wrist"]),
                blade: v3(&ask["blade"]),
                edge: v3(&ask["edge"]),
                pole: ov3(&ask["pole"]),
                w: of(&ask["w"]),
            };
            let got = bs::grip_request(&rep.mats, &body, bs::R, body.wb, &a);
            same_hand(got.as_ref(), hand(want).as_ref(), 1e-6).unwrap_or_else(|e| panic!("case {i} gripRequest: {e}"));
        }
    }
    eprintln!("worst gaps: translation {} rotation {}", worst.0, worst.1);
}

// ---- the people's lanes ---------------------------------------------------------------------------------------------

use dfo_mobiles::creature_bodies::{CreatureMatch, CreatureMatches};
use dfo_mobiles::npc_bodies::{npc_shown, FrameBudget, NpcActor};
use dfo_mobiles::people_bodies as pb;
use dfo_mobiles::resident_walker::{ResidentWalker, StillLook, Stir};
use dfo_mobiles::roster_bodies as rb;

fn opt_i(v: &Value) -> Option<i32> {
    v.as_i64().map(|x| x as i32)
}

#[test]
fn creature_looks() {
    let Some(fx) = fixture() else { return };
    let c = &fx["creatures"];
    let none = CreatureMatches::default();
    for e in c["looks"].as_array().unwrap() {
        let got = none.creature_look(e[0].as_u64().unwrap() as u32, e[1].as_bool(), e[2].as_u64().map(|a| a as u32));
        let w = &e[3];
        match got {
            None => assert!(w.is_null(), "creatureLook {e}"),
            Some(l) => {
                let ids: Vec<&str> = w["creature"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
                assert_eq!(l.creature, ids, "{e}");
                assert_eq!(l.veil, !w["veil"].is_null(), "{e}");
                assert_eq!(l.flies, w["flies"].as_bool().unwrap_or(false), "{e}");
            }
        }
    }
    let mut reg = CreatureMatches::default();
    for e in c["regs"].as_array().unwrap() {
        let rows = e[0]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let m = &r[1];
                let ids = m["creature"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect());
                (
                    r[0].as_u64().unwrap() as u32,
                    CreatureMatch {
                        creature: ids.unwrap_or_default(),
                        miss: m["miss"].as_str().map(str::to_string),
                        veil: false,
                        flies: m["flies"].as_bool().unwrap_or(false),
                    },
                )
            })
            .collect();
        assert_eq!(reg.register(rows).err().as_deref(), e[1].as_str(), "{e}");
    }
    for e in c["after"].as_array().unwrap() {
        let got = reg.creature_look(e[0].as_u64().unwrap() as u32, None, None);
        assert_eq!(
            got.map(|l| l.creature.join(",")),
            e[1]["creature"].as_array().map(|a| a.iter().map(|v| v.as_str().unwrap()).collect::<Vec<_>>().join(",")),
            "{e}"
        );
    }
}

fn faction(v: &Value) -> Option<pb::FactionRow> {
    (!v.is_null()).then(|| pb::FactionRow {
        ty: opt_i(&v["type"]),
        sgroup: opt_i(&v["sgroup"]),
        ggroup: opt_i(&v["ggroup"]),
        race: of(&v["race"]),
        region: of(&v["region"]),
    })
}
fn look_eq(got: Option<&pb::DressAsk>, w: &Value) -> bool {
    match got {
        None => w.is_null(),
        Some(d) => {
            d.race == w["race"].as_str().unwrap()
                && d.gender == w["gender"].as_str().unwrap()
                && d.face_index as u64 == w["faceIndex"].as_u64().unwrap()
        }
    }
}

#[test]
fn people_looks() {
    let Some(fx) = fixture() else { return };
    let p = &fx["people"];
    for e in p["wardrobes"].as_array().unwrap() {
        assert_eq!(pb::wardrobe_of(faction(&e[0]).as_ref()), e[1].as_str().unwrap(), "wardrobeOf {e}");
    }
    for e in p["persons"].as_array().unwrap() {
        let d = &e[0];
        let data = pb::PersonData {
            child: e[1].as_bool().unwrap(),
            quest_person: d["questPerson"].as_bool().unwrap(),
            npc_flat: e[2].as_bool().unwrap(),
            female: d["gender"].as_i64() == Some(1),
            name_seed: d["nameSeed"].as_i64().unwrap() as i32,
            hash: d["hash"].as_i64().unwrap() as i32,
            race: d["race"].as_i64().unwrap(),
        };
        let got = pb::person_look(Some(&data), faction(&e[3]).as_ref(), None);
        assert!(look_eq(got.as_ref(), &e[4]), "personLook {e}: {got:?}");
    }
    for e in p["roles"].as_array().unwrap() {
        assert_eq!(pb::figure_role(e[0].as_str().unwrap()), e[1].as_str().unwrap(), "figureRole {e}");
    }
    for e in p["figures"].as_array().unwrap() {
        let flat = if e[4].as_str() == Some("unread") {
            None
        } else {
            Some((!e[4].is_null()).then(|| (e[4]["gender"].as_str().unwrap(), e[4]["caption"].as_str().unwrap())))
        };
        let child = false;
        let ask = pb::FigureAsk {
            archive: e[0].as_i64().unwrap(),
            record: e[1].as_i64().unwrap(),
            child,
            piece_id: e[2].as_str().unwrap(),
            flat,
        };
        let got = pb::figure_look(&ask, None, e[3].as_str());
        let want = &e[5];
        match &got {
            pb::FigureLook::Dress(d) => assert!(look_eq(Some(d), want), "figureLook {e}: {got:?}"),
            _ => assert!(want.is_null(), "figureLook {e}: {got:?}"),
        }
    }
    for e in p["turns"].as_array().unwrap() {
        let got = pb::person_turn(of(&e[0]), v3(&e[1]), v3(&e[2]), f(&e[3]));
        assert!(near(got, f(&e[4]), 1e-12), "personActor turn {e}: {got}");
    }
    // past the Bay: a regional faction's person is the place's own people, an Individual keeps theirs
    let court = pb::FactionRow { ty: Some(14), race: Some(-1.0), ..Default::default() };
    let own = pb::FactionRow { ty: Some(4), ..Default::default() };
    let kin = pb::FactionRow { ty: Some(2), race: Some(3.0), region: Some(-1.0), ..Default::default() };
    assert_eq!(pb::standing_race(1, Some(&court), Some("Imperial")).as_deref(), Some("Imperial"));
    assert_eq!(pb::standing_race(1, Some(&own), Some("Imperial")).as_deref(), Some("Breton"));
    assert_eq!(pb::standing_race(1, Some(&kin), Some("Imperial")).as_deref(), Some("Breton"));
    assert_eq!(pb::standing_race(0, None, Some("Imperial")), None);
}

#[test]
fn roster_actor_and_resident_looks() {
    let Some(fx) = fixture() else { return };
    let r = &fx["roster"];
    let mut a = rb::RosterActor::default();
    let key = |v: &Value| match v {
        Value::Number(n) => Some(rb::Key::Num(n.as_f64().unwrap())),
        Value::String(s) => Some(rb::Key::Text(s.clone())),
        _ => None,
    };
    for e in r["frames"].as_array().unwrap() {
        let o = &e[0];
        a.update(rb::RosterFrame {
            yaw: f(&o["yaw"]),
            moving: o["moving"].as_bool().unwrap(),
            running: o["running"].as_bool().unwrap(),
            swing_key: key(&o["swingKey"]),
            hit_key: key(&o["hitKey"]),
            dead: f(&o["dead"]),
            scale: f(&o["scale"]),
            drawn: o["drawn"].as_bool().unwrap(),
        });
        let w = &e[1];
        assert!(near(a.yaw, f(&w["yaw"]), 0.0), "{e}");
        assert_eq!(
            (a.moving, a.running, a.drawn, a.swings as u64, a.strike as u64, a.hits as u64, a.dead as i64),
            (
                w["moving"].as_bool().unwrap(),
                w["running"].as_bool().unwrap(),
                w["drawn"].as_bool().unwrap(),
                w["swings"].as_u64().unwrap(),
                w["strike"].as_u64().unwrap(),
                w["hits"].as_u64().unwrap(),
                w["dead"].as_i64().unwrap()
            ),
            "rosterActor {e}"
        );
        assert_eq!(a.scale, f(&w["scale"]));
    }
    for e in r["looks"].as_array().unwrap() {
        let s = &e[0];
        let res = rb::Resident {
            id: s["id"].as_str().unwrap().into(),
            cls: None,
            female: s["sex"] == "female",
            race: s["race"].as_str().map(str::to_string),
            job: s["job"].as_str().unwrap().into(),
            archive: s["archive"].as_u64().unwrap() as u16,
            civvies: s["civvies"].as_u64().map(|x| x as u16),
            face: s["face"].as_u64().unwrap() as u32,
            gender: s["gender"].as_u64().unwrap() as u32,
        };
        let w = &e[1];
        match rb::resident_look(&res, true, None, false) {
            rb::ResidentLook::Still { race, gender, face_index, .. } => {
                assert_eq!(
                    (race.as_str(), gender, face_index as u64),
                    (w["race"].as_str().unwrap(), w["gender"].as_str().unwrap(), w["faceIndex"].as_u64().unwrap()),
                    "{e}"
                );
            }
            rb::ResidentLook::Folk { race, .. } => {
                assert!(w["faceIndex"].is_null() || rb::still_wardrobe(&res.job).is_none(), "{e}");
                assert_eq!(race, w["race"].as_str().unwrap_or("Breton"));
            }
            other => panic!("{other:?}"),
        }
    }
    assert!(rb::resident_walker_look(&rb::Resident::default(), Some("beggar"), true, None, false).is_none());
}

#[test]
fn npc_frame_budget_and_pose() {
    let Some(fx) = fixture() else { return };
    let b = &fx["budget"];
    let lane = |v: &Value| (v.as_str().unwrap().as_bytes()[0] - b'a') as u64;
    let mut fb = FrameBudget::new();
    for e in b["steps"].as_array().unwrap() {
        match e[0].as_str().unwrap() {
            "report" => fb.report(lane(&e[1]), &e[2].as_array().unwrap().iter().map(f).collect::<Vec<_>>()),
            "drop" => fb.drop_lane(lane(&e[1])),
            _ => {
                let cut = fb.cut(e[1].as_u64().unwrap() as usize);
                assert_eq!(cut, e[2].as_f64().unwrap_or(f64::INFINITY), "cut {e}");
                let skins: Vec<u64> = (0..4).map(|l| fb.skins(l, 8) as u64).collect();
                let want: Vec<u64> = e[3].as_array().unwrap().iter().map(|v| v.as_u64().unwrap()).collect();
                assert_eq!(skins, want, "skins {e}");
                assert_eq!(fb.lanes() as u64, e[4].as_u64().unwrap(), "lanes {e}");
            }
        }
    }
    for e in b["shown"].as_array().unwrap() {
        let a = &e[0];
        let got = npc_shown(&NpcActor {
            feet: v3(&a["feet"]),
            yaw: f(&a["yaw"]),
            moving: a["moving"].as_bool().unwrap(),
            running: a["running"].as_bool().unwrap(),
            drawn: a["drawn"].as_bool().unwrap(),
            swings: f(&a["swings"]),
            strike: f(&a["strike"]),
            casts: f(&a["casts"]),
            cast_range: f(&a["castRange"]),
            hits: f(&a["hits"]),
            dead: f(&a["dead"]),
            wolf: a["look"]["wolf"].as_bool().unwrap(),
        });
        let w = &e[1];
        let ints = [got.mv, got.wd, got.an, got.as_, got.cn, got.cr, got.ht, got.dd, got.wb];
        let keys = ["mv", "wd", "an", "as", "cn", "cr", "ht", "dd", "wb"];
        for (g, k) in ints.iter().zip(keys) {
            assert_eq!(*g as i64, w[k].as_i64().unwrap(), "npcShown {k} {e}");
        }
        assert_eq!([got.x, got.y, got.z, got.yaw], [f(&w["x"]), f(&w["y"]), f(&w["z"]), f(&w["yaw"])], "{e}");
    }
}

#[test]
fn resident_walker_frames() {
    let Some(fx) = fixture() else { return };
    let counts = |rec: u16, _archive: u16| -> i64 {
        match rec {
            0..=4 => 7,
            5 => 3,
            15 => 5,
            _ => 0,
        }
    };
    for run in fx["walkers"].as_array().unwrap() {
        let mut p = ResidentWalker::new(
            run["archive"].as_u64().unwrap() as u16,
            run["guard"].as_bool().unwrap(),
            run["nth"].as_u64().unwrap() as u32,
        );
        let feet = v3(&run["pos"]);
        for (i, s) in run["steps"].as_array().unwrap().iter().enumerate() {
            let ev = &s[0];
            if let Some(x) = ev["seed"].as_u64() {
                p.talk_seed = Some(x as u32);
            }
            if let Some(x) = ev["moving"].as_bool() {
                p.moving = x;
            }
            if let Some(x) = ev["yaw"].as_f64() {
                p.yaw = x;
            }
            if let Some(x) = ev["attending"].as_bool() {
                p.attending = x;
            }
            if let Some(st) = ev.get("still") {
                match st.as_array() {
                    Some(a) => p.still(
                        Some(StillLook {
                            archive: a[0].as_u64().unwrap() as u16,
                            record: a[1].as_u64().unwrap() as u16,
                            frame_count: a[2].as_i64().unwrap(),
                        }),
                        a[3].as_str(),
                    ),
                    None => p.still(None, None),
                }
            }
            if let Some(x) = ev["pace"].as_f64() {
                p.pace = x;
            }
            let o = p.update(f(&s[2]), feet, v3(&s[1]), s[3].as_bool().unwrap(), &counts);
            let stir = match p.stir {
                None => Value::Null,
                Some(Stir::Glance) => "glance".into(),
                Some(Stir::Shift) => "shift".into(),
            };
            assert_eq!(
                (o.record as u64, o.frame as u64, o.flip),
                (s[4].as_u64().unwrap(), s[5].as_u64().unwrap(), s[6].as_bool().unwrap()),
                "walker {} step {i}",
                run["archive"]
            );
            assert_eq!(stir, s[7], "walker {} step {i} stir", run["archive"]);
            assert!(near(p.shown_yaw(), f(&s[8]), 0.0), "walker step {i} shownYaw");
        }
    }
}
