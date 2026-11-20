//! Replays every table `conformance/camera.fixture.mjs` recorded from the JS camera (src/player cameraView,
//! headBobber, cameraRecoiler, lookFilter, lockOn, travelCamera, seaZoom, walkMode, interactionMode and the motor's
//! render eye) and requires the Rust to land on the same bits, row by row.
//!
//! The JS reads settings and module latches itself; the fixture records each as an input column and the Rust takes
//! it as an argument. Stateful tables come in runs of a fixed length, each from a fresh object.
//!
//! The fixture holds one FNV-1a 64 digest of each row's outputs. With `MOTOR_FIXTURE_FULL=1 node
//! conformance/camera.fixture.mjs` run first, a mismatch shows the JS's outputs and the first one that differs.
use dfo_motor::camera::bob::{BobFrame, BobStyle, HeadBobber};
use dfo_motor::camera::eye::{EyeAction, EyeBody, EyeView};
use dfo_motor::camera::interaction::{next_mode, InteractionMode, MODES};
use dfo_motor::camera::lock_on::{Foe, LockOn};
use dfo_motor::camera::look::{self, FrameLook, LookFilter, LookSettings};
use dfo_motor::camera::recoil::{self, CameraRecoiler, RecoilFrame};
use dfo_motor::camera::sea_zoom;
use dfo_motor::camera::travel::{self as tv, TravelCamera, View};
use dfo_motor::camera::view::{multiply, InView};
use dfo_motor::camera::walk_mode::WalkMode;
use dfo_motor::camera::{asin, pow, Look};
use dfo_motor::collider::Collider;
use dfo_motor::jsmath::{cos, hypot2, sin};
use dfo_motor::motor::{Input, PlayerMotor, Stats, HEIGHT_TIMER_FAST};
use serde_json::Value;
use std::collections::HashMap;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn base64(s: &str) -> Vec<u8> {
    let val = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => panic!("base64 {c}"),
    };
    let bytes: Vec<u8> = s.bytes().filter(|&c| c != b'=').collect();
    let mut out = Vec::with_capacity(bytes.len() * 3 / 4);
    for chunk in bytes.chunks(4) {
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= (val(c) as u32) << (18 - 6 * i);
        }
        for i in 0..chunk.len() - 1 {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    out
}

fn doubles(s: &str) -> Vec<f64> {
    base64(s)
        .chunks(8)
        .map(|w| f64::from_le_bytes(w.try_into().unwrap()))
        .collect()
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// FNV-1a 64 over doubles' little-endian bytes, a NaN as the canonical one, as camera.fixture.mjs digest.
fn digest(v: &[f64]) -> u64 {
    v.iter()
        .flat_map(|&x| if x.is_nan() { f64::NAN } else { x }.to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
        })
}

/// A row's expected outputs: their digest, and the outputs themselves when the full fixture is there.
struct Want {
    digest: u64,
    full: Option<Vec<f64>>,
}

/// One recorded table: its rows split into inputs and what the outputs must be.
struct Table {
    rows: Vec<(Vec<f64>, Want)>,
}

/// The tally: rows compared, and the first few rows that part from the JS.
#[derive(Default)]
struct Tally {
    rows: usize,
    bad: Vec<String>,
    bad_count: usize,
}

impl Tally {
    fn check(&mut self, name: &str, i: usize, ins: &[f64], want: &Want, got: &[f64]) {
        self.rows += 1;
        if digest(got) == want.digest {
            return;
        }
        self.bad_count += 1;
        if self.bad.len() >= 20 {
            return;
        }
        let js = match &want.full {
            Some(w) => match w.iter().zip(got).position(|(a, b)| !same(*a, *b)) {
                Some(k) => format!("{w:?}, output {k} differs first"),
                None => format!("{w:?} ({} outputs, rust {})", w.len(), got.len()),
            },
            None => format!(
                "digest {:016x}, rust {:016x} (run MOTOR_FIXTURE_FULL=1 for the outputs)",
                want.digest,
                digest(got)
            ),
        };
        self.bad.push(format!(
            "{name}[{i}] in {ins:?}\n  js   {js}\n  rust {got:?}"
        ));
    }
}

fn b(v: bool) -> f64 {
    v as u8 as f64
}

fn opt(v: Option<f64>) -> [f64; 2] {
    match v {
        Some(x) => [1.0, x],
        None => [0.0, 0.0],
    }
}

