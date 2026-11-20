//! Replays `conformance/mixed.fixture.mjs`: one motor built as the client scenes build it (the jump's boost, the Jump
//! spell, the pack's weight, a journey's pace, the classic climb's deps and the enhanced climb's), on a collider with a
//! ground height function, static meshes, a mover stood again each frame and a deck that rides a pose. The host feeds
//! the scenes' fields (the water of a dungeon and of the exterior, levitation, the slow fall, a freeze, a teleport, the
//! transport mode) and runs the camera as world.js does: the look filter, the head bob, the motor, the mover, the eye
//! and the climb's feel. Every frame's state is hashed (FNV-1a over the IEEE bits, as the fixture hashes it) and must
//! match the JS's. With `MOTOR_FIXTURE_FULL=1 node conformance/mixed.fixture.mjs` run first, a mismatch names the
//! first field that differs.
use dfo_motor::camera::bob::{BobFrame, HeadBobber};
use dfo_motor::camera::look::{FrameLook, LookFilter, LookSettings};
use dfo_motor::camera::Look;
use dfo_motor::client::TELEPORT_FREEZE_S;
use dfo_motor::climb::feel::{ClimbFeel, FeelOut};
use dfo_motor::climb::{ClimbDeps, ClimbInputs, EventType, HoldMode, MoveKind};
use dfo_motor::collider::Collider;
use dfo_motor::jsmath::{cos, sin};
use dfo_motor::motor::lane::{ParkourDeps, WallMode};
use dfo_motor::motor::{HeightAction, Input, PlayerMotor, Stats};
use dfo_motor::movers::{trs, Mover};
use dfo_motor::parkour::ParkourInputs;
use dfo_motor::ride::TransportMode;
use dfo_motor::terrain::HeightSource;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/");
const NAN: f64 = f64::NAN;

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex string"), 16).expect("hex"))
}
fn hexes(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(from_hex).collect()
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

/// FNV-1a 32 over a string's chars: the frame's deps calls.
fn fnv32(s: &str) -> f64 {
    let mut h = 0x811c_9dc5u32;
    for c in s.chars() {
        h = (h ^ c as u32).wrapping_mul(0x0100_0193);
    }
    h as f64
}

/// The fixture's xorshift128: the classic climb's rolls.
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

// ---- the world, as the fixture lays it ------------------------------------------------------------------------------
fn in_pool(x: f64, z: f64) -> bool {
    (-30.0..-20.0).contains(&x) && (-6.0..6.0).contains(&z)
}
fn in_lake(x: f64, z: f64) -> bool {
    (20.0..32.0).contains(&x) && (-12.0..-2.0).contains(&z)
}
struct Ground;
impl HeightSource for Ground {
    fn height_at(&self, x: f64, z: f64) -> f64 {
        if in_pool(x, z) {
            -3.0
        } else if z < -20.0 && x < 50.0 {
            0.3 * sin(x * 0.2) * (1.0 - cos((z + 20.0) * 0.25))
        } else {
            0.0
        }
    }
}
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
fn world_tris() -> Vec<f64> {
    let mut t = Vec::new();
    for (a, b) in [
        ([-2.0, -1.0, 10.0], [2.0, 6.0, 14.0]),
        ([8.0, -1.0, 10.0], [12.0, 2.3, 11.0]),
        ([16.0, -1.0, 10.0], [19.0, 1.4, 13.0]),
        ([20.0, -1.0, -14.0], [32.0, 3.0, -12.0]),
        ([-30.0, -3.5, 6.0], [-20.0, 0.4, 6.5]),
        ([-30.0, -3.5, -6.5], [-20.0, 0.4, -6.0]),
        ([-30.5, -3.5, -6.5], [-30.0, 0.4, 6.5]),
        ([-20.0, -3.5, -6.5], [-19.5, 0.4, 6.5]),
        ([40.0, -1.0, 0.0], [44.0, 3.0, 4.0]),
        ([40.0, -1.0, 7.0], [44.0, 3.0, 11.0]),
    ] {
        solid(&mut t, a, b);
    }
    t
}
fn deck_tris() -> Vec<f64> {
    let mut t = Vec::new();
    solid(&mut t, [-8.0, -0.5, -8.0], [8.0, 0.0, 8.0]);
    solid(&mut t, [-4.0, 0.0, 3.0], [4.0, 2.3, 4.0]);
    t
}

// ---- the deck's pose ------------------------------------------------------------------------------------------------
const VX: f64 = 0.6;
const VZ: f64 = 0.25;
const SPIN: f64 = 0.12;
const BOB: f64 = 0.04;
const DECK_Y: f64 = 0.5;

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

// ---- the host's state and the deps it hands the motor, logging each call -------------------------------------------
struct Host {
    pk: bool,
    travel: bool,
    weight: f64,
    ench: bool,
    slow: bool,
    lev: bool,
    climb: [f64; 2],
    calls: String,
    roll: Rng,
}
type Shared = Rc<RefCell<Host>>;

struct Climb(Shared);
impl ClimbDeps for Climb {
    fn inputs(&mut self) -> ClimbInputs {
        let mut h = self.0.borrow_mut();
        h.calls.push('I');
        ClimbInputs {
            climbing: h.climb[0],
            luck: h.climb[1],
            khajiit: false,
            enhanced: false,
        }
    }
    fn tally(&mut self) {
        self.0.borrow_mut().calls.push('Y');
    }
    fn say(&mut self, _line: &str) {
        self.0.borrow_mut().calls.push('S');
    }
    fn random(&mut self) -> f64 {
        let mut h = self.0.borrow_mut();
        h.calls.push('R');
        h.roll.next()
    }
    fn travelling(&mut self) -> bool {
        let mut h = self.0.borrow_mut();
        h.calls.push('T');
        h.travel
    }
}

struct Parkour(Shared);
impl ParkourDeps for Parkour {
    fn enabled(&mut self) -> bool {
        let mut h = self.0.borrow_mut();
        h.calls.push('e');
        h.pk
    }
    fn leap(&mut self) -> bool {
        self.0.borrow_mut().calls.push('l');
        true
    }
    fn inputs(&mut self) -> ParkourInputs {
        let mut h = self.0.borrow_mut();
        h.calls.push('i');
        ParkourInputs {
            climbing: 45.0,
            jumping: 40.0,
            khajiit: false,
            enhanced: false,
            fatigue: 1.0,
            load: h.weight / 120.0,
        }
    }
    fn tally(&mut self) {
        self.0.borrow_mut().calls.push('t');
    }
    fn say(&mut self, _line: &str) {
        self.0.borrow_mut().calls.push('s');
    }
    fn travelling(&mut self) -> bool {
        let mut h = self.0.borrow_mut();
        h.calls.push('T');
        h.travel
    }
    fn hold(&mut self) -> bool {
        self.0.borrow_mut().calls.push('h');
        false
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
    fn opt(&mut self, name: &str, x: Option<f64>) {
        self.put(name, x.unwrap_or(NAN));
    }
    fn put3(&mut self, name: &str, a: Option<[f64; 3]>) {
        for i in 0..3 {
            self.put(&format!("{name}{i}"), a.map_or(NAN, |a| a[i]));
        }
    }
}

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

/// What the camera host keeps between frames.
struct Camera {
    cam: Look,
    look: LookFilter,
    frame_look: FrameLook,
    bob: HeadBobber,
    bob_out: [f64; 2],
    feel: ClimbFeel,
    fx: FeelOut,
}

fn state_of(m: &mut PlayerMotor, c: &Collider, k: &Camera, calls: &str) -> State {
    let key_of = |b: Option<usize>| match b.map(|b| c.key(b)) {
        None => -1.0,
        Some("world") => 0.0,
        Some("deck") => 1.0,
        Some("act:0:lift") => 2.0,
        Some(_) => 3.0,
    };
    let mut s = State::default();
    s.put3("pos", Some(of_f32(m.pos)));
    s.put3("prevPos", Some(of_f32(m.prev_pos)));
    s.put("velY", m.vel_y);
    s.put("fallStart", m.fall_start);
    s.flag("grounded", m.grounded);
    s.put("groundedTime", m.grounded_time);
    s.flag("falling", m.falling);
    s.flag("jumping", m.jumping);
    s.flag("jumped", m.jumped);
    s.put("groundKey", key_of(m.ground_key));
    s.put("carriedYaw", m.ride.carried_yaw);
    s.put("airVelX", m.air_vel_x);
    s.put("airVelZ", m.air_vel_z);
    s.put("speed", m.speed);
    s.put("moveSpeed", m.move_speed);
    s.flag("running", m.is_running);
    s.flag("crouching", m.crouching);
    s.put(
        "heightAction",
        match m.height_action {
            None => -1.0,
            Some(HeightAction::Crouch) => 0.0,
            Some(HeightAction::Stand) => 1.0,
            Some(HeightAction::Mount) => 2.0,
            Some(HeightAction::Dismount) => 3.0,
            Some(HeightAction::Sink) => 4.0,
            Some(HeightAction::Unsink) => 5.0,
        },
    );
    s.put("heightTimer", m.height_timer);
    s.put("stepHit", m.step_hit_distance);
    s.flag("antiBump", m.anti_bump_in_range);
    s.flag("cancel", m.cancel_movement);
    s.put("freeze", m.client.freeze_motor);
    s.flag("swimming", m.swimming());
    s.flag("playerSwimming", m.is_player_swimming);
    s.opt("water", m.water_surface_y);
    s.flag("extWater", m.client.on_exterior_water);
    s.flag("sunk", m.client.sunk);
    s.flag("levitating", m.levitating());
    s.flag("slowFalling", m.client.slow_falling);
    s.flag("techFlight", m.client.tech_flight);
    s.put(
        "mode",
        match m.ride.mode {
            TransportMode::Foot => 0.0,
            TransportMode::Horse => 1.0,
            TransportMode::Cart => 2.0,
            TransportMode::Ship => 3.0,
            TransportMode::Dragon => 4.0,
        },
    );
    s.flag("riding", m.riding());
    s.put("alpha", m.alpha);
    s.put("acc", m.acc);
    let cl = m.climb.clone();
    let cl = cl.as_ref();
    s.flag("classic", cl.is_some_and(|c| c.is_climbing));
    s.flag("wasClimbing", cl.is_some_and(|c| c.was_climbing));
    s.flag("slipping", cl.is_some_and(|c| c.is_slipping));
    s.opt("startTimer", cl.map(|c| c.start_timer));
    s.opt("continueTimer", cl.map(|c| c.continue_timer));
    s.put3("climbWallDir", m.climb_wall_dir);
    s.flag("jumpLatch", m.pk.jump_latch);
    s.flag("leftWall", m.pk.left_wall);
    s.flag("pkOn", m.pk.on);
    s.put3("leap", m.pk.leap);
    s.opt("offEdge", m.pk.off_edge.map(|o| o.t));
    s.put("grip", m.pk.grip);
    s.put3("climbCarried", Some(m.pk.climb_carried));
    let w = m.pk.wall;
    s.flag("wall", w.is_some());
    s.flag("wallHang", w.is_some_and(|w| w.mode == WallMode::Hang));
    s.put3("wallN", w.map(|w| w.normal));
    s.opt("wallLip", w.and_then(|w| w.lip_y));
    s.put("wallKey", w.map_or(NAN, |w| key_of(w.key)));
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
    s.opt("mvT", mv.map(|m| m.t));
    s.put3("mvFrom", mv.map(|m| m.path.from));
    s.put3("mvUp", mv.map(|m| m.path.up));
    s.put3("mvTo", mv.map(|m| m.path.to));
    s.put("mvKey", mv.map_or(NAN, |m| key_of(m.key)));
    let events = m.pk.events.clone();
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
            ("speed", e.speed),
            ("along", e.along),
            ("up", e.up),
        ] {
            s.opt(&format!("{p}{k}"), x);
        }
    }
    s.put("camYaw", k.cam.yaw);
    s.put("camPitch", k.cam.pitch);
    s.put("lookYaw", k.look.residual_yaw);
    s.put("lookPitch", k.look.residual_pitch);
    s.put("lookTurn", k.look.turn_yaw);
    s.put("bobX", k.bob_out[0]);
    s.put("bobY", k.bob_out[1]);
    s.put("bobTimer", k.bob.timer);
    s.put3("bobOffset", Some(m.view.bob_offset));
    let eye = m.eye_at();
    s.put3("eyeAt", Some(eye));
    let feet = m.feet_at();
    s.put3("feetAt", Some(feet));
    s.put3("bodyFeet", Some(m.body_feet_at()));
    s.put("bodyYaw", m.body_yaw_for(k.cam.yaw));
    s.opt("eyeFeetY", m.view.eye_feet_y);
    s.opt("face", m.climb_facing());
    s.put("floorGap", m.climb_frame(c).floor_gap);
    s.put("fxPitch", k.fx.pitch);
    s.put("fxRoll", k.fx.roll);
    s.put3("fxEye", Some(k.fx.eye));
    s.put("fxFov", k.fx.fov);
    s.put("fxYaw", k.fx.yaw);
    s.put("calls", fnv32(calls));
    s
}

