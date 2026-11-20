//! Replays `conformance/climb.fixture.mjs`: the JS motor climbing synthetic walls (with the climb's feel, pose and
//! sounds reading it each frame), and the three laws fed scripted climb frames. Every frame's whole state is hashed
//! (FNV-1a over the IEEE bits, as the fixture hashes it) and must match the JS's; the motor's calls to its host must
//! come in the JS's order. With `CLIMB_FULL=1 node conformance/climb.fixture.mjs` run first, a mismatch names the first
//! number that differs.
use dfo_motor::climb::feel::ClimbFeel;
use dfo_motor::climb::pose::{climb_rig_input, ClimbPose, Limb, PoseMode};
use dfo_motor::climb::sounds::{ClimbSounds, Play, Sound, SoundHost, Voice, CLIP_KEYS};
use dfo_motor::climb::{
    ClimbDeps, ClimbEvent, ClimbFrame, ClimbInputs, ClimbMove, EventType, HoldMode, MoveKind,
    CLIMBING_MODE_TEXT,
};
use dfo_motor::collider::Collider;
use dfo_motor::motor::{HeightAction, Input, PlayerMotor, Stats};
use serde_json::Value;
use std::collections::{HashMap, VecDeque};

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/");

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex string"), 16).expect("hex"))
}

/// A number the law fixture wrote as JS's String(x).
fn num(v: &Value) -> Option<f64> {
    v.as_str().map(|s| s.parse::<f64>().expect("number"))
}
fn v3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| {
        let n: Vec<f64> = a.iter().map(|x| num(x).unwrap()).collect();
        [n[0], n[1], n[2]]
    })
}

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

fn collider_of(buckets: &Value) -> Collider {
    let mut c = Collider::new();
    for b in buckets.as_array().unwrap() {
        let raw = base64(b["tris"].as_str().unwrap());
        let tris: Vec<f64> = raw
            .chunks(8)
            .map(|w| f64::from_le_bytes(w.try_into().unwrap()))
            .collect();
        let indices: Vec<usize> = (0..tris.len() / 3).collect();
        c.add_mesh(b["key"].as_str().unwrap(), &tris, &indices, &IDENTITY, None);
    }
    c
}