fn opt_in(present: f64, v: f64) -> Option<f64> {
    (present != 0.0).then_some(v)
}

fn bit(flags: f64, i: u32) -> bool {
    (flags as u32) >> i & 1 == 1
}

fn v3(s: &[f64]) -> [f64; 3] {
    [s[0], s[1], s[2]]
}

/// The fixture's four terrains under the travel view (HEIGHTS there).
fn height_at(v: usize) -> Option<fn(f64, f64) -> f64> {
    match v {
        1 => Some(|x, z| {
            120.0 * sin(x * 0.004) + 90.0 * cos(z * 0.0031) + 40.0 * sin((x + z) * 0.02)
        }),
        2 => Some(|x, z| 1.4 * hypot2(x, z) - 10.0),
        3 => Some(|x, z| {
            if x < -50.0 {
                f64::NAN
            } else if x > 300.0 {
                f64::NEG_INFINITY
            } else {
                2000.0 - 0.5 * z
            }
        }),
        _ => None,
    }
}

fn clear_view(focus: [f64; 3], yaw: f64, tilt: f64, h: f64, v: usize) -> tv::ClearView {
    match height_at(v) {
        Some(mut f) => tv::clear_view(focus, yaw, tilt, h, Some(&mut f)),
        None => tv::clear_view(focus, yaw, tilt, h, None),
    }
}

fn clear_height(focus: [f64; 3], yaw: f64, tilt: f64, h: f64, v: usize) -> f64 {
    match height_at(v) {
        Some(mut f) => tv::clear_height(focus, yaw, tilt, h, Some(&mut f)),
        None => tv::clear_height(focus, yaw, tilt, h, None),
    }
}

fn step_camera(
    c: &TravelCamera,
    feet: [f64; 3],
    dt: f64,
    ceiling: f64,
    v: usize,
) -> tv::TravelStep {
    match height_at(v) {
        Some(mut f) => tv::step_camera(c, feet, dt, ceiling, Some(&mut f)),
        None => tv::step_camera(c, feet, dt, ceiling, None),
    }
}

fn mat(s: &[f64]) -> [f32; 16] {
    std::array::from_fn(|i| s[i] as f32)
}

/// The stateless tables: one function of the inputs each.
fn pure(name: &str, x: &[f64], mul: &[(Vec<f64>, Want)]) -> Option<Vec<f64>> {
    Some(match name {
        "asin" => vec![asin(x[0])],
        "pow" => vec![pow(x[0], x[1]), pow(x[0], x[1])],
        "multiply" => multiply(&mat(&x[..16]), &mat(&x[16..]))
            .map(f64::from)
            .to_vec(),
        "in_view" => {
            let m = &mul[x[0] as usize].0;
            vec![b(
                InView::new(&mat(&m[..16]), &mat(&m[16..])).contains(v3(&x[1..]))
            )]
        }
        "recoil_timer_start" => vec![recoil::recoil_timer_start(x[0])],
        "recoil_scalar" => vec![recoil::recoil_rotation_scalar(
            x[0] as i32,
            x[1],
            x[2],
            x[3],
        )],
        "frame_rate_scaled_fraction" => vec![look::frame_rate_scaled_fraction(x[0], x[1])],
        "frame_smoothing" => vec![look::frame_smoothing(x[0], x[1])],
        "pitch_floor" => vec![look::pitch_floor(opt_in(x[0], x[1]))],
        "swing_suppresses_look" => vec![b(look::swing_suppresses_look(
            x[0] != 0.0,
            x[1] != 0.0,
            x[2] as i32,
        ))],
        "tv_own_grow" => vec![tv::tv_own_grow(x[0])],
        "clear_steps" => vec![tv::clear_steps(x[0])],
        "angle_delta" => vec![tv::angle_delta(x[0], x[1])],
        "ease_share" => vec![tv::ease_share(x[0], x[1])],
        "smooth01" => vec![tv::smooth01(x[0])],
        "ceiling_for" => vec![tv::ceiling_for(opt_in(x[0], x[1]))],
        "height_band" => tv::height_band(x[0]).to_vec(),
        "forward_of" => tv::forward_of(x[0], x[1]).to_vec(),
        "right_of" => tv::right_of(x[0]).to_vec(),
        "eye_for" => {
            let e = tv::eye_for(v3(x), x[3], x[4], x[5]);
            [&e.eye[..], &e.fwd[..], &[e.back]].concat()
        }
        "clear_view" => {
            let v = clear_view(v3(x), x[3], x[4], x[5], x[6] as usize);
            vec![
                v.height,
                v.tilt,
                clear_height(v3(x), x[3], x[4], x[5], x[6] as usize),
            ]
        }
        "leaned_up" => tv::leaned_up(x[0], x[1], x[2]).to_vec(),
        "turn_heading" => vec![tv::turn_heading(x[0], x[1], x[2])],
        "keys_heading" => opt(tv::keys_heading(x[0], x[1], x[2])).to_vec(),
        "axes_toward" => tv::axes_toward(x[0], x[1], x[2], x[3]).to_vec(),
        "zoom_target" => vec![tv::zoom_target(x[0], x[1], x[2])],
        "orbit_by" => {
            let c = TravelCamera {
                tilt: x[1],
                ..tv::initial_camera([0.0; 3], x[0])
            };
            let c = tv::orbit_by(&c, x[2], x[3]);
            vec![c.yaw, c.tilt]
        }
        "blend_view" => {
            let from = View {
                eye: v3(x),
                fwd: v3(&x[3..]),
            };
            let to = View {
                eye: v3(&x[6..]),
                fwd: v3(&x[9..]),
            };
            let v = tv::blend_view(&from, &to, x[12]);
            [v.eye, v.fwd].concat()
        }
        "angles_of" => {
            let a = tv::angles_of(v3(x));
            vec![a.yaw, a.pitch]
        }
        "sea_zoom_reach" => vec![sea_zoom::sea_zoom_reach(x[0])],
        "sea_zoom_step" => vec![sea_zoom::sea_zoom_step(x[0], x[1], x[2], x[3])],
        _ => return None,
    })
}

