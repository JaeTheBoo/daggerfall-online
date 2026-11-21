//! The neutral rig matches the JS (conformance/assets/rig.mjs): the body (default, a build, cloth and armour zones),
//! every hair style and race feature, both tails, scales and fur, whole race characters, the palettes, and the
//! animation runtime's context, pose combinator and vertex frames. Without the fixture each test passes empty.
use dfo_mobiles::anims::sample_clip;
use dfo_mobiles::rig::animate::{
    animate_target, combine_pose, create_anim_context, pack_vertices, Limb, Loco, Pose, IDLE, POSE_L, RUN, WALK,
};
use dfo_mobiles::rig::hair::{build_hair, HAIR_BLONDE};
use dfo_mobiles::rig::neutral::{
    build_neutral_body, BodyOpts, Build, Ramps, Zone, ARM_X, NECK_PIVOT_Y, WRIST_JUNCTION_Y,
};
use dfo_mobiles::rig::palettes::palettes;
use dfo_mobiles::rig::race::{build_race_character, race_of_archive, RaceOpts};
use dfo_mobiles::rig::scales::{build_body_fur, build_body_scales};
use dfo_mobiles::rig::tail::build_tail;
use dfo_mobiles::rig::{Face, Group, Rgb};
use serde_json::Value;
use std::sync::OnceLock;

fn fixture() -> Option<&'static Value> {
    static F: OnceLock<Option<Value>> = OnceLock::new();
    F.get_or_init(|| {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/rig.json");
        Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
    })
    .as_ref()
}

const TOL: f64 = 1e-12;

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn rgb(v: &Value) -> Vec<Rgb> {
    v.as_array().unwrap().iter().map(|c| [f(&c[0]), f(&c[1]), f(&c[2])]).collect()
}
fn skin() -> Vec<Rgb> {
    vec![[60., 40., 30.], [90., 64., 48.], [120., 88., 66.], [150., 112., 86.], [180., 138., 110.], [210., 170., 140.]]
}
fn boot() -> Vec<Rgb> {
    vec![[30., 24., 18.], [52., 42., 32.], [76., 62., 48.], [100., 84., 66.]]
}
fn ramps() -> Ramps {
    Ramps::from([("skin".into(), skin()), ("boot".into(), boot())])
}

fn same_face(got: &Face, want: &Value, at: &str) {
    for k in 0..12 {
        assert!((got.p[k] - f(&want[0][k])).abs() <= TOL, "{at} p[{k}] {} vs {}", got.p[k], want[0][k]);
    }
    for k in 0..3 {
        assert!((got.n[k] - f(&want[1][k])).abs() <= TOL, "{at} n[{k}] {} vs {}", got.n[k], want[1][k]);
        assert_eq!(got.c[k], f(&want[2][k]), "{at} c[{k}]");
    }
    assert_eq!(got.g.name(), want[3].as_str().unwrap(), "{at} group");
    if !want[4].is_null() {
        assert!((got.i - f(&want[4])).abs() <= TOL, "{at} intensity");
    }
    assert_eq!(got.mat.as_deref(), want[5].as_str(), "{at} material");
}

fn same_faces(got: &[Face], want: &Value, at: &str) {
    let want = want.as_array().unwrap();
    assert_eq!(got.len(), want.len(), "{at} face count");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        same_face(g, w, &format!("{at} face {i}"));
    }
}

fn group(s: &str) -> Group {
    match s {
        "body" => Group::Body,
        "head" => Group::Head,
        "armL" => Group::ArmL,
        "armR" => Group::ArmR,
        "legL" => Group::LegL,
        _ => Group::LegR,
    }
}

fn zones(v: &Value) -> Vec<Zone> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|z| Zone {
            groups: z["groups"].as_array().unwrap().iter().map(|g| group(g.as_str().unwrap())).collect(),
            y_lo: f(&z["yLo"]),
            y_hi: f(&z["yHi"]),
            th: z["th"].as_f64(),
            leg: z["leg"].as_bool().unwrap_or(false),
            arm: z["arm"].as_bool().unwrap_or(false),
            z_scale: z["zScale"].as_f64(),
            mat: z["mat"].as_str().map(String::from),
            z_lo: z["zLo"].as_f64().unwrap_or(f64::NEG_INFINITY),
            z_hi: z["zHi"].as_f64().unwrap_or(f64::INFINITY),
        })
        .collect()
}