/// FNV-1a 64 over the numbers' IEEE bits, little-endian, NaN as the one quiet NaN; its low 32 bits.
fn hash_of(v: &[f64]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &x in v {
        let bits = if x.is_nan() {
            0x7ff8000000000000
        } else {
            x.to_bits()
        };
        for b in bits.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
    format!("{:08x}", h & 0xffffffff)
}

fn opt(v: &mut Vec<f64>, a: Option<&[f64]>, n: usize) {
    match a {
        Some(a) => {
            v.push(1.0);
            v.extend_from_slice(a);
        }
        None => {
            v.push(0.0);
            v.extend(std::iter::repeat_n(0.0, n));
        }
    }
}
fn b(x: bool) -> f64 {
    x as u8 as f64
}

// ---- the flat vectors, in the fixture's order ----

fn motor_vec(m: &PlayerMotor) -> Vec<f64> {
    let p = |v: f32| v as f64;
    let mut v = vec![
        p(m.pos[0]),
        p(m.pos[1]),
        p(m.pos[2]),
        p(m.prev_pos[0]),
        p(m.prev_pos[1]),
        p(m.prev_pos[2]),
        m.vel_y,
        m.grounded_time,
        m.fall_start,
        m.landed_fall_distance,
        m.air_vel_x,
        m.air_vel_z,
        m.water_surface_y.unwrap_or(0.0),
        m.move_forward,
        m.move_strafe,
        m.move_yaw,
        m.move_speed,
        m.height_timer,
        m.height_timer_max,
        m.standing_height_adjustment,
        m.speed,
        m.acc,
        m.alpha,
        m.odometer_h,
        m.odometer_v,
        m.travel[0],
        m.travel[1],
        m.travel[2],
        m.step_hit_distance,
        m.jf_buf,
        m.jf_air,
    ];
    for f in [
        m.grounded,
        m.jumping,
        m.falling,
        m.cancel_movement,
        m.swimming(),
        m.is_player_swimming,
        m.is_running,
        m.is_sneaking,
        m.crouching,
        m.forced_swim_crouch,
        m.sneak_mode,
        m.run_mode,
        m.toggle_run,
        m.autorun,
        m.moving_less_than_half_speed,
        m.standing,
        m.anti_bump_in_range,
        m.jumped,
        m.jf_was,
        m.water_surface_y.is_some(),
    ] {
        v.push(b(f));
    }
    v.push(match m.height_action {
        None => 0.0,
        Some(HeightAction::Crouch) => 1.0,
        Some(HeightAction::Stand) => 2.0,
        // the climb traces never sink or mount, so these never match a recorded frame
        Some(_) => 99.0,
    });
    v.push(m.ground_key.map_or(-1.0, |k| k as f64));
    let c = m.climb.as_ref().unwrap();
    v.extend([
        b(c.is_climbing),
        b(c.was_climbing),
        b(c.is_slipping),
        c.start_timer,
        c.continue_timer,
        b(c.show_mode_message),
    ]);
    opt(&mut v, c.last_horizontal.as_ref().map(|a| &a[..]), 2);
    opt(&mut v, m.climb_wall_dir.as_ref().map(|a| &a[..]), 3);
    opt(
        &mut v,
        m.view.body_yaw.as_ref().map(std::slice::from_ref),
        1,
    );
    opt(
        &mut v,
        m.view.body_yaw_off.as_ref().map(std::slice::from_ref),
        1,
    );
    v
}

fn feel_vec(v: &mut Vec<f64>, f: &ClimbFeel) {
    let o = &f.out;
    v.extend([
        o.pitch,
        o.roll,
        o.eye[0],
        o.eye[1],
        o.eye[2],
        o.fov,
        o.yaw,
        f.t,
        f.eye_y,
        f.eye_v,
        f.pitch_s,
        f.pitch_v,
        f.roll_s,
        f.roll_v,
        f.fov_s,
        f.fov_v,
        f.turn_left,
        f.turn_tau,
        f.climb_phase,
        f.shimmy_phase,
        f.shimmy_side,
        f.bob_s,
        f.bob_v,
    ]);
    opt(v, f.prev.as_ref().map(|a| &a[..]), 3);
    let mv =
        f.mv.map(|m| [m.kind as u8 as f64, m.dur, m.rise, m.turn, m.side, m.speed]);
    opt(v, mv.as_ref().map(|a| &a[..]), 6);
}

fn limb_vec(v: &mut Vec<f64>, l: &Limb) {
    let o = |v: &mut Vec<f64>, a: &Option<[f64; 3]>| opt(v, a.as_ref().map(|a| &a[..]), 3);
    o(v, &l.at);
    o(v, &l.fingers);
    o(v, &l.palm);
    o(v, &l.toe);
    v.push(l.w);
    o(v, &l.pole);
    v.extend([l.curl, l.shrug, l.hang, b(l.release_at_reach)]);
}

fn pose_vec(v: &mut Vec<f64>, p: &ClimbPose) {
    let o = &p.out;
    v.extend([
        o.w,
        o.offset[0],
        o.offset[1],
        o.offset[2],
        o.fit_up,
        o.fit_down,
        o.swing_pitch,
        o.swing_roll,
        o.lean_pitch,
        o.lean_roll,
    ]);
    for l in [&o.hands[0], &o.hands[1], &o.feet[0], &o.feet[1]] {
        limb_vec(v, l);
    }
    opt(v, o.look_at.as_ref().map(|a| &a[..]), 3);
    v.push(o.look_w);
    let fr = o.frame.map(|f| {
        [
            f.n[0], f.n[1], f.n[2], f.into[0], f.into[1], f.into[2], f.right[0], f.right[1],
            f.right[2],
        ]
    });
    opt(v, fr.as_ref().map(|a| &a[..]), 9);
    v.extend([p.t, p.w]);
    opt(v, p.prev_feet.as_ref().map(|a| &a[..]), 3);
    v.extend([
        p.travel,
        p.travel_dir[0],
        p.travel_dir[1],
        p.still,
        p.swing_amp,
        p.swing_t,
    ]);
    let id = p.move_ref.as_ref().map(|m| [m.id as f64]);
    opt(v, id.as_ref().map(|a| &a[..]), 1);
    match &p.move_start {
        Some(s) => {
            v.push(1.0);
            for a in [&s.l, &s.r, &s.normal] {
                opt(v, a.as_ref().map(|a| &a[..]), 3);
            }
        }
        None => v.extend([0.0; 13]),
    }
    opt(v, p.last_normal.as_ref().map(|a| &a[..]), 3);
    for s in &p.settle {
        v.extend([s.v, s.prev]);
        opt(v, s.cycle.as_ref().map(std::slice::from_ref), 1);
    }
    opt(v, p.hang_lip.as_ref().map(std::slice::from_ref), 1);
    v.push(match p.prev_mode {
        None => 0.0,
        Some(PoseMode::Hang) => 1.0,
        Some(PoseMode::Climb) => 2.0,
        Some(PoseMode::Move) => 3.0,
        Some(PoseMode::Flight) => 4.0,
    });
    for c in &p.cur {
        opt(v, c.as_ref().map(|a| &a[..]), 3);
    }
}

fn sounds_vec(v: &mut Vec<f64>, s: &ClimbSounds, plays: &[Play]) {
    v.push(s.t);
    opt(v, s.prev.as_ref().map(|a| &a[..]), 3);
    match &s.cues {
        Some(c) => {
            v.extend([1.0, c.len() as f64]);
            for q in c {
                v.extend([q.0, q.1 as u8 as f64, q.2, q.3, q.4]);
            }
        }
        None => v.extend([0.0, 0.0]),
    }
    v.extend([s.climb_phase, s.shimmy_phase, s.trickle_at, s.last_strain]);
    for snd in Sound::ALL {
        v.push(s.last_of(snd).map_or(-1.0, |k| k as f64));
    }
    v.push(plays.len() as f64);
    for p in plays {
        match *p {
            Play::Clip { key, vol, pitch } => v.extend([key as f64, vol, pitch]),
            Play::Voice { clip, vol, pitch } => v.extend([100.0 + clip, vol, pitch]),
        }
    }
}

// ---- the hosts, fed the JS's recorded answers ----

/// The motor's host: the scenes' climbingDeps, the travel switch and Math.random, answering from the fixture.
struct Deps {
    answers: Vec<ClimbInputs>,
    queue: VecDeque<Value>,
    calls: String,
    starved: bool,
}

impl Deps {
    fn next(&mut self) -> Value {
        self.queue.pop_front().unwrap_or_else(|| {
            self.starved = true;
            Value::Null
        })
    }
}

impl ClimbDeps for Deps {
    fn inputs(&mut self) -> ClimbInputs {
        self.calls.push('i');
        let a = self.next();
        a.as_u64()
            .map(|i| self.answers[i as usize])
            .unwrap_or_default()
    }
    fn tally(&mut self) {
        self.calls.push('t');
    }
    fn say(&mut self, line: &str) {
        assert_eq!(line, CLIMBING_MODE_TEXT);
        self.calls.push('s');
    }
    fn random(&mut self) -> f64 {
        self.calls.push('r');
        let a = self.next();
        if a.is_string() {
            from_hex(&a)
        } else {
            0.5
        }
    }
    fn travelling(&mut self) -> bool {
        self.calls.push('v');
        self.next().as_u64() == Some(1)
    }
}

/// The sounds' host: the dice and the effort voice the JS recorded; the plays kept.
struct Sounds {
    draws: VecDeque<f64>,
    strains: VecDeque<Option<Voice>>,
    plays: Vec<Play>,
    on: bool,
    starved: bool,
}

impl SoundHost for Sounds {
    fn rand(&mut self) -> f64 {
        self.draws.pop_front().unwrap_or_else(|| {
            self.starved = true;
            0.5
        })
    }
    fn strain(&mut self) -> Option<Voice> {
        // the fixture's voice draws once and answers by it
        self.rand();
        self.strains.pop_front().unwrap_or_else(|| {
            self.starved = true;
            None
        })
    }
    fn play(&mut self, play: Play) {
        self.plays.push(play);
    }
    fn on(&mut self) -> bool {
        self.on
    }
}

fn read(f: &str) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(format!("{DIR}climb/{f}"))
            .expect("run node conformance/run-all.mjs"),
    )
    .unwrap()
}

