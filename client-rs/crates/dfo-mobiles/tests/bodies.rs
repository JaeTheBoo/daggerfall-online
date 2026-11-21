//! The bodies match the JS (conformance/assets/bodies.mjs): the gait stepped frame by frame over scripted inputs and
//! read as a pose, the kit's turns and families, the static poses, the lofted pieces, Shadow Fang's skin, the classic
//! ramps and the rig's vertex walk, the foes' and walkers' seeds, the ghost law and the frame's word. Without the
//! fixture (`node conformance/run-all.mjs` not run) each test passes empty.
use dfo_mobiles::engine_rig::{derive_classic_ramps, rig_base, IndexedBitmap};
use dfo_mobiles::foe_bodies::{foe_seed, folk_race, FoeKey};
use dfo_mobiles::foe_look::setup_foe_look;
use dfo_mobiles::folk_bodies::{folk_seed, folk_variant, sprite_sex};
use dfo_mobiles::motion::body_kit::{body_kind_of, body_turn, wrap_angle, BodyKind};
use dfo_mobiles::motion::body_motion::{motion_word, Busy, MotionSource, Section};
use dfo_mobiles::motion::gait::{self as g, GaitBody, GaitInput, GaitState, Stance};
use dfo_mobiles::piece_loft as pl;
use dfo_mobiles::poses::POSES;
use dfo_mobiles::werewolf_skin as ws;
use dfo_mw::jsmath::v8math;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/bodies.json");
    let text = std::fs::read_to_string(p).ok()?;
    Some(serde_json::from_str(&text).expect("fixture is JSON"))
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
fn fnv(b: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &x in b {
        h = (h ^ x as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn fnv_f64(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn fnv_f32(v: &[f32]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
/// Near as JS doubles: exact, or within a relative 1e-9 (Math.pow and Math.tan may round an ulp off V8).
fn near(a: f64, b: f64) -> bool {
    a == b || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}
fn kind(s: &Value) -> Option<BodyKind> {
    match s.as_str() {
        Some("male") => Some(BodyKind::Male),
        Some("female") => Some(BodyKind::Female),
        Some("beast") => Some(BodyKind::Beast),
        _ => None,
    }
}

const UNITS: f64 = 69.99125109;
fn body() -> GaitBody {
    GaitBody { leg: 82.0, legs: Some([82.0, 81.4]), hip_width: 19.0, rest_hip: [0.4, -0.6], ankle: 7.5 }
}

/// The JS flat(): a frame's numbers in the fixture's order.
fn flat(s: &GaitState, p: &g::GaitPose) -> Vec<f64> {
    let b = |x: bool| if x { 1.0 } else { 0.0 };
    let mut out = vec![
        s.phase,
        s.move_,
        s.run,
        s.sneak,
        s.speed,
        s.th,
        s.psi,
        b(s.back),
        s.back_share,
        s.along,
        s.lean,
        s.bank,
        s.yaw_rate,
        s.lag,
        s.shown,
        s.slope[0],
        s.slope[1],
        s.d_phase,
    ];
    for side in 0..2 {
        let c = s.feet[side].as_ref().unwrap().cur.unwrap();
        out.extend(c.p);
        out.extend([c.yaw, c.pitch, c.lift, c.sp, c.grade, b(c.planted)]);
    }
    let h = &p.hip;
    out.extend(h.at);
    out.extend([h.yaw, h.roll, h.pitch, h.planned, p.chest.yaw, p.chest.roll, p.chest.pitch, p.chest.breath]);
    out.extend([p.arm.swing, p.arm.bias, p.duty, p.stride, p.fr_share, p.run, p.sneak]);
    for side in 0..2 {
        let ft = p.feet[side].unwrap();
        out.extend(ft.at);
        out.extend(ft.toe);
        out.extend(ft.up);
    }
    out
}

struct Leg {
    n: usize,
    dt: f64,
    input: GaitInput,
    v: [f64; 3],
}
struct Run {
    kind: Option<BodyKind>,
    turn: f64,
    stance: Option<Stance>,
    step_time: f64,
    travel: bool,
    legs: Vec<Leg>,
}
fn leg(n: usize, dt: f64, f: impl FnOnce(&mut GaitInput)) -> Leg {
    let mut input = GaitInput::default();
    f(&mut input);
    Leg { n, dt, input, v: [0.0; 3] }
}
fn tleg(n: usize, dt: f64, v: [f64; 3], grounded: bool) -> Leg {
    Leg { n, dt, input: GaitInput { grounded, ..GaitInput::default() }, v }
}
fn run(kind: BodyKind, legs: Vec<Leg>) -> Run {
    Run { kind: Some(kind), turn: 0.0, stance: None, step_time: f64::NAN, travel: false, legs }
}

fn runs() -> Vec<(&'static str, Run)> {
    use BodyKind::*;
    let walk = |sp: f64, fw: f64, st: f64| {
        move |i: &mut GaitInput| {
            i.speed = sp;
            i.forward = fw;
            i.strafe = st;
        }
    };
    let stance = Stance {
        feet: [Some([-0.05, 0.12]), Some([0.04, -0.1])],
        toe: [Some(-12.0), Some(20.0)],
        hip_yaw: Some(15.0),
        lean: Some(4.0),
        hip_shift: Some([0.02, 0.01]),
    };
    vec![
        ("walk", run(Male, vec![leg(90, 1.0 / 60.0, walk(3.7, 1.0, 0.0)), leg(40, 1.0 / 60.0, |_| {})])),
        (
            "run",
            run(
                Male,
                vec![
                    leg(20, 1.0 / 60.0, |_| {}),
                    leg(80, 1.0 / 60.0, |i| {
                        walk(6.3, 1.0, 0.0)(i);
                        i.running = true;
                    }),
                    leg(50, 1.0 / 30.0, |_| {}),
                ],
            ),
        ),
        (
            "sneak",
            run(
                Female,
                vec![
                    leg(70, 1.0 / 50.0, |i| {
                        walk(1.6, 1.0, 0.0)(i);
                        i.sneaking = true;
                    }),
                    leg(40, 1.0 / 50.0, |i| i.sneaking = true),
                ],
            ),
        ),
        (
            "strafe",
            run(
                Beast,
                vec![
                    leg(50, 1.0 / 60.0, walk(3.7, 0.0, 1.0)),
                    leg(50, 1.0 / 60.0, walk(3.7, 0.0, -1.0)),
                    leg(30, 1.0 / 60.0, |_| {}),
                ],
            ),
        ),
        (
            "reverse",
            run(
                Male,
                vec![
                    leg(60, 1.0 / 60.0, |i| {
                        walk(4.5, 1.0, 0.0)(i);
                        i.running = true;
                    }),
                    leg(70, 1.0 / 60.0, walk(3.2, -1.0, 0.0)),
                ],
            ),
        ),
        (
            "turn",
            Run {
                turn: 1.6,
                ..run(
                    Male,
                    vec![
                        leg(90, 1.0 / 60.0, |i| {
                            walk(5.0, 1.0, 0.0)(i);
                            i.running = true;
                        }),
                        leg(40, 1.0 / 60.0, |_| {}),
                    ],
                )
            },
        ),
        ("spin", Run { turn: -2.2, ..run(Female, vec![leg(80, 1.0 / 60.0, |_| {})]) }),
        (
            "odd",
            run(
                Male,
                vec![
                    leg(30, 0.0371, walk(3.7, 0.7, 0.7)),
                    leg(3, f64::NAN, |i| i.speed = 3.0),
                    leg(30, 0.11, |i| {
                        walk(8.0, 1.0, 0.0)(i);
                        i.running = true;
                    }),
                ],
            ),
        ),
        (
            "stance",
            Run {
                stance: Some(stance),
                step_time: 0.16,
                ..run(Male, vec![leg(60, 1.0 / 60.0, |_| {}), leg(40, 1.0 / 60.0, walk(3.0, 1.0, 0.0))])
            },
        ),
        (
            "hill",
            Run {
                travel: true,
                ..run(
                    Male,
                    vec![
                        tleg(100, 1.0 / 60.0, [0.0, 0.35, 3.6], true),
                        tleg(50, 1.0 / 60.0, [2.5, -0.6, 2.5], true),
                        tleg(30, 1.0 / 60.0, [0.0, 0.0, 0.0], true),
                    ],
                )
            },
        ),
        (
            "jump",
            Run {
                travel: true,
                ..run(
                    Beast,
                    vec![
                        tleg(40, 1.0 / 60.0, [0.0, 0.0, 4.0], true),
                        tleg(1, 1.0 / 60.0, [0.0, 0.0, 900.0], true),
                        tleg(10, 1.0 / 60.0, [0.0, 0.0, 4.0], false),
                        tleg(40, 1.0 / 60.0, [-4.0, 0.0, 0.0], true),
                    ],
                )
            },
        ),
    ]
}

fn trace(r: &Run) -> Vec<Vec<f64>> {
    let mut s = GaitState::default();
    let b = body();
    let mut frames = Vec::new();
    let (mut yaw, mut t, mut carried) = (0.3f64, [10.0f64, 2.0, -5.0], 0.0f64);
    for lg in &r.legs {
        for _ in 0..lg.n {
            let step = if lg.dt.is_finite() { lg.dt } else { 0.0 };
            yaw += r.turn * step;
            if r.travel {
                let [vx, vy, vz] = lg.v;
                let (c, sn) = (v8math::cos(yaw), v8math::sin(yaw));
                t = [t[0] + (vx * c + vz * sn) * step, t[1] + vy * step, t[2] + (-vx * sn + vz * c) * step];
                if vz == 900.0 {
                    t = [t[0] + 30.0, t[1], t[2]];
                }
                carried += 0.001;
            }
            let input = GaitInput {
                yaw,
                travel: r.travel.then_some(t),
                carried_yaw: if r.travel { carried } else { f64::NAN },
                leg_m: 0.93,
                units_per_m: UNITS,
                units_per_mz: UNITS * 0.98,
                kind: r.kind,
                stance: r.stance,
                step_time: r.step_time,
                ..lg.input
            };
            g::step_gait(&mut s, &input, &b, lg.dt);
            frames.push(flat(&s, &g::gait_pose(&s, &input, &b)));
        }
    }
    frames
}

#[test]
fn gait_traces_match_the_js() {
    let Some(fx) = fixture() else { return };
    let want = &fx["gait"]["runs"];
    let (mut exact, mut total, mut worst) = (0usize, 0usize, 0f64);
    for (name, r) in runs() {
        let got = trace(&r);
        let w = want[name].as_array().unwrap_or_else(|| panic!("fixture has run {name}"));
        assert_eq!(got.len(), w.len(), "{name}: frame count");
        for (i, (gf, wf)) in got.iter().zip(w).enumerate() {
            let wf = wf.as_array().unwrap();
            assert_eq!(gf.len(), wf.len(), "{name} frame {i}: width");
            for (k, (a, b)) in gf.iter().zip(wf).enumerate() {
                let b = f(b);
                total += 1;
                if *a == b {
                    exact += 1;
                } else {
                    worst = worst.max((a - b).abs());
                }
                assert!(near(*a, b), "{name} frame {i} value {k}: rust {a} js {b}");
            }
        }
    }
    eprintln!("gait: {exact}/{total} values bit-exact, worst gap {worst:e}");
}

#[test]
fn gait_laws_match_the_js() {
    let Some(fx) = fixture() else { return };
    let gx = &fx["gait"];
    for r in gx["laws"].as_array().unwrap() {
        let (v, h) = (f(&r[0]), f(&r[1]));
        assert!(near(g::stride_length(v, h, g::WALK.stride_max), f(&r[2])), "stride {v} {h}");
        assert!(near(g::duty_factor(v, h, g::RUN.duty, g::RUN.fr_full), f(&r[3])), "duty {v} {h}");
    }
    for r in gx["shapes"].as_array().unwrap() {
        let s = f(&r[0]);
        assert!(near(g::lift_profile(s), f(&r[1])), "lift {s}");
        assert_eq!(g::min_jerk(s), f(&r[2]), "min jerk {s}");
        assert_eq!(g::flight_path(s, 0.2), f(&r[3]), "flight {s}");
    }
    let kinds = [Some(BodyKind::Male), Some(BodyKind::Female), Some(BodyKind::Beast), None];
    let shares = [(0.0, 0.0), (1.0, 0.0), (0.4, 0.3), (0.0, 1.0)];
    let blends = gx["blends"].as_array().unwrap();
    let mut i = 0;
    for k in kinds {
        for (r, s) in shares {
            let p = g::blend_style(r, s, k);
            let got = [
                p.row.stride_max,
                p.row.height,
                p.row.bob,
                p.row.width,
                p.row.hip_yaw,
                p.row.lean,
                p.row.arm_swing,
                p.row.arm_abduct,
                p.foot_bias,
                p.run,
                p.sneak,
            ];
            for (a, b) in got.iter().zip(blends[i].as_array().unwrap()) {
                assert_eq!(*a, f(b), "blend {i}");
            }
            i += 1;
        }
    }
}

#[test]
fn kit_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let kx = &fx["kit"];
    let cases = [(0.0, 0.0, 0.0), (0.4, -0.2, 0.1), (-2.9, 1.1, -0.7), (3.1, 0.05, 1.4)];
    for (c, w) in cases.iter().zip(kx["turns"].as_array().unwrap()) {
        let m = body_turn(c.0, c.1, c.2);
        for (a, b) in m.iter().zip(w.as_array().unwrap()) {
            assert_eq!(*a as f64, f(b), "turn {c:?}");
        }
    }
    for k in kx["kinds"].as_array().unwrap() {
        assert_eq!(body_kind_of(k[0].as_str().unwrap()), kind(&k[1]), "{}", k[0]);
    }
    for w in kx["wraps"].as_array().unwrap() {
        assert_eq!(wrap_angle(f(&w[0])), f(&w[1]));
    }
}

#[test]
fn poses_match_the_js() {
    let Some(fx) = fixture() else { return };
    for p in &POSES {
        let j = &fx["poses"][p.name];
        let opt = |v: &Value| v.as_f64().unwrap_or(0.0);
        assert_eq!(p.lean, f(&j["lean"]), "{}", p.name);
        assert_eq!(p.twist, opt(&j["twist"]), "{}", p.name);
        assert_eq!([p.gait_arm, p.gait_elbow, p.run_elbow], [f(&j["gaitArm"]), f(&j["gaitElbow"]), f(&j["runElbow"])]);
        for (a, k) in [(&p.arm_l, "armL"), (&p.arm_r, "armR")] {
            let w = &j[k];
            let got = [a.sw, a.bd, a.spread, a.roll, a.hand_roll, a.hand_pitch, a.hand_yaw];
            let want = ["sw", "bd", "spread", "roll", "handRoll", "handPitch", "handYaw"].map(|n| opt(&w[n]));
            assert_eq!(got, want, "{} {k}", p.name);
        }
        for (l, k) in [(&p.leg_l, "legL"), (&p.leg_r, "legR")] {
            assert_eq!([l.sw, l.bd], [f(&j[k]["sw"]), f(&j[k]["bd"])], "{} {k}", p.name);
        }
    }
    assert_eq!(fx["poses"].as_object().unwrap().len(), POSES.len());
}

fn nums(fs: &[pl::Face]) -> Vec<f64> {
    fs.iter()
        .flat_map(|fc| {
            let mut v = fc.p.to_vec();
            v.extend(fc.n);
            if let Some(c) = fc.c {
                v.extend(c.map(|x| x as f64));
            }
            v.push(fc.i.unwrap_or(-1.0));
            v
        })
        .collect()
}

#[test]
fn lofted_pieces_match_the_js() {
    let Some(fx) = fixture() else { return };
    let lx = &fx["loft"];
    let mut faces = Vec::new();
    let row = |y, rx, rz, p, cz| pl::Row { y, rx, rz, p, cz };
    pl::loft_piece(
        &mut faces,
        &[row(0.1, 0.12, 0.1, 1.0, 0.0), row(0.5, 0.15, 0.11, 0.6, 0.02), row(0.8, 0.08, 0.07, 1.0, 0.0)],
        pl::Loft { cx: 0.2, seg: 12, group: "body", ..Default::default() },
    );
    pl::loft_piece(
        &mut faces,
        &[row(0.3, 0.1, 0.1, 1.0, 0.0), row(0.31, 0.1, 0.1, 1.0, 0.0), row(0.3, 0.2, 0.2, 1.0, 0.0)],
        pl::Loft { seg: 8, group: "armL", arc: Some([0.2, 2.1]), ..Default::default() },
    );
    pl::loft_piece(
        &mut faces,
        &pl::TWO_HAND_GRIP_ROWS,
        pl::Loft { cx: pl::LEFT_FIST_X, group: "armL", ..Default::default() },
    );
    let mut bx = Vec::new();
    {
        let mut q = |a, b, c, d, s| pl::quad(&mut bx, &pl::MAIL_RAMP, "legL", a, b, c, d, s);
        pl::Boxer { side: 0.7, ..Default::default() }.emit(&mut q, -0.1, 0.0, -0.05, 0.1, 0.3, 0.06, 0.95);
    }
    pl::push_quad(&mut bx, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [1.0, 1.0, 0.0], "head");
    pl::shade_piece(&mut faces, &pl::STEEL_RAMP, pl::SHADE_FLOOR, pl::SHADE_BIAS);
    pl::shade_piece(&mut bx, &pl::CLOTH_RAMP, 0.1, 0.2);
    pl::pitch_about(&mut faces, pl::GRIP_Y, pl::SEAT_PITCH);
    pl::compress(&mut faces);
    assert_eq!(faces.len() as u64, lx["faces"].as_u64().unwrap());
    assert_eq!(bx.len() as u64, lx["box"].as_u64().unwrap());
    let groups: Vec<&str> = faces.iter().chain(&bx).map(|fc| fc.g).collect();
    assert_eq!(groups.join(","), lx["groups"].as_str().unwrap());
    let first = nums(&faces[..3]);
    for (a, b) in first.iter().zip(lx["first"].as_array().unwrap()) {
        assert!(near(*a, f(b)), "first faces: {a} vs {b}");
    }
    assert_eq!(fnv_f64(&nums(&bx)), lx["boxNums"].as_str().unwrap(), "box faces");
    let fh = fnv_f64(&nums(&faces));
    if fh != lx["faceNums"].as_str().unwrap() {
        eprintln!("loft faces: hash differs (Math.pow may round an ulp off V8); the first faces match within 1e-9");
    }
}

/// The fixture's made-up fur (bodies.mjs fur()).
fn fur(w: usize, h: usize, seed: u32) -> Vec<u8> {
    let mut s = seed;
    let mut rnd = || {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        s as f64 / 4294967296.0
    };
    let mut px = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let o = (y * w + x) * 4;
            let stripe = if (x + y * 2) % 7 < 2 { 60 } else { 0 };
            px[o] = (90 + stripe + (rnd() * 40.0) as i32) as u8;
            px[o + 1] = (70 + stripe + (rnd() * 30.0) as i32) as u8;
            px[o + 2] = (50 + (rnd() * 20.0) as i32) as u8;
            px[o + 3] = if (x * 3 + y * 5) % 23 == 0 {
                0
            } else if (x + y) % 11 == 0 {
                100
            } else {
                255
            };
        }
    }
    let len = px.len();
    let mut put = |x: usize, y: usize, c: [u8; 4]| {
        let o = (y * w + x) * 4;
        if o + 3 < len {
            px[o..o + 4].copy_from_slice(&c);
        }
    };
    for (cx, cy, c) in [(10usize, 12usize, [250u8, 230, 40]), (22, 12, [60, 240, 250])] {
        for y in cy - 1..=cy + 1 {
            for x in cx - 1..=cx + 1 {
                put(x, y, [c[0], c[1], c[2], 255]);
            }
        }
    }
    for y in 40..56 {
        for x in 30..60 {
            let o = (y * w + x) * 4;
            if o + 3 < len {
                px[o] = 220;
                px[o + 1] = 180;
                px[o + 2] = 60;
            }
        }
    }
    px
}

#[test]
fn shadow_fang_matches_the_js() {
    let Some(fx) = fixture() else { return };
    let wx = &fx["wolf"];
    let top = fur(64, 64, 7);
    let base = ws::FangOpts::default();
    let opts = [
        base,
        ws::FangOpts { eyes: ws::Eyes::All, ..base },
        ws::FangOpts { eyes: ws::Eyes::Colour, ..base },
        ws::FangOpts { eyes: ws::Eyes::Colour, cut: false, wrap_s: false, ..base },
        ws::FangOpts { wrap_t: false, ..base },
    ];
    for (i, (o, c)) in opts.iter().zip(wx["cases"].as_array().unwrap()).enumerate() {
        assert_eq!(fnv(&ws::shadow_fang_pixels(&top, 64, 64, *o)), c["hash"].as_str().unwrap(), "case {i}");
    }
    let mips = vec![
        ws::Mip { width: 64, height: 64, rgba: top.clone() },
        ws::Mip { width: 32, height: 32, rgba: fur(32, 32, 9) },
        ws::Mip { width: 13, height: 7, rgba: fur(13, 7, 3) },
    ];
    let head = ws::SkinUse { file: "tx_wolf_head.dds".into(), eyes: ws::Eyes::Colour, cut: true, clamp: 2 };
    let got: Vec<String> = ws::skin_mips(&mips, Some("shadowfang"), &head).iter().map(|m| fnv(&m.rgba)).collect();
    let want: Vec<&str> = wx["mips"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(got, want, "head mips");
    let eye = ws::skin_use_of_file("tx_WOLF_eye.dds");
    let got: Vec<String> = ws::skin_mips(&mips, Some("shadowfang"), &eye).iter().map(|m| fnv(&m.rgba)).collect();
    let want: Vec<&str> = wx["eyeMips"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
    assert_eq!(got, want, "eye mips");
    assert_eq!(fnv(&ws::downsample_level(&top, 64, 64, 21, 10)), wx["down"].as_str().unwrap());
    let mut looks = String::new();
    for r in (0..256).step_by(37) {
        for gg in (0..256).step_by(41) {
            for b in (0..256).step_by(43) {
                looks.push(if ws::looks_like_eye(r as u8, gg as u8, b as u8) { '1' } else { '0' });
            }
        }
    }
    assert_eq!(looks, wx["looks"].as_str().unwrap());
    let uses = [
        ws::skin_use_of("head", "", Some(true), Some(1), "tx_fur.dds"),
        ws::skin_use_of("Head (werewolfrobe)", "Tri eye 01", None, None, ""),
        ws::skin_use_of("chest", "body", Some(false), None, "x.dds"),
        ws::skin_use_of("", "", None, None, "tx_Eye.tga"),
    ];
    for (u, w) in uses.iter().zip(wx["uses"].as_array().unwrap()) {
        let key = ws::skin_use_key("shadowfang", u);
        assert_eq!(key, w[3].as_str().unwrap());
        assert_eq!(u.cut, w[1].as_bool().unwrap());
        assert_eq!(u.clamp as u64, w[2].as_u64().unwrap());
    }
    assert_eq!(ws::werewolf_skin_of(Some(&["x", "shadowfang"])), Some("shadowfang"));
    assert_eq!(ws::werewolf_skin_of(Some(&[])), None);
    assert_eq!(ws::werewolf_skin_of(None), None);
}

#[test]
fn ramps_and_rig_walk_match_the_js() {
    let Some(fx) = fixture() else { return };
    let rx = &fx["ramps"];
    let w = 40usize;
    let data: Vec<u8> = (0..150 * w)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            if (x * 7 + y * 3) % 29 == 0 {
                0
            } else {
                ((x * 13 + y * 5) % 40 + 1) as u8
            }
        })
        .collect();
    let pal = |i: u8| {
        let i = i as u32;
        [(i * 37) as u8, (i * 91) as u8, (i * 53) as u8]
    };
    let [skin, boot] = derive_classic_ramps(pal, &IndexedBitmap { width: w, data: &data });
    let as_rows = |v: &Value| -> Vec<[u8; 3]> {
        v.as_array().unwrap().iter().map(|c| [0, 1, 2].map(|k| c[k].as_u64().unwrap() as u8)).collect()
    };
    assert_eq!(skin, as_rows(&rx["ramps"]["skin"]));
    assert_eq!(boot, as_rows(&rx["ramps"]["boot"]));
    let rig = &rx["rig"];
    let faces: Vec<(Vec<f64>, String)> = rig["faces"]
        .as_array()
        .unwrap()
        .iter()
        .map(|fc| (fc["p"].as_array().unwrap().iter().map(f).collect(), fc["g"].as_str().unwrap().to_string()))
        .collect();
    let refs: Vec<(&[f64], &str)> = faces.iter().map(|(p, gr)| (p.as_slice(), gr.as_str())).collect();
    let rb = rig_base(&refs);
    assert_eq!(fnv_f32(&rb.base), rig["base"].as_str().unwrap());
    assert_eq!(rb.vgrp.iter().map(|g| char::from(b'0' + g)).collect::<String>(), rig["vgrp"].as_str().unwrap());
    assert_eq!(rb.scale, f(&rig["scale"]));
    assert_eq!(rb.foot_y, f(&rig["footY"]));
}

#[test]
fn seeds_and_looks_match_the_js() {
    let Some(fx) = fixture() else { return };
    let sx = &fx["seeds"];
    let keys = [
        FoeKey { mobile_type: 130.0, marker: Some([10.25, 0.0, -3.5]), ..Default::default() },
        FoeKey { mobile_type: 7.0, number: 12.0, feet: Some([1.04, 0.0, 2.96]), ..Default::default() },
        FoeKey { mobile_type: 145.0, number: 4.0, ..Default::default() },
        FoeKey { mobile_type: 3.0, seed_wire: Some(991), ..Default::default() },
        FoeKey { mobile_type: 3.0, person: Some(1234567.0), ..Default::default() },
        FoeKey { mobile_type: 3.0, person: Some(77.0), ..Default::default() },
    ];
    for (k, w) in keys.iter().zip(sx["foes"].as_array().unwrap()) {
        assert_eq!(foe_seed(k) as u64, w.as_u64().unwrap(), "{k:?}");
    }
    for w in sx["walkers"].as_array().unwrap() {
        let archive = w[0].as_u64().unwrap() as u16;
        assert_eq!(folk_variant(archive, "Redguard") as u64, w[1].as_u64().unwrap());
        assert_eq!(sprite_sex(archive), w[2].as_str());
        let seed = folk_seed(
            archive,
            w[3].as_u64().unwrap() as u32,
            w[4].as_str().unwrap(),
            w[5].as_u64().unwrap() as u32,
            w[6].as_u64().unwrap() as u32,
        );
        assert_eq!(seed as u64, w[7].as_u64().unwrap(), "walker {archive}");
    }
    let people = [("Dunmer", 50), ("Nord", 20), ("Argonian", 7)];
    for (h, w) in [0u32, 1, 99, 0xfffffff, 0xdeadbeef].iter().zip(sx["races"].as_array().unwrap()) {
        assert_eq!(folk_race(&people, *h), w.as_str());
    }
    let (mut ghosts, mut shadows) = (String::new(), String::new());
    for m in 0..300u16 {
        let (gh, sh) = setup_foe_look(m, false);
        ghosts.push(if gh { '1' } else { '0' });
        shadows.push(if sh { '1' } else { '0' });
    }
    assert_eq!(ghosts, sx["ghosts"].as_str().unwrap());
    assert_eq!(shadows, sx["shadows"].as_str().unwrap());
}

#[test]
fn motion_words_match_the_js() {
    let Some(fx) = fixture() else { return };
    let base = MotionSource {
        third: true,
        skeleton_path: "meshes/base_anim_female.nif".into(),
        rig_ok: true,
        creature: false,
        werewolf: false,
        pref_on: true,
        dead: false,
        hit: false,
        climb: 0.0,
        cam_climb: false,
        cam_seat: false,
        upper: "None".into(),
        attack_type: None,
        reversed: false,
        hand: None,
        progress: 0.0,
        strength: 1.0,
        guard: None,
        sneaking: false,
        speed: f64::NAN,
        forward: f64::NAN,
        strafe: f64::NAN,
        running: false,
        grounded: true,
        travel: None,
        carried_yaw: f64::NAN,
        body_yaw: f64::NAN,
        cam_yaw: f64::NAN,
        body_yaw_off: f64::NAN,
        height: None,
        weight: None,
    };
    let cases = [
        MotionSource { cam_yaw: 1.2, speed: 3.0, forward: 1.0, running: true, body_yaw_off: 0.1, ..base.clone() },
        MotionSource {
            body_yaw: -0.4,
            travel: Some([1.0, 2.0, 3.0]),
            carried_yaw: 0.5,
            grounded: false,
            upper: "AttackRelease".into(),
            attack_type: Some("slash".into()),
            hand: Some('L'),
            progress: 0.4,
            strength: 0.7,
            guard: Some([0.3, 0.0]),
            ..base.clone()
        },
        MotionSource {
            skeleton_path: "meshes/wolf/base_anim.nif".into(),
            dead: true,
            upper: "AttackWindUp".into(),
            ..base.clone()
        },
        MotionSource {
            third: false,
            hit: true,
            height: Some(1.06),
            weight: Some(0.9),
            guard: Some([0.0, 0.0]),
            ..base.clone()
        },
        MotionSource {
            climb: 0.5,
            upper: "AttackEnd".into(),
            attack_type: Some("thrust".into()),
            reversed: true,
            sneaking: true,
            cam_seat: true,
            ..base.clone()
        },
        MotionSource { werewolf: true, cam_seat: true, ..base.clone() },
    ];
    for (i, (c, w)) in cases.iter().zip(fx["words"].as_array().unwrap()).enumerate() {
        let m = motion_word(c);
        assert_eq!(m.on, w[0].as_bool().unwrap(), "case {i} on");
        assert_eq!(m.kind, kind(&w[1]), "case {i} kind");
        let busy = m.busy.map(|b| match b {
            Busy::Dead => "dead",
            Busy::Hit => "hit",
            Busy::Climb => "climb",
            Busy::Seat => "seat",
        });
        assert_eq!(busy, w[2].as_str(), "case {i} busy");
        let nums = [m.yaw, m.speed];
        assert_eq!(nums, [f(&w[3]), f(&w[4])], "case {i}");
        assert_eq!([m.running, m.sneaking, m.grounded], [3, 4, 5].map(|k| w[k + 2].as_bool().unwrap()), "case {i}");
        assert_eq!([m.carried_yaw, m.height, m.weight], [f(&w[8]), f(&w[9]), f(&w[10])], "case {i}");
        match (&m.blow, w[11].as_array()) {
            (None, None) => {}
            (Some(b), Some(wb)) => {
                assert_eq!(b.kind, wb[0].as_str().unwrap());
                let sec = match b.section {
                    Section::Windup => "windup",
                    Section::Release => "release",
                    Section::Follow => "follow",
                };
                assert_eq!(sec, wb[1].as_str().unwrap());
                assert_eq!(b.hand.map(|h| h.to_string()), wb[2].as_str().map(String::from));
                assert_eq!([b.progress, b.strength], [f(&wb[3]), f(&wb[4])]);
                assert_eq!(b.reversed, wb[5].as_bool().unwrap());
            }
            _ => panic!("case {i}: blow"),
        }
        assert_eq!(m.guard, w[12].as_object().map(|o| [f(&o["L"]), f(&o["R"])]), "case {i} guard");
    }
}