fn style_index(s: BobStyle) -> f64 {
    match s {
        BobStyle::Crouching => 0.0,
        BobStyle::Walking => 1.0,
        BobStyle::Running => 2.0,
        BobStyle::Horse => 3.0,
        BobStyle::Swimming => 4.0,
    }
}

/// Runs of `len` rows, each from a fresh state; `f` answers a row's outputs.
fn runs<S>(
    t: &Table,
    name: &str,
    len: usize,
    tally: &mut Tally,
    mut fresh: impl FnMut() -> S,
    mut f: impl FnMut(&mut S, usize, &[f64]) -> Vec<f64>,
) {
    let mut s = fresh();
    for (i, (x, want)) in t.rows.iter().enumerate() {
        if i % len == 0 {
            s = fresh();
        }
        let got = f(&mut s, i % len, x);
        tally.check(name, i, x, want, &got);
    }
}

fn bob_row(hb: &mut HeadBobber, x: &[f64]) -> Vec<f64> {
    let mut cam = Look {
        yaw: x[1],
        pitch: x[2],
    };
    let fl = x[5];
    let f = BobFrame {
        enabled: bit(fl, 0),
        health: x[3],
        paused: bit(fl, 1),
        climbing: bit(fl, 2),
        grounded: bit(fl, 3),
        swimming: bit(fl, 4),
        running: bit(fl, 5),
        crouching: bit(fl, 6),
        riding: bit(fl, 7),
        levitating: bit(fl, 8),
        moving: bit(fl, 9),
        velocity: x[4],
    };
    let o = hb.update(x[0], &mut cam, &f);
    let t = opt(o.bob_timer);
    vec![
        cam.yaw,
        cam.pitch,
        o.offset[0],
        o.offset[1],
        t[0],
        t[1],
        hb.timer,
        hb.begin_transition_timer,
        hb.end_transition_timer,
        b(hb.is_stopping),
        b(hb.ready_to_bounce),
        hb.bounce_timer_down,
        hb.bounce_timer_up,
        hb.nod[0],
        hb.nod[1],
        style_index(hb.style),
    ]
}

fn recoil_row(rc: &mut CameraRecoiler, x: &[f64]) -> Vec<f64> {
    let mut cam = Look {
        yaw: x[1],
        pitch: x[2],
    };
    if x[8] != 0.0 {
        rc.reset();
    }
    let f = RecoilFrame {
        health_lost: x[3],
        health_lost_percent: x[4],
        paused: x[5] != 0.0,
        setting: x[6] as i32,
    };
    let roll = x[7];
    let ret = rc.update(x[0], &mut cam, &f, &mut || roll);
    vec![
        cam.yaw,
        cam.pitch,
        b(ret),
        b(rc.swaying),
        rc.sway_axis[0],
        rc.sway_axis[1],
        rc.timer_start,
        rc.timer,
        rc.applied[0],
        rc.applied[1],
    ]
}