/// The JS's full vectors (CLIMB_FULL=1), when written: name -> frames -> numbers.
fn full() -> Option<Value> {
    let s = std::fs::read_to_string(format!("{DIR}climb-full/full.json")).ok()?;
    serde_json::from_str(&s).ok()
}

/// The first number that differs from the JS's full vector, for the report.
fn first_diff(full: &Option<Value>, name: &str, frame: usize, v: &[f64]) -> String {
    let Some(want) = full
        .as_ref()
        .and_then(|f| f[name][frame].as_array().cloned())
    else {
        return "(run CLIMB_FULL=1 node conformance/climb.fixture.mjs for the numbers)".into();
    };
    if want.len() != v.len() {
        return format!("length {} (JS {})", v.len(), want.len());
    }
    for (i, (w, &g)) in want.iter().zip(v).enumerate() {
        let w = from_hex(w);
        if w.to_bits() != g.to_bits() && !(w.is_nan() && g.is_nan()) {
            return format!("number {i}: {g:e} (JS {w:e})");
        }
    }
    "hash only".into()
}

fn frame_vec(feel: &ClimbFeel, pose: &ClimbPose, snd: &ClimbSounds, plays: &[Play]) -> Vec<f64> {
    let mut v = Vec::new();
    feel_vec(&mut v, feel);
    pose_vec(&mut v, pose);
    sounds_vec(&mut v, snd, plays);
    v
}