#[test]
fn bodies_match() {
    let Some(fx) = fixture() else { return };
    for b in fx["bodies"].as_array().unwrap() {
        let name = b["name"].as_str().unwrap();
        let mut o = BodyOpts::default();
        if name == "build" {
            let v = &b["build"];
            o.build = Build {
                torso: f(&v["torso"]),
                shoulder: f(&v["shoulder"]),
                arm: f(&v["arm"]),
                hand: f(&v["hand"]),
                neck: f(&v["neck"]),
                skull: f(&v["skull"]),
                jaw: f(&v["jaw"]),
                leg: f(&v["leg"]),
            };
        }
        if name == "zones" {
            o.cloth_zones = zones(&b["clothZones"]);
            o.armor_zones = zones(&b["armorZones"]);
            o.mats.insert("steel".into(), vec![[1., 2., 3.], [4., 5., 6.], [7., 8., 9.]]);
            o.mats.insert("mail".into(), vec![[11., 12., 13.], [14., 15., 16.]]);
            o.cloth = Some(vec![[200., 0., 0.], [220., 0., 0.]]);
        }
        same_faces(&build_neutral_body(&ramps(), &o), &b["faces"], name);
    }
}

#[test]
fn pieces_match() {
    let Some(fx) = fixture() else { return };
    let p = &fx["pieces"];
    let sk = skin();
    for h in p["hair"].as_array().unwrap() {
        let (race, style) = (h["race"].as_str().unwrap(), h["style"].as_str().unwrap());
        let skin_arg = if race == "Human" { None } else { Some(&sk[..]) };
        same_faces(&build_hair(&HAIR_BLONDE, race, skin_arg, style), &h["faces"], &format!("hair {race} {style}"));
    }
    for t in p["tail"].as_array().unwrap() {
        let kind = t["kind"].as_str().unwrap();
        same_faces(&build_tail(&sk, kind), &t["faces"], &format!("tail {kind}"));
    }
    let body = build_neutral_body(&ramps(), &BodyOpts::default());
    same_faces(&build_body_scales(&body, &sk), &p["scales"], "scales");
    for fr in p["fur"].as_array().unwrap() {
        let region = fr["region"].as_str().unwrap();
        same_faces(&build_body_fur(&body, None, None, region), &fr["faces"], &format!("fur {region}"));
    }
}

#[test]
fn races_and_palettes_match() {
    let Some(fx) = fixture() else { return };
    let p = palettes();
    let fp = &fx["palettes"];
    for (i, t) in p.human.iter().enumerate() {
        assert_eq!(t.name, fp["human"][i]["name"].as_str().unwrap());
        assert_eq!(t.ramp, rgb(&fp["human"][i]["ramp"]));
    }
    assert_eq!(p.khajiit[2].belly, rgb(&fp["khajiit"][2]["belly"]));
    assert_eq!(p.argonian.len(), fp["argonian"].as_array().unwrap().len());
    assert_eq!(p.elf.len(), fp["elf"].as_array().unwrap().len());
    for a in fx["races"]["arch"].as_array().unwrap() {
        assert_eq!(race_of_archive(a[0].as_i64().unwrap() as i32), a[1].as_str().unwrap());
    }
    for r in fx["races"]["out"].as_array().unwrap() {
        let race = r["race"].as_str().unwrap();
        let o = RaceOpts {
            tone: r["tone"].as_u64().unwrap() as usize,
            hair_style: r["hairStyle"].as_str().unwrap_or("short").into(),
            hair_tone: r["hairTone"].as_u64().unwrap_or(0) as usize,
        };
        let faces = build_race_character(race, &boot(), &o);
        assert_eq!(faces.len() as u64, r["n"].as_u64().unwrap(), "{race} count");
        let mut sum = 0.0;
        for (i, fc) in faces.iter().enumerate() {
            for (k, v) in fc.p.iter().enumerate() {
                sum += v * (((i * 13 + k) % 7) + 1) as f64;
            }
        }
        assert!((sum - f(&r["sum"])).abs() <= 1e-9, "{race} digest {sum} vs {}", r["sum"]);
        same_face(&faces[faces.len() - 1], &r["last"], &format!("{race} last"));
    }
}