fn look_row(s: &mut (LookFilter, FrameLook), x: &[f64]) -> Vec<f64> {
    let (f, frame) = s;
    let mut cam = Look {
        yaw: x[0],
        pitch: x[1],
    };
    let fl = x[8];
    if bit(fl, 0) {
        f.add(x[2], x[3], frame);
    }
    if bit(fl, 1) {
        f.turn(x[4], x[5]);
    }
    if bit(fl, 2) {
        f.settle();
    }
    if bit(fl, 3) {
        f.center_pitch(Some(&cam));
    }
    let set = LookSettings {
        smoothing: x[7],
        controller: bit(fl, 4),
        floor_provider: opt_in(x[9], x[10]),
    };
    f.tick(x[6], &mut cam, &set);
    let [fy, fp] = frame.take();
    vec![
        cam.yaw,
        cam.pitch,
        f.residual_yaw,
        f.residual_pitch,
        f.turn_yaw,
        fy,
        fp,
    ]
}

fn lock_row(s: &mut (LockOn<u8>, LookFilter, FrameLook), x: &[f64]) -> Vec<f64> {
    let (lo, filter, frame) = s;
    let foe = |k: usize| {
        let o = 1 + 7 * k;
        Foe {
            dead: x[o] != 0.0,
            feet: (x[o + 1] != 0.0).then(|| v3(&x[o + 2..])),
            height: opt_in(x[o + 5], x[o + 6]),
        }
    };
    let foes = [foe(0), foe(1)];
    match x[0] as u8 {
        1 => lo.lock(Some(1)),
        2 => lo.lock(Some(2)),
        3 => lo.unlock(),
        4 => {
            lo.toggle(Some(1));
        }
        5 => {
            lo.toggle(Some(2));
        }
        6 => lo.lock(None),
        _ => {}
    }
    let eye = v3(&x[15..]);
    let mut cam = Look {
        yaw: x[18],
        pitch: x[19],
    };
    let (dt, smoothing) = (x[20], x[21]);
    let target = lo.target().copied().unwrap_or(1);
    let chest = lo.tick(dt, &cam, eye, filter, frame, &foes[target as usize - 1]);
    let set = LookSettings {
        smoothing,
        ..LookSettings::default()
    };
    filter.tick(dt, &mut cam, &set);
    let [fy, fp] = frame.take();
    let c = chest.unwrap_or([0.0; 3]);
    vec![
        b(chest.is_some()),
        c[0],
        c[1],
        c[2],
        lo.target().map_or(0.0, |&t| t as f64),
        cam.yaw,
        cam.pitch,
        filter.residual_yaw,
        filter.residual_pitch,
        fy,
        fp,
    ]
}

fn travel_row(s: &mut Option<TravelCamera>, x: &[f64]) -> Vec<f64> {
    let given = TravelCamera {
        focus: v3(&x[10..]),
        yaw: x[13],
        tilt: x[14],
        height: x[15],
        height_target: x[16],
        feet: (x[9] != 0.0).then(|| v3(&x[17..])),
    };
    // The chain: the last frame's camera, orbited and zoomed as the fixture did, must be the one it handed in.
    let mut chain_ok = 1.0;
    let cam = match s.take() {
        None => given,
        Some(prev) => {
            let mut c = tv::orbit_by(&prev, x[6], x[7]);
            if x[8] != 0.0 {
                c.height_target = tv::zoom_target(c.height_target, x[8], x[4]);
            }
            if c != given {
                chain_ok = 0.0;
            }
            c
        }
    };
    let st = step_camera(&cam, v3(x), x[3], x[4], x[5] as usize);
    *s = Some(st.camera);
    let c = st.camera;
    let feet = c.feet.unwrap_or([f64::NAN; 3]);
    let mut out = vec![
        c.focus[0],
        c.focus[1],
        c.focus[2],
        c.yaw,
        c.tilt,
        c.height,
        c.height_target,
    ];
    out.extend(st.eye);
    out.extend(st.fwd);
    out.extend([st.shown_height, st.shown_tilt]);
    out.extend(feet);
    if chain_ok == 0.0 {
        out.push(f64::NAN);
    }
    out
}