#[test]
fn climb_motor_traces() {
    let scenes = read("scenes.json");
    let traces = read("motor.json");
    let full = full();
    let mut colliders: HashMap<String, Collider> = HashMap::new();
    let (mut frames, mut climbed, mut bad) = (0usize, 0usize, Vec::new());
    for t in traces.as_array().unwrap() {
        let name = t["name"].as_str().unwrap();
        let scene = t["scene"].as_str().unwrap();
        let c = colliders
            .entry(scene.to_string())
            .or_insert_with(|| collider_of(&scenes[scene]));
        let answers: Vec<ClimbInputs> = t["answers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| ClimbInputs {
                climbing: a[0].as_f64().unwrap(),
                luck: a[1].as_f64().unwrap(),
                khajiit: a[2].as_bool().unwrap(),
                enhanced: a[3].as_bool().unwrap(),
            })
            .collect();
        let mut m = PlayerMotor::new(Stats {
            speed: 50.0,
            running: 30.0,
            swimming: 30.0,
            jump: None,
        })
        .with_climbing();
        let start: Vec<f64> = t["start"]
            .as_array()
            .unwrap()
            .iter()
            .map(from_hex)
            .collect();
        m.place([start[0], start[1], start[2]]);
        let mut deps = Deps {
            answers,
            queue: VecDeque::new(),
            calls: String::new(),
            starved: false,
        };
        let mut feel = ClimbFeel::new();
        let mut pose = ClimbPose::new();
        let mut snd = ClimbSounds::new();
        let mut host = Sounds {
            draws: VecDeque::new(),
            strains: VecDeque::new(),
            plays: Vec::new(),
            on: true,
            starved: false,
        };
        let hashes = t["hashes"].as_str().unwrap();
        let mut row: Vec<Value> = vec![Value::Null; 7];
        let (mut want_k, mut want_a) = (String::new(), Vec::<Value>::new());
        for (i, delta) in t["frames"].as_array().unwrap().iter().enumerate() {
            let d = delta.as_array().unwrap();
            let cut = d.iter().position(|x| x.as_i64() == Some(-1));
            for kv in d[..cut.unwrap_or(d.len())].chunks(2) {
                row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
            }
            if let Some(k) = cut {
                want_k = d[k + 1].as_str().unwrap().to_string();
                want_a = d[k + 2].as_array().unwrap().clone();
            }
            deps.queue = want_a.iter().cloned().collect();
            deps.calls.clear();
            let (dt, yaw, pitch) = (from_hex(&row[0]), from_hex(&row[1]), from_hex(&row[2]));
            let input = Input::of(
                from_hex(&row[3]),
                from_hex(&row[4]),
                row[5].as_u64().unwrap() as u32,
            );
            let surf = if row[6].is_null() {
                None
            } else {
                Some(from_hex(&row[6]))
            };
            m.set_water(surf);
            m.update_with(c, dt, &input, yaw, pitch, Some(&mut deps));
            let cf = m.climb_frame(c);
            feel.update(dt, &cf, yaw);
            pose.update(dt, climb_rig_input(&cf, yaw).as_ref());
            host.plays.clear();
            snd.update(dt, &cf, &mut host);
            if cf.classic {
                climbed += 1;
            }
            frames += 1;
            if deps.calls != want_k || deps.starved || !deps.queue.is_empty() {
                bad.push(format!(
                    "{name} frame {i}: calls {:?} (JS {want_k:?})",
                    deps.calls
                ));
                break;
            }
            let mut v = motor_vec(&m);
            v.extend(frame_vec(&feel, &pose, &snd, &host.plays));
            if hash_of(&v) != hashes[i * 8..i * 8 + 8] {
                bad.push(format!(
                    "{name} frame {i}: {}",
                    first_diff(&full, name, i, &v)
                ));
                break;
            }
        }
    }
    eprintln!(
        "climb motor: {} traces, {frames} frames ({climbed} climbing), {} mismatched",
        traces.as_array().unwrap().len(),
        bad.len()
    );
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(frames > 10_000 && climbed > 3_000);
}

