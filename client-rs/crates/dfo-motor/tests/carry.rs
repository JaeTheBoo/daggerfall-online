//! Replays `conformance/carry.fixture.mjs`: a body on a deck that moves and turns (a posed bucket), carried by its host
//! while it stands or climbs there and riding the deck itself while it hangs or moves (the enhanced climb), with the
//! world recentred once a trace. Every frame's state, and what the climb's readers see (`climb_frame`), is hashed
//! (FNV-1a over the IEEE bits, as the fixture hashes it) and must match the JS's. With
//! `MOTOR_FIXTURE_FULL=1 node conformance/carry.fixture.mjs` run first, a mismatch names the first field that differs.
use dfo_motor::climb::{ClimbDeps, ClimbInputs, EventType, HoldMode, MoveKind};
use dfo_motor::collider::Collider;
use dfo_motor::jsmath::{cos, sin};
use dfo_motor::motor::lane::{ParkourDeps, WallMode};
use dfo_motor::motor::{Input, PlayerMotor, Stats};
use dfo_motor::parkour::{ParkourInputs, Pose};
use serde_json::Value;
use std::cell::Cell;
use std::rc::Rc;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/");

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex string"), 16).expect("hex"))
}

/// The fixture's frame hash: FNV-1a 64 over each number's little-endian bytes (NaN canonical), its low 32 bits.
fn hash_of(v: &[f64]) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &x in v {
        let x = if x.is_nan() { f64::NAN } else { x };
        for b in x.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{:08x}", h & 0xffff_ffff)
}

/// The fixture's xorshift128: the classic climb's Math.random.
struct Rng(i32, i32, i32, i32);
impl Rng {
    fn new(seed: i32) -> Self {
        Rng(123456789 ^ seed, 362436069, 521288629, 88675123)
    }
    fn next(&mut self) -> f64 {
        let t = self.0 ^ self.0.wrapping_shl(11);
        self.0 = self.1;
        self.1 = self.2;
        self.2 = self.3;
        let d = self.3;
        self.3 = (d ^ ((d as u32) >> 19) as i32) ^ (t ^ ((t as u32) >> 8) as i32);
        (self.3 as u32) as f64 / 4294967296.0
    }
}