const ACTIONS: [Option<EyeAction>; 7] = [
    None,
    Some(EyeAction::Crouch),
    Some(EyeAction::Stand),
    Some(EyeAction::Mount),
    Some(EyeAction::Dismount),
    Some(EyeAction::Sink),
    Some(EyeAction::Unsink),
];

fn eye_row(v: &mut EyeView, x: &[f64]) -> Vec<f64> {
    let f32s = |s: &[f64]| [s[0] as f32, s[1] as f32, s[2] as f32];
    let fl = x[14];
    let action = x[9];
    let body = EyeBody {
        pos: f32s(x),
        prev_pos: f32s(&x[3..]),
        alpha: x[6],
        span_step: opt_in(x[7], x[8]),
        // the JS records -1 for no action
        height_action: if action >= 0.0 {
            ACTIONS[action as usize]
        } else {
            None
        },
        height_timer: x[10],
        // the constructor leaves it undefined, read as HEIGHT_TIMER_FAST
        height_timer_max: if x[11].is_nan() {
            HEIGHT_TIMER_FAST
        } else {
            x[11]
        },
        cam_from: x[12],
        cam_to: x[13],
        sunk: bit(fl, 0),
        riding: bit(fl, 1),
        crouching: bit(fl, 2),
        jumping: bit(fl, 3),
        falling: bit(fl, 4),
        held: bit(fl, 5),
        standing_height_adjustment: x[15],
        down_left: x[16],
        down_for: x[17],
        down_drop: x[18],
        climb_facing: opt_in(x[28], x[29]),
    };
    v.eye_smoothing = bit(fl, 6);
    v.bob_offset = v3(&x[19..]);
    v.draw_feet = (x[22] != 0.0).then(|| v3(&x[23..]));
    v.draw_yaw = opt_in(x[26], x[27]);
    let (dt, view_yaw, alt) = (x[30], x[31], x[32]);
    v.smooth_eye_feet(&body, dt);
    v.step_body_yaw(dt, view_yaw, body.climb_facing);
    let mut out = Vec::new();
    out.extend(v.eye(&body));
    out.extend(v.eye_at(&body, body.alpha));
    out.extend(v.eye_at(&body, alt));
    out.extend(v.feet_at(&body, body.alpha));
    out.extend(v.body_feet_at(&body, body.alpha));
    out.push(v.body_yaw_for(view_yaw));
    out.push(dfo_motor::camera::eye::eye_level(&body));
    out.push(dfo_motor::camera::eye::down_eye(&body));
    out.extend(opt(v.eye_feet_y));
    out.extend(opt(v.body_yaw));
    out.extend(opt(v.body_yaw_off));
    out
}