fn kind_of(s: &str) -> MoveKind {
    match s {
        "catch" => MoveKind::Catch,
        "reach" => MoveKind::Reach,
        "mantle" => MoveKind::Mantle,
        "vault" => MoveKind::Vault,
        "lower" => MoveKind::Lower,
        "corner" => MoveKind::Corner,
        "leap" => MoveKind::Leap,
        "wallrun" => MoveKind::Wallrun,
        _ => panic!("kind {s}"),
    }
}
fn mode_of(v: &Value) -> Option<HoldMode> {
    v.as_str().map(|s| match s {
        "hang" => HoldMode::Hang,
        "climb" => HoldMode::Climb,
        _ => panic!("mode {s}"),
    })
}

fn event_of(e: &Value) -> ClimbEvent {
    let ty = match e["type"].as_str().unwrap() {
        "move" => EventType::Move,
        "hold" => EventType::Hold,
        "release" => EventType::Release,
        "launch" => EventType::Launch,
        "gripLow" => EventType::GripLow,
        s => panic!("event {s}"),
    };
    let mut o = ClimbEvent::of(ty);
    o.kind = e["kind"].as_str().map(kind_of);
    o.mode = mode_of(&e["mode"]);
    o.dur = num(&e["dur"]);
    o.rise = num(&e["rise"]);
    o.split = num(&e["split"]);
    o.speed = num(&e["speed"]);
    o.turn = num(&e["turn"]);
    o.along = num(&e["along"]);
    o.up = num(&e["up"]);
    o.way = e["way"]
        .as_array()
        .map(|a| [num(&a[0]).unwrap(), num(&a[1]).unwrap()]);
    o.normal = v3(&e["normal"]);
    o.dir = v3(&e["dir"]);
    o
}

fn move_of(m: &Value) -> ClimbMove {
    ClimbMove {
        id: m["id"].as_u64().unwrap(),
        kind: kind_of(m["kind"].as_str().unwrap()),
        t: 0.0,
        dur: num(&m["dur"]).unwrap(),
        speed: num(&m["speed"]),
        split: num(&m["split"]),
        exit: m["exit"].as_bool().unwrap_or(false),
        turn: num(&m["turn"]),
        from: v3(&m["from"]),
        up: v3(&m["up"]),
        to: v3(&m["to"]),
        hang: m["hang"]
            .as_object()
            .map(|h| (v3(&h["normal"]).unwrap(), num(&h["lipY"]))),
        wall: m["wall"].as_object().map(|w| v3(&w["normal"]).unwrap()),
    }
}