// ---- the scene, as the fixture lays it ------------------------------------------------------------------------------
fn quad(t: &mut Vec<f64>, a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]) {
    for p in [a, b, c, a, c, d] {
        t.extend_from_slice(&p);
    }
}
fn solid(t: &mut Vec<f64>, [x0, y0, z0]: [f64; 3], [x1, y1, z1]: [f64; 3]) {
    quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
    quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
    quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
    quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
    quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
    quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
fn deck_tris() -> Vec<f64> {
    let mut t = Vec::new();
    solid(&mut t, [-8.0, -0.5, -8.0], [8.0, 0.0, 8.0]);
    solid(&mut t, [-4.0, 0.0, 3.0], [4.0, 2.3, 4.0]);
    solid(&mut t, [-7.0, 0.0, -5.0], [-4.0, 1.4, -3.0]);
    solid(&mut t, [4.0, 0.0, -2.0], [7.0, 7.0, -1.0]);
    t
}
fn ground_tris() -> Vec<f64> {
    let mut t = Vec::new();
    quad(
        &mut t,
        [-60.0, -3.0, -60.0],
        [-60.0, -3.0, 60.0],
        [60.0, -3.0, 60.0],
        [60.0, -3.0, -60.0],
    );
    t
}

// ---- the host -------------------------------------------------------------------------------------------------------
const VX: f64 = 0.6;
const VZ: f64 = 0.25;
const SPIN: f64 = 0.12;
const BOB: f64 = 0.04;
const DECK_Y: f64 = 0.5;
const OFFSET: [f64; 3] = [5.5, 0.0, -3.25];

#[derive(Clone, Copy)]
struct DeckPose {
    a: f64,
    t: [f64; 3],
    r: [f64; 9],
}
fn pose_at(tt: f64, base: [f64; 3]) -> DeckPose {
    let a = SPIN * tt;
    let (c, s) = (cos(a), sin(a));
    DeckPose {
        a,
        t: [
            base[0] + VX * tt,
            base[1] + DECK_Y + BOB * sin(tt * 2.0),
            base[2] + VZ * tt,
        ],
        r: [c, 0.0, -s, 0.0, 1.0, 0.0, s, 0.0, c],
    }
}
fn carried(p: [f64; 3], was: &DeckPose, now: &DeckPose) -> [f64; 3] {
    let (x, y, z) = (p[0] - was.t[0], p[1] - was.t[1], p[2] - was.t[2]);
    let (w, n) = (&was.r, &now.r);
    let lx = w[0] * x + w[1] * y + w[2] * z;
    let ly = w[3] * x + w[4] * y + w[5] * z;
    let lz = w[6] * x + w[7] * y + w[8] * z;
    [
        n[0] * lx + n[3] * ly + n[6] * lz + now.t[0],
        n[1] * lx + n[4] * ly + n[7] * lz + now.t[1],
        n[2] * lx + n[5] * ly + n[8] * lz + now.t[2],
    ]
}

struct Climb {
    inputs: ClimbInputs,
    rng: Rng,
}
impl ClimbDeps for Climb {
    fn inputs(&mut self) -> ClimbInputs {
        self.inputs
    }
    fn tally(&mut self) {}
    fn say(&mut self, _line: &str) {}
    fn random(&mut self) -> f64 {
        self.rng.next()
    }
    fn travelling(&mut self) -> bool {
        false
    }
}

struct Parkour(ParkourInputs);
impl ParkourDeps for Parkour {
    fn enabled(&mut self) -> bool {
        true
    }
    fn inputs(&mut self) -> ParkourInputs {
        self.0
    }
}

// ---- the state, in the fixture's order ------------------------------------------------------------------------------
#[derive(Default)]
struct State {
    v: Vec<f64>,
    names: Vec<String>,
}
impl State {
    fn put(&mut self, name: &str, x: f64) {
        self.names.push(name.to_string());
        self.v.push(x);
    }
    fn flag(&mut self, name: &str, b: bool) {
        self.put(name, if b { 1.0 } else { 0.0 });
    }
    fn put3(&mut self, name: &str, a: Option<[f64; 3]>) {
        for i in 0..3 {
            self.put(&format!("{name}{i}"), a.map_or(f64::NAN, |a| a[i]));
        }
    }
    fn pose(&mut self, name: &str, c: Option<Pose>) {
        self.put3(&format!("{name}T"), c.map(|c| c.t));
        for i in 0..9 {
            let r = c.and_then(|c| c.r).map_or(f64::NAN, |r| r[i]);
            self.put(&format!("{name}R{i}"), r);
        }
    }
}

const NAN: f64 = f64::NAN;
fn kind_index(k: MoveKind) -> f64 {
    [
        MoveKind::Mantle,
        MoveKind::Vault,
        MoveKind::Catch,
        MoveKind::Corner,
        MoveKind::Lower,
        MoveKind::Leap,
        MoveKind::Wallrun,
        MoveKind::Reach,
    ]
    .iter()
    .position(|&x| x == k)
    .unwrap() as f64
}
fn of_f32(p: [f32; 3]) -> [f64; 3] {
    [p[0] as f64, p[1] as f64, p[2] as f64]
}

fn state_of(m: &mut PlayerMotor, c: &Collider) -> State {
    let key_of = |k: Option<usize>| match k.map(|k| c.key(k)) {
        None => -1.0,
        Some("ground") => 0.0,
        Some("deck") => 1.0,
        Some(_) => 2.0,
    };
    // what the climb's readers see, taken first: the frame borrows the motor
    let cf = m.climb_frame(c);
    let (on_wall, hanging, wall_normal, lip_y, flight, grip, track, feet) = (
        cf.on_wall,
        cf.hanging,
        cf.wall_normal,
        cf.lip_y,
        cf.flight_dir,
        cf.grip,
        cf.track,
        cf.feet,
    );
    let cm = cf.mv.cloned();
    let events = cf.events.to_vec();
    let mut s = State::default();
    s.put3("pos", Some(of_f32(m.pos)));
    s.put3("prevPos", Some(of_f32(m.prev_pos)));
    s.put("velY", m.vel_y);
    s.put("fallStart", m.fall_start);
    s.flag("grounded", m.grounded);
    s.flag("falling", m.falling);
    s.flag("jumping", m.jumping);
    s.put("groundKey", key_of(m.ground_key));
    s.put("carriedYaw", m.ride.carried_yaw);
    s.put3("origin", Some(m.client.origin));
    s.put("eyeFeetY", m.view.eye_feet_y.unwrap_or(NAN));
    s.put3("climbCarried", Some(m.pk.climb_carried));
    s.flag("classic", m.climbing());
    let w = m.pk.wall.as_ref();
    s.flag("wall", w.is_some());
    s.flag("wallHang", w.is_some_and(|w| w.mode == WallMode::Hang));
    s.put3("wallN", w.map(|w| w.normal));
    s.put("wallLip", w.and_then(|w| w.lip_y).unwrap_or(NAN));
    s.put("wallKey", w.map_or(NAN, |w| key_of(w.key)));
    s.pose("wallCarrier", w.and_then(|w| w.carrier));
    let mv = m.pk.mv.as_ref();
    s.flag("mv", mv.is_some());
    s.put(
        "mvKind",
        mv.map_or(NAN, |m| {
            [
                "mantle", "vault", "catch", "corner", "lower", "leap", "wallrun", "reach",
            ]
            .iter()
            .position(|&n| n == m.kind.name())
            .unwrap() as f64
        }),
    );
    s.put("mvT", mv.map_or(NAN, |m| m.t));
    s.put3("mvFrom", mv.map(|m| m.path.from));
    s.put3("mvUp", mv.map(|m| m.path.up));
    s.put3("mvTo", mv.map(|m| m.path.to));
    s.put(
        "mvHangLip",
        mv.and_then(|m| m.hang).map_or(NAN, |h| h.lip_y),
    );
    s.put3("mvHangN", mv.and_then(|m| m.hang).map(|h| h.normal));
    s.put("mvKey", mv.map_or(NAN, |m| key_of(m.key)));
    s.pose("mvCarrier", mv.and_then(|m| m.carrier));
    s.flag("next", mv.is_some_and(|m| m.next.is_some()));
    s.flag("onWall", on_wall);
    s.flag("hanging", hanging);
    s.put3("wallNormal", wall_normal);
    s.put("holdLip", lip_y.unwrap_or(NAN));
    s.put3("flight", flight);
    s.put("grip", grip);
    s.put3("track", Some(track));
    s.put3("feet", Some(feet));
    let cm = cm.as_ref();
    s.put("cmSpeed", cm.map_or(NAN, |m| m.speed.unwrap_or(0.0)));
    s.put("cmSplit", cm.map_or(NAN, |m| m.split.unwrap_or(0.5)));
    s.put("cmTurn", cm.map_or(NAN, |m| m.turn.unwrap_or(0.0)));
    s.put("cmExit", cm.map_or(NAN, |m| if m.exit { 1.0 } else { 0.0 }));
    s.put("cmDur", cm.map_or(NAN, |m| m.dur));
    s.put3("cmWall", cm.and_then(|m| m.wall));
    s.put("events", events.len() as f64);
    for (i, e) in events.iter().enumerate() {
        let p = format!("ev{i}");
        let ty = match e.ty {
            EventType::Move => 0.0,
            EventType::Hold => 1.0,
            EventType::Release => 2.0,
            EventType::Launch => 3.0,
            EventType::GripLow => 4.0,
        };
        s.put(&format!("{p}type"), ty);
        s.put(&format!("{p}kind"), e.kind.map_or(NAN, kind_index));
        s.put(
            &format!("{p}mode"),
            e.mode
                .map_or(NAN, |m| if m == HoldMode::Hang { 0.0 } else { 1.0 }),
        );
        for (k, x) in [
            ("dur", e.dur),
            ("rise", e.rise),
            ("split", e.split),
            ("speed", e.speed),
            ("turn", e.turn),
            ("along", e.along),
            ("up", e.up),
        ] {
            s.put(&format!("{p}{k}"), x.unwrap_or(NAN));
        }
        s.put(&format!("{p}way0"), e.way.map_or(NAN, |w| w[0]));
        s.put(&format!("{p}way1"), e.way.map_or(NAN, |w| w[1]));
        s.put3(&format!("{p}normal"), e.normal);
        s.put3(&format!("{p}dir"), e.dir);
    }
    s
}

/// The JS's full states (MOTOR_FIXTURE_FULL=1), when written.
fn full() -> Option<Value> {
    let s = std::fs::read_to_string(format!("{DIR}carry-full/full.json")).ok()?;
    serde_json::from_str(&s).ok()
}

/// The first field that differs from the JS's full state, for the report.
fn first_diff(full: &Option<Value>, name: &str, frame: usize, st: &State) -> String {
    let Some(t) = full.as_ref().map(|f| &f[name]) else {
        return "(run MOTOR_FIXTURE_FULL=1 node conformance/carry.fixture.mjs for the fields)"
            .into();
    };
    let row = &t["frames"][frame];
    let names = if row["names"].is_array() {
        &row["names"]
    } else {
        &t["names"]
    };
    let want = row["v"].as_array().unwrap();
    for (i, (w, &g)) in want.iter().zip(&st.v).enumerate() {
        let w = from_hex(w);
        if w.to_bits() != g.to_bits() && !(w.is_nan() && g.is_nan()) {
            return format!("{}: {g:?} (JS {w:?})", names[i].as_str().unwrap_or("?"));
        }
    }
    if want.len() != st.v.len() {
        return format!(
            "{} numbers (JS {}): {:?}",
            st.v.len(),
            want.len(),
            st.names.get(want.len())
        );
    }
    "hash only".into()
}

#[test]
fn carry_on_posed_deck_matches_js_bit_for_bit() {
    let fx: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{DIR}carry/carry.json"))
            .expect("run node conformance/run-all.mjs"),
    )
    .unwrap();
    let full = full();
    let (mut frames, mut bad) = (0usize, Vec::new());
    for t in fx["traces"].as_array().unwrap() {
        let name = t["name"].as_str().unwrap();
        let ground = Rc::new(Cell::new([0.0f64; 3]));
        let pose = Rc::new(Cell::new(pose_at(0.0, [0.0; 3])));
        let mut c = Collider::new();
        let g = ground_tris();
        let gi: Vec<usize> = (0..g.len() / 3).collect();
        let gr = ground.clone();
        c.add_mesh_posed(
            "ground",
            &g,
            &gi,
            &IDENTITY,
            None,
            Some(Box::new(move || gr.get())),
            None,
            false,
        );
        let d = deck_tris();
        let di: Vec<usize> = (0..d.len() / 3).collect();
        let (pt, pr) = (pose.clone(), pose.clone());
        c.add_mesh_posed(
            "deck",
            &d,
            &di,
            &IDENTITY,
            None,
            Some(Box::new(move || pt.get().t)),
            Some(Box::new(move || Some(pr.get().r))),
            true,
        );
        let mut m = PlayerMotor::new(Stats {
            speed: 50.0,
            running: 30.0,
            swimming: 30.0,
            jump: None,
        });
        let mut climb = None;
        if let Some(ci) = t["climb"].as_object() {
            m = m.with_climbing();
            climb = Some(Climb {
                inputs: ClimbInputs {
                    climbing: ci["climbing"].as_f64().unwrap(),
                    luck: ci["luck"].as_f64().unwrap(),
                    khajiit: false,
                    enhanced: false,
                },
                rng: Rng::new(7),
            });
        }
        if let Some(pi) = t["parkour"].as_object() {
            m.parkour = Some(Box::new(Parkour(ParkourInputs {
                climbing: pi["climbing"].as_f64().unwrap(),
                jumping: pi["jumping"].as_f64().unwrap(),
                khajiit: false,
                enhanced: false,
                fatigue: 1.0,
                load: 0.0,
            })));
        }
        let start: Vec<f64> = t["start"]
            .as_array()
            .unwrap()
            .iter()
            .map(from_hex)
            .collect();
        m.place([start[0], start[1], start[2]]);
        let offset_at = t["offsetAt"].as_u64().unwrap() as usize;
        let hashes = t["hashes"].as_str().unwrap();
        let (mut base, mut tt) = ([0.0f64; 3], 0.0f64);
        let mut row: Vec<Value> = vec![Value::Null; 5];
        for (k, delta) in t["rows"].as_array().unwrap().iter().enumerate() {
            for kv in delta.as_array().unwrap().chunks(2) {
                row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
            }
            let dt = from_hex(&row[0]);
            tt += dt;
            let was = pose.get();
            pose.set(pose_at(tt, base));
            c.poses_moved();
            let p = of_f32(m.pos);
            let on_deck = m.grounded && m.ground_key.map(|k| c.key(k)) == Some("deck");
            let held = m.pk.wall.is_some() || m.pk.mv.is_some();
            if on_deck || m.climbing() || (held && k % 3 == 0) {
                let q = carried(p, &was, &pose.get());
                m.carry_by(&c, q[0] - p[0], q[1] - p[1], q[2] - p[2]);
                m.carry_turn(pose.get().a - was.a);
            }
            if k == offset_at {
                let mut gr = ground.get();
                for i in 0..3 {
                    base[i] += OFFSET[i];
                    gr[i] += OFFSET[i];
                }
                ground.set(gr);
                pose.set(pose_at(tt, base));
                c.poses_moved();
                m.offset_origin(OFFSET);
            }
            let input = Input::of(
                from_hex(&row[2]),
                from_hex(&row[3]),
                row[4].as_u64().unwrap() as u32,
            );
            let yaw = from_hex(&row[1]) + pose.get().a;
            match climb.as_mut() {
                Some(cd) => m.update_with(&c, dt, &input, yaw, 0.0, Some(cd)),
                None => m.update(&c, dt, &input, yaw, 0.0),
            }
            frames += 1;
            let st = state_of(&mut m, &c);
            if hash_of(&st.v) != hashes[k * 8..k * 8 + 8] {
                bad.push(format!(
                    "{name} frame {k}: {}",
                    first_diff(&full, name, k, &st)
                ));
                break;
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} traces differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(frames > 1500, "only {frames} frames");
    println!("carry: {frames} frames, 0 mismatches");
}