fn replay(dir: &str, full_path: &str) -> (usize, Tally) {
    let text = std::fs::read_to_string(format!("{dir}camera.json"))
        .expect("run node client-rs/conformance/run-all.mjs");
    let json: Value = serde_json::from_str(&text).unwrap();
    // the JS's outputs (MOTOR_FIXTURE_FULL=1), table name to base64 doubles, when written
    let full: Option<Value> = std::fs::read_to_string(full_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let mut tables: HashMap<String, Table> = HashMap::new();
    let mut order = Vec::new();
    for t in json["tables"].as_array().unwrap() {
        let name = t["name"].as_str().unwrap().to_string();
        let (n_in, n_out) = (
            t["nIn"].as_u64().unwrap() as usize,
            t["nOut"].as_u64().unwrap() as usize,
        );
        let n_rows = t["rows"].as_u64().unwrap() as usize;
        let data = doubles(t["data"].as_str().unwrap());
        assert_eq!(data.len(), n_in * n_rows);
        let digests: Vec<u64> = base64(t["digests"].as_str().unwrap())
            .chunks(8)
            .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
            .collect();
        assert_eq!(digests.len(), n_rows);
        let outs = full
            .as_ref()
            .and_then(|f| f[&name].as_str())
            .map(doubles)
            .filter(|o| o.len() == n_out * n_rows);
        let rows = data
            .chunks(n_in)
            .zip(digests)
            .enumerate()
            .map(|(i, (x, digest))| {
                let full = outs
                    .as_ref()
                    .map(|o| o[i * n_out..(i + 1) * n_out].to_vec());
                (x.to_vec(), Want { digest, full })
            })
            .collect();
        order.push(name.clone());
        tables.insert(name, Table { rows });
    }
    let mut tally = Tally::default();
    let mul = &tables["multiply"].rows;
    let mut stateful = 0;
    for name in &order {
        let t = &tables[name];
        let n = name.as_str();
        if let Some(first) = t.rows.first() {
            if pure(n, &first.0, mul).is_some() {
                for (i, (x, want)) in t.rows.iter().enumerate() {
                    let got = pure(n, x, mul).unwrap();
                    tally.check(n, i, x, want, &got);
                }
                continue;
            }
        }
        stateful += 1;
        match n {
            "bob" => runs(t, n, 60, &mut tally, HeadBobber::default, |s, _, x| {
                bob_row(s, x)
            }),
            "recoil" => runs(t, n, 60, &mut tally, CameraRecoiler::default, |s, _, x| {
                recoil_row(s, x)
            }),
            "look" => runs(t, n, 60, &mut tally, Default::default, |s, _, x| {
                look_row(s, x)
            }),
            "lock_on" => runs(t, n, 40, &mut tally, Default::default, |s, _, x| {
                lock_row(s, x)
            }),
            "step_camera" => runs(t, n, 40, &mut tally, || None, |s, _, x| travel_row(s, x)),
            "eye" => runs(t, n, 30, &mut tally, EyeView::default, |s, _, x| {
                eye_row(s, x)
            }),
            "walk_mode" => runs(
                t,
                n,
                usize::MAX,
                &mut tally,
                WalkMode::default,
                |w, _, x| {
                    const ACTS: [&[&str]; 5] = [
                        &[],
                        &["WalkMode"],
                        &["Run"],
                        &["Jump"],
                        &["Run", "WalkMode"],
                    ];
                    w.set(x[3] != 0.0);
                    w.on_key(x[0] != 0.0, x[1] != 0.0, ACTS[x[2] as usize]);
                    vec![b(w.on)]
                },
            ),
            "interaction_mode" => runs(
                t,
                n,
                usize::MAX,
                &mut tally,
                InteractionMode::default,
                |s, _, x| {
                    let m = MODES[x[1] as usize];
                    match x[0] as u8 {
                        0 => s.set(m),
                        1 => s.ask(m),
                        _ => {}
                    }
                    let idx = |m| MODES.iter().position(|&k| k == m).unwrap() as f64;
                    let mut out = vec![1.0, idx(s.mode)];
                    out.extend(MODES.map(|k| s.asks(k) as f64));
                    out.push(idx(next_mode(s.mode)));
                    out
                },
            ),
            "motor_eye" => {
                let tris = doubles(json["stairs"].as_str().unwrap());
                let indices: Vec<usize> = (0..tris.len() / 3).collect();
                let mut c = Collider::new();
                c.add_mesh("dungeon", &tris, &indices, &IDENTITY, None);
                let mut m = PlayerMotor::new(Stats {
                    speed: 50.0,
                    running: 30.0,
                    swimming: 30.0,
                    jump: None,
                });
                m.pos = [0.0, 0.0, -2.0];
                m.prev_pos = m.pos;
                for (i, (x, want)) in t.rows.iter().enumerate() {
                    m.update(&c, x[0], &Input::of(x[2], x[3], x[4] as u32), x[1], 0.0);
                    let mut got = Vec::new();
                    got.extend(m.eye_at());
                    got.extend(m.feet_at());
                    got.extend(m.body_feet_at());
                    got.push(m.view.eye_feet_y.unwrap_or(0.0));
                    tally.check(n, i, x, want, &got);
                }
            }
            _ => panic!("camera.json has a table this test does not know: {n}"),
        }
    }
    (stateful, tally)
}

#[test]
fn camera_matches_js_bit_for_bit() {
    let dir = std::env::var("CAMERA_FIXTURES")
        .map(|d| format!("{d}/"))
        .unwrap_or_else(|_| {
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../conformance/fixtures/camera/"
            )
            .into()
        });
    let full = match std::env::var("CAMERA_FIXTURES") {
        Ok(_) => format!("{dir}full.json"),
        Err(_) => concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../conformance/fixtures/camera-full/camera.json"
        )
        .into(),
    };
    let (stateful, tally) = replay(&dir, &full);
    eprintln!(
        "camera: {} rows, {stateful} stateful tables, {} part from the JS",
        tally.rows, tally.bad_count
    );
    assert!(tally.rows > 2000, "too few rows: {}", tally.rows);
    assert!(
        tally.bad.is_empty(),
        "{} rows part from the JS:\n{}",
        tally.bad_count,
        tally.bad.join("\n")
    );
}