/// The JS's full states (MOTOR_FIXTURE_FULL=1), when written.
fn full() -> Option<Value> {
    let s = std::fs::read_to_string(format!("{DIR}mixed-full/full.json")).ok()?;
    serde_json::from_str(&s).ok()
}

/// The first field that differs from the JS's full state, for the report.
fn first_diff(full: &Option<Value>, name: &str, frame: usize, st: &State) -> String {
    let Some(t) = full.as_ref().map(|f| &f[name]) else {
        return "(run MOTOR_FIXTURE_FULL=1 node conformance/mixed.fixture.mjs for the fields)"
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

/// One trace replayed; answers its frame count, or the first frame and field that differ.
fn replay(t: &Value, scene: &Value, full: &Option<Value>) -> Result<usize, String> {
    let name = t["name"].as_str().unwrap();
    let deck_base = hexes(&scene["deckBase"]);
    let deck_base = [deck_base[0], deck_base[1], deck_base[2]];
    let pose = Rc::new(Cell::new(pose_at(0.0, deck_base)));
    let mut c = Collider::with_ground(Box::new(Ground));
    let w = world_tris();
    let wi: Vec<usize> = (0..w.len() / 3).collect();
    c.add_mesh("world", &w, &wi, &IDENTITY, None);
    let deck = t["deck"].as_bool().unwrap();
    if deck {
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
    }
    // the lift, as the ActionSystem holds it (its mesh in a Float32Array)
    let l = &scene["lift"];
    let positions: Vec<f64> = hexes(&l["tris"]).iter().map(|&v| v as f32 as f64).collect();
    let b = hexes(&l["base"]);
    let base = trs(b[0], b[1], b[2], b[3], b[4], b[5]);
    let (tr, ro) = (hexes(&l["translation"]), hexes(&l["rotation"]));
    let mut lift = Mover {
        key: l["key"].as_str().unwrap().to_string(),
        indices: (0..positions.len() / 3).collect(),
        positions,
        base,
        translation: [tr[0], tr[1], tr[2]],
        rotation: [ro[0], ro[1], ro[2]],
        t: 0.0,
        matrix: base,
    };
    lift.place(&mut c, Some(&base));
    let lift_duration = from_hex(&l["duration"]);
    let mut lift_state = "start".to_string();

    let climb = hexes(&t["climb"]);
    let host: Shared = Rc::new(RefCell::new(Host {
        pk: t["pk"].as_bool().unwrap(),
        travel: false,
        weight: 0.0,
        ench: false,
        slow: false,
        lev: false,
        climb: [climb[0], climb[1]],
        calls: String::new(),
        roll: Rng::new(11),
    }));
    let mut m = PlayerMotor::new(Stats {
        speed: 50.0,
        running: 40.0,
        swimming: 35.0,
        jump: Some(1.15),
    })
    .with_climbing();
    let h = host.clone();
    m.client.enhanced_jumping = Some(Box::new(move || h.borrow().ench));
    let h = host.clone();
    m.client.carried_weight = Some(Box::new(move || h.borrow().weight));
    m.parkour = Some(Box::new(Parkour(host.clone())));
    let mut climb_deps = Climb(host.clone());
    let start = hexes(&t["start"]);
    m.place([start[0], start[1], start[2]]);
    let mut k = Camera {
        cam: Look {
            yaw: from_hex(&t["face"]),
            pitch: 0.0,
        },
        look: LookFilter::default(),
        frame_look: FrameLook::default(),
        bob: HeadBobber::default(),
        bob_out: [0.0, 0.0],
        feel: ClimbFeel::new(),
        fx: FeelOut::default(),
    };
    let water = t["water"].as_str().map(str::to_string);
    let hashes = t["hashes"].as_str().unwrap();
    let ops = t["ops"].as_array().unwrap();
    let mut row: Vec<Value> = vec![Value::Null; 6];
    let mut tt = 0.0f64;
    let mut frames = 0;
    for (f, delta) in t["rows"].as_array().unwrap().iter().enumerate() {
        host.borrow_mut().calls.clear();
        for op in ops.iter().filter(|o| o[0].as_u64() == Some(f as u64)) {
            let n = |i: usize| from_hex(&op[i]);
            let mut h = host.borrow_mut();
            match op[1].as_str().unwrap() {
                "pk" => h.pk = n(2) != 0.0,
                "travel" => h.travel = n(2) != 0.0,
                "weight" => h.weight = n(2),
                "ench" => h.ench = n(2) != 0.0,
                "slow" => h.slow = n(2) != 0.0,
                "lev" => h.lev = n(2) != 0.0,
                "mode" => m.set_transport_mode(match op[2].as_str().unwrap() {
                    "Horse" => TransportMode::Horse,
                    _ => TransportMode::Foot,
                }),
                "go" => lift_state = op[2].as_str().unwrap().to_string(),
                "face" => {
                    k.cam.yaw = n(2);
                    k.cam.pitch = n(3);
                    k.look.settle();
                }
                "freeze" => m.client.freeze_motor = n(2),
                "tp" => {
                    m.client.freeze_motor = TELEPORT_FREEZE_S;
                    m.spawn(n(2), n(3), n(4));
                }
                o => panic!("op {o}"),
            }
        }
        for kv in delta.as_array().unwrap().chunks(2) {
            row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
        }
        let dt = from_hex(&row[0]);
        // the deck moves, and carries a body that stands on it
        tt += dt;
        if deck {
            let was = pose.get();
            pose.set(pose_at(tt, deck_base));
            c.poses_moved();
            let p = of_f32(m.pos);
            let on_deck = m.grounded && m.ground_key.map(|b| c.key(b)) == Some("deck");
            let held = m.pk.wall.is_some() || m.pk.mv.is_some();
            if on_deck || (held && f % 3 == 0) {
                let now = pose.get();
                let q = carried(p, &was, &now);
                m.carry_by(&c, q[0] - p[0], q[1] - p[1], q[2] - p[2]);
                m.carry_turn(now.a - was.a);
                k.cam.yaw += now.a - was.a;
            }
        }
        // the scene's fields
        {
            let h = host.borrow();
            m.client.slow_falling = h.slow;
            m.set_levitating(h.lev);
        }
        match water.as_deref() {
            Some("pool") => {
                let surf = in_pool(m.pos[0] as f64, m.pos[2] as f64).then_some(0.0);
                m.water_surface_y = surf;
                let swim = surf
                    .is_some_and(|s| m.pos[1] as f64 + m.height() / 2.0 + 50.0 * 0.025 - 0.95 < s);
                m.set_swimming(swim);
                m.is_player_swimming = swim;
            }
            Some("lake") => {
                m.client.on_exterior_water = in_lake(m.pos[0] as f64, m.pos[2] as f64);
                m.is_player_swimming = m.client.on_exterior_water || m.client.sunk;
            }
            _ => {}
        }
        // the frame as world.js runs it: the look, the bob, the motor, the movers, the eye, the climb's feel
        let (dyaw, dpitch) = (from_hex(&row[1]), from_hex(&row[2]));
        if dyaw != 0.0 || dpitch != 0.0 {
            k.look.add(dyaw, dpitch, &mut k.frame_look);
        }
        k.look.tick(dt, &mut k.cam, &LookSettings::default());
        let ms = m.move_speed;
        let bf = BobFrame {
            enabled: true,
            health: 1.0,
            paused: false,
            climbing: m.climbing(),
            grounded: m.grounded,
            swimming: m.is_player_swimming,
            running: m.is_running,
            crouching: m.crouching,
            riding: m.riding(),
            levitating: m.levitating(),
            velocity: if ms.is_nan() { 0.0 } else { ms },
            moving: (m.move_forward != 0.0 && !m.move_forward.is_nan())
                || (m.move_strafe != 0.0 && !m.move_strafe.is_nan()),
        };
        k.bob_out = k.bob.update(dt, &mut k.cam, &bf).offset;
        let (cy, sy) = (cos(k.cam.yaw), sin(k.cam.yaw));
        m.view.bob_offset = [cy * k.bob_out[0], k.bob_out[1], -sy * k.bob_out[0]];
        let input = Input::of(
            from_hex(&row[3]),
            from_hex(&row[4]),
            row[5].as_u64().unwrap() as u32,
        );
        m.update_with(
            &c,
            dt,
            &input,
            k.cam.yaw,
            k.cam.pitch,
            Some(&mut climb_deps),
        );
        let dir = match lift_state.as_str() {
            "forward" => 1.0,
            "reverse" => -1.0,
            _ => 0.0,
        };
        if dir != 0.0 && lift.tween(&mut c, dt, dir, lift_duration, Some(&mut m)) {
            lift_state = if dir > 0.0 { "end" } else { "start" }.to_string();
        }
        m.eye_at();
        let yaw = k.cam.yaw;
        k.fx = k.feel.update(dt, &m.climb_frame(&c), yaw);
        if k.fx.yaw != 0.0 && !k.fx.yaw.is_nan() {
            k.look.turn(k.fx.yaw, 0.0);
        }
        frames += 1;
        let calls = host.borrow().calls.clone();
        let st = state_of(&mut m, &c, &k, &calls);
        if hash_of(&st.v) != hashes[f * 8..f * 8 + 8] {
            return Err(format!(
                "{name} frame {f}: {}",
                first_diff(full, name, f, &st)
            ));
        }
    }
    Ok(frames)
}

#[test]
fn mixed_lanes_match_js_bit_for_bit() {
    let fx: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{DIR}mixed/mixed.json"))
            .expect("run node conformance/run-all.mjs"),
    )
    .unwrap();
    let full = full();
    let (mut frames, mut bad) = (0usize, Vec::new());
    for t in fx["traces"].as_array().unwrap() {
        match replay(t, &fx["scene"], &full) {
            Ok(n) => frames += n,
            Err(e) => bad.push(e),
        }
    }
    assert!(
        bad.is_empty(),
        "{} traces differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(frames > 5000, "only {frames} frames");
    println!("mixed: {frames} frames, 0 mismatches");
}