#[test]
fn climb_laws() {
    let scripts = read("laws.json");
    let full = full();
    let (mut frames, mut bad) = (0usize, Vec::new());
    for sc in scripts.as_array().unwrap() {
        let name = sc["name"].as_str().unwrap();
        let mut host = Sounds {
            draws: sc["draws"]
                .as_array()
                .unwrap()
                .iter()
                .map(from_hex)
                .collect(),
            strains: sc["strains"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    s.as_array().map(|a| Voice {
                        clip: a[0].as_f64().unwrap(),
                        pitch_lift: if a[1].is_null() {
                            None
                        } else {
                            Some(from_hex(&a[1]))
                        },
                    })
                })
                .collect(),
            plays: Vec::new(),
            on: true,
            starved: false,
        };
        let mut feel = ClimbFeel::new();
        let mut pose = ClimbPose::new();
        let mut snd = ClimbSounds::new();
        let hashes = sc["hashes"].as_str().unwrap();
        let mut row = serde_json::Map::new();
        let mut moves: HashMap<u64, ClimbMove> = HashMap::new();
        for (i, d) in sc["frames"].as_array().unwrap().iter().enumerate() {
            let d = d.as_object().unwrap();
            for (k, v) in d {
                row.insert(k.clone(), v.clone());
            }
            if let Some(m) = d.get("newMove") {
                let m = move_of(m);
                moves.insert(m.id, m);
            }
            let events: Vec<ClimbEvent> = d
                .get("events")
                .and_then(|e| e.as_array())
                .map(|a| a.iter().map(event_of).collect())
                .unwrap_or_default();
            let mv = row["move"].as_u64().map(|id| {
                let m = moves.get_mut(&id).unwrap();
                m.t = num(&row["moveT"]).unwrap();
                m.clone()
            });
            let pos = v3(&row["pos"]).unwrap();
            let floor = num(&row["floor"]).unwrap();
            let lip_y = num(&row["lipY"]);
            let cf = ClimbFrame {
                events: &events,
                mv: mv.as_ref(),
                on_wall: row["onWall"].as_bool().unwrap(),
                hanging: row["hanging"].as_bool().unwrap(),
                wall_normal: v3(&row["normal"]),
                lip_y,
                flight_dir: row["flight"].as_object().map(|f| v3(&f["dir"]).unwrap()),
                grip: num(&row["grip"]).unwrap(),
                vel_y: num(&row["velY"]).unwrap(),
                classic: row["classic"].as_bool().unwrap(),
                pos,
                feet: pos,
                track: v3(&row["track"]).unwrap_or(pos),
                body_yaw: num(&row["bodyYaw"]),
                body_yaw_off: None,
                floor_gap: if floor.is_finite() {
                    dfo_motor::jsmath::max(0.0, floor - 0.05)
                } else {
                    f64::INFINITY
                },
            };
            let dt = num(&row["dt"]).unwrap();
            let yaw = num(&row["yaw"]).unwrap();
            feel.update(dt, &cf, yaw);
            pose.update(dt, climb_rig_input(&cf, yaw).as_ref());
            host.on = row["on"].as_bool().unwrap();
            host.plays.clear();
            snd.update(dt, &cf, &mut host);
            frames += 1;
            let v = frame_vec(&feel, &pose, &snd, &host.plays);
            if host.starved || hash_of(&v) != hashes[i * 8..i * 8 + 8] {
                bad.push(format!(
                    "{name} frame {i}: {}{}",
                    if host.starved { "dice ran out; " } else { "" },
                    first_diff(&full, name, i, &v)
                ));
                break;
            }
        }
        if bad.is_empty() && (!host.draws.is_empty() || !host.strains.is_empty()) {
            bad.push(format!(
                "{name}: {} draws and {} voices left over",
                host.draws.len(),
                host.strains.len()
            ));
        }
    }
    eprintln!(
        "climb laws: {} scripts, {frames} frames, {} mismatched",
        scripts.as_array().unwrap().len(),
        bad.len()
    );
    assert!(bad.is_empty(), "{bad:#?}");
    assert!(frames > 1_500);
}

#[test]
fn clip_keys_in_fixture_order() {
    assert_eq!(CLIP_KEYS.len(), 11);
    assert_eq!(
        Sound::ALL.iter().map(|s| s.clips().len()).sum::<usize>(),
        11
    );
}