fn limb(v: &Value) -> Option<Limb> {
    if v.is_null() {
        return None;
    }
    let g = |k: &str| v[k].as_f64().unwrap_or(0.0);
    Some(Limb {
        sw: g("sw"),
        bd: g("bd"),
        spread: g("spread"),
        hand_roll: g("handRoll"),
        hand_pitch: g("handPitch"),
        hand_yaw: g("handYaw"),
        roll: g("roll"),
    })
}

fn pose(v: &Value) -> Option<Pose> {
    if v.is_null() {
        return None;
    }
    let g = |k: &str| v[k].as_f64().unwrap_or(0.0);
    Some(Pose {
        lean: g("lean"),
        twist: g("twist"),
        head_pitch: g("headPitch"),
        root_x: g("rootX"),
        root_y: g("rootY"),
        root_z: g("rootZ"),
        gait_arm: g("gaitArm"),
        gait_elbow: g("gaitElbow"),
        run_elbow: g("runElbow"),
        arm_l: limb(&v["armL"]),
        arm_r: limb(&v["armR"]),
        leg_l: limb(&v["legL"]),
        leg_r: limb(&v["legR"]),
    })
}

#[test]
fn animation_matches() {
    let Some(fx) = fixture() else { return };
    let a = &fx["animate"];
    let faces = build_race_character("Khajiit", &boot(), &RaceOpts::default());
    let (base, vgrp) = pack_vertices(&faces);
    let ctx = create_anim_context(&base, &vgrp, ARM_X, WRIST_JUNCTION_Y * 0.9, NECK_PIVOT_Y * 0.9);
    let c = &a["ctx"];
    for (got, k) in [
        (ctx.hip_y, "hipY"),
        (ctx.shoulder_y, "shoulderY"),
        (ctx.ankle_y, "ankleY"),
        (ctx.knee_y, "kneeY"),
        (ctx.elbow_y, "elbowY"),
        (ctx.wrist_y, "wristY"),
        (ctx.neck_y, "neckY"),
        (ctx.arm_root_x[0], "armRootX"),
    ] {
        let w = if k == "armRootX" { f(&c[k][0]) } else { f(&c[k]) };
        assert!((got - w).abs() <= TOL, "ctx {k}: {got} vs {w}");
    }
    assert!((ctx.arm_root_x[1] - f(&c["armRootX"][1])).abs() <= TOL);
    let pose_a = pose(&a["poseA"]).unwrap();
    for cmb in a["combos"].as_array().unwrap() {
        let d: Vec<(&str, f64)> =
            cmb["d"].as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap(), f(&r[1]))).collect();
        let dp = Pose::from_deltas(&d);
        assert_eq!(combine_pose(Some(&pose_a), &dp), pose(&cmb["withBase"]).unwrap());
        assert_eq!(combine_pose(None, &dp), pose(&cmb["noBase"]).unwrap());
    }
    let loco = |n: &str| -> Loco {
        match n {
            "IDLE" => IDLE,
            "WALK" => WALK,
            "RUN" => RUN,
            _ => POSE_L,
        }
    };
    let mut worst = 0.0f64;
    for fr in a["frames"].as_array().unwrap() {
        let mut pos = base.clone();
        let p = pose(&fr["pose"]);
        animate_target(
            &ctx,
            &mut pos,
            &base,
            &vgrp,
            fr["held"].as_bool().unwrap(),
            f(&fr["wt"]),
            &loco(fr["loco"].as_str().unwrap()),
            f(&fr["bob"]),
            p.as_ref(),
            fr["moving"].as_bool().unwrap(),
        );
        let want = fr["pos"].as_array().unwrap();
        let sub: Vec<f32> = pos.chunks(3).step_by(5).flatten().copied().collect();
        assert_eq!(sub.len(), want.len());
        for (g, w) in sub.iter().zip(want) {
            worst = worst.max((*g as f64 - f(w)).abs());
        }
    }
    assert!(worst <= 1e-6, "animate: worst vertex off by {worst}");
    // A clip sampled and combined drives the same path the fixture's poses do.
    let c = dfo_mobiles::anims::clip("ATTACKS_1H", "StrikeDown").unwrap();
    let d = sample_clip(c, 0.3).unwrap();
    assert!(combine_pose(None, &Pose::from_deltas(&d)).arm_l.is_some());
}
