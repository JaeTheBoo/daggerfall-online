//! Replays `conformance/terrain.fixture.mjs`: the exterior surface rules, the ground under the meshes (restFloor,
//! groundNormal, surfaceHit, the ground rays, a move over a height field) and a real PlayerMotor on synthetic terrain
//! through the client-only paths. Every row and every frame must hash to the JS's bits.
//!
//! The pure rows' inputs are drawn here from the same xorshift generator the fixture uses, so only a hash of each
//! row's outputs is committed. The fixture also writes the full rows and states to the git-ignored `terrain-full/`
//! folder; when it is there, a trace that parts from the JS names the fields that differ.
use dfo_motor::client::{Arena, MoveCap};
use dfo_motor::collider::Collider;
use dfo_motor::exterior::*;
use dfo_motor::jsmath::{cos, floor, sin};
use dfo_motor::motor::{HeightAction, Input, PlayerMotor, Stats};
use dfo_motor::terrain::HeightSource;
use serde_json::Value;
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex string"), 16).expect("hex"))
}

fn hex_vec(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(from_hex).collect()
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

// ---- the fixture's canon and hash ----------------------------------------------------------------------------------

/// One output value as the fixture's `canon` writes it.
enum C {
    F(f64),
    B(bool),
    S(String),
    Null,
}

impl From<f64> for C {
    fn from(v: f64) -> C {
        C::F(v)
    }
}
impl From<bool> for C {
    fn from(v: bool) -> C {
        C::B(v)
    }
}
impl From<i32> for C {
    fn from(v: i32) -> C {
        C::F(v as f64)
    }
}
impl<T: Into<C>> From<Option<T>> for C {
    fn from(v: Option<T>) -> C {
        v.map_or(C::Null, Into::into)
    }
}

fn canon(row: &[C]) -> String {
    row.iter()
        .map(|c| match c {
            C::F(v) if v.is_nan() => "nan".to_string(),
            C::F(v) => format!("{:016x}", v.to_bits()),
            C::B(b) => (if *b { "t" } else { "f" }).to_string(),
            C::S(s) => s.clone(),
            C::Null => "n".to_string(),
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn fnv(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
}

/// The fixture's xorshift128 on 32-bit words.
struct Rng([u32; 4]);

impl Rng {
    fn new(seed: i32) -> Rng {
        Rng([(123456789 ^ seed) as u32, 362436069, 521288629, 88675123])
    }
    fn next(&mut self) -> f64 {
        let [a, b, c, d] = self.0;
        let t = a ^ (a << 11);
        let next = (d ^ (d >> 19)) ^ (t ^ (t >> 8));
        self.0 = [b, c, d, next];
        next as f64 / 4294967296.0
    }
}

// ---- height fields ------------------------------------------------------------------------------------------------

/// The fixture's height field tree.
enum Field {
    Plane(f64, f64, f64),
    Sine(f64, f64, f64, f64),
    Steps(f64, f64, f64),
    Hole([f64; 5], Box<Field>),
    Sum(Box<Field>, Box<Field>),
}

impl Field {
    fn of(v: &Value) -> Field {
        let a = v.as_array().unwrap();
        let n = |i: usize| from_hex(&a[i]);
        match a[0].as_str().unwrap() {
            "plane" => Field::Plane(n(1), n(2), n(3)),
            "sine" => Field::Sine(n(1), n(2), n(3), n(4)),
            "steps" => Field::Steps(n(1), n(2), n(3)),
            "hole" => Field::Hole([n(1), n(2), n(3), n(4), n(5)], Box::new(Field::of(&a[6]))),
            "sum" => Field::Sum(Box::new(Field::of(&a[1])), Box::new(Field::of(&a[2]))),
            k => panic!("field {k}"),
        }
    }
    fn at(&self, x: f64, z: f64) -> f64 {
        match self {
            Field::Plane(a, b, c) => a * x + b * z + c,
            Field::Sine(amp, kx, kz, c) => c + amp * sin(x * kx) * cos(z * kz),
            Field::Steps(size, rise, c) => c + floor(x / size) * rise,
            Field::Hole([x0, x1, z0, z1, v], g) => {
                if x >= *x0 && x < *x1 && z >= *z0 && z < *z1 {
                    *v
                } else {
                    g.at(x, z)
                }
            }
            Field::Sum(g, h) => g.at(x, z) + h.at(x, z),
        }
    }
}

struct Ground {
    h: Field,
    s: Option<Field>,
}

impl HeightSource for Ground {
    fn height_at(&self, x: f64, z: f64) -> f64 {
        self.h.at(x, z)
    }
    fn surface_at(&self, x: f64, z: f64) -> f64 {
        self.s.as_ref().unwrap_or(&self.h).at(x, z)
    }
}

fn collider_of(scene: &Value) -> Collider {
    let mut c = Collider::with_ground(Box::new(Ground {
        h: Field::of(&scene["h"]),
        s: (!scene["s"].is_null()).then(|| Field::of(&scene["s"])),
    }));
    for b in scene["buckets"].as_array().unwrap() {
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

fn root() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/").to_string()
}

fn read(path: &str) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(path).expect("run node client-rs/conformance/run-all.mjs"),
    )
    .unwrap()
}

// ---- the pure rows ------------------------------------------------------------------------------------------------

fn water_code(w: ExteriorWater) -> f64 {
    match w {
        ExteriorWater::None => 0.0,
        ExteriorWater::Swimming => 1.0,
        ExteriorWater::WaterWalking => 2.0,
    }
}

/// Every section's output rows, drawn as the fixture draws its inputs.
fn pure_rows(scenes: &Value) -> Vec<(String, Vec<Vec<C>>)> {
    let mut out: Vec<(String, Vec<Vec<C>>)> = Vec::new();
    let mut rows = Vec::new();
    for t in -2..64 {
        rows.push(vec![
            on_shallow_water_tile(t).into(),
            on_path_tile(t).into(),
        ]);
    }
    out.push(("tiles".into(), rows));

    let mut rows = Vec::new();
    for t in 0..=255u8 {
        rows.push(vec![
            (convert_tile(t) as i32).into(),
            player_tile_map_index(Some(t)).into(),
            (WATER_MASK_TABLE[convert_tile(t) as usize] as i32).into(),
        ]);
    }
    rows.push(vec![player_tile_map_index(None).into()]);
    out.push(("bytes".into(), rows));

    let mut r = Rng::new(5);
    let mut rows = Vec::new();
    for k in 0..600 {
        let raw = if k < 256 {
            k as u8
        } else {
            floor(r.next() * 256.0) as u8
        };
        let mut feet = [r.next(), r.next()];
        if k % 7 == 0 {
            feet[0] = 0.0;
        }
        if k % 11 == 0 {
            feet[1] = 1.0;
        }
        let raw_in = (k % 50 != 49).then_some(raw);
        let feet_in = (k % 50 != 48).then_some(feet);
        rows.push(vec![feet_water_coverage(raw_in, feet_in).into()]);
    }
    out.push(("coverage".into(), rows));

    let mut r = Rng::new(6);
    let vals = [
        0.0,
        0.5,
        1.0,
        1.5,
        2.0,
        2.0000001,
        3.9,
        4.0,
        4.5,
        -0.1,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
    ];
    let pick = |r: &mut Rng| vals[floor(r.next() * vals.len() as f64) as usize];
    let mut rows = Vec::new();
    for k in 0..400 {
        let centre_y = (r.next() - 0.3) * 6.0;
        let terrain_y = if k % 9 == 0 {
            f64::NEG_INFINITY
        } else if k % 13 == 0 {
            f64::NAN
        } else {
            centre_y - pick(&mut r)
        };
        let mesh_dist = if k % 5 == 0 {
            f64::INFINITY
        } else {
            pick(&mut r)
        };
        let on_foot = r.next() < 0.6;
        let p = down_probe(centre_y, terrain_y, mesh_dist, ray_distance_for(on_foot));
        rows.push(vec![
            p.hit.into(),
            p.terrain.into(),
            p.static_geometry.into(),
            p.dist.into(),
        ]);
    }
    out.push(("probes".into(), rows));

    let mut rows = Vec::new();
    for on_ground in [false, true] {
        for t in -1..60 {
            for ww in [false, true] {
                for cov in [
                    None,
                    Some(0.0),
                    Some(0.25),
                    Some(0.5),
                    Some(0.75),
                    Some(1.0),
                ] {
                    rows.push(vec![
                        water_code(exterior_water_method(on_ground, t, ww, cov)).into(),
                        exterior_path_method(on_ground, t).into(),
                    ]);
                }
            }
        }
    }
    out.push(("water".into(), rows));

    let mut r = Rng::new(7);
    let mut rows = Vec::new();
    for _ in 0..400 {
        let inside = r.next() < 0.15;
        let raw = if r.next() < 0.1 {
            None
        } else {
            Some(floor(r.next() * 256.0) as u8)
        };
        let tile_index = if r.next() < 0.2 {
            Some(floor(r.next() * 60.0) as i32 - 1)
        } else {
            None
        };
        let ww = r.next() < 0.3;
        let probe = if r.next() < 0.15 {
            None
        } else {
            let terrain_y = if r.next() < 0.5 {
                1.0 - r.next() * 2.5
            } else {
                f64::NEG_INFINITY
            };
            let mesh_dist = if r.next() < 0.5 {
                r.next() * 3.0
            } else {
                f64::INFINITY
            };
            Some(down_probe(1.0, terrain_y, mesh_dist, WALKING_RAY_DISTANCE))
        };
        let feet = if r.next() < 0.2 {
            None
        } else {
            Some([r.next(), r.next()])
        };
        let s = exterior_surfaces(inside, raw, tile_index, ww, probe.as_ref(), feet);
        rows.push(vec![
            water_code(s.water).into(),
            s.path.into(),
            s.static_geometry.into(),
            s.on_ground.into(),
            s.tile_index.into(),
        ]);
    }
    out.push(("surfaces".into(), rows));

    let mut rows = Vec::new();
    for was in [false, true] {
        for sunk in [false, true] {
            for unsunk in [false, true] {
                for t in [-1, 0, 1, 5] {
                    rows.push(vec![
                        exterior_swim_latch(was, t).into(),
                        exterior_swimming(was, sunk, unsunk, t).into(),
                    ]);
                }
            }
        }
    }
    out.push(("swim".into(), rows));

    // the scenes in the fixture's order
    for name in [
        "flat", "slope", "steep", "hills", "steps", "cliff", "bridge", "ramp",
    ] {
        let scene = &scenes[name];
        let c = collider_of(scene);
        let h = Field::of(&scene["h"]);
        let mut r = Rng::new(name.len() as i32 * 31 + 7);
        let mut rest = Vec::new();
        for _ in 0..120 {
            let x = (r.next() - 0.5) * 24.0;
            let z = (r.next() - 0.5) * 24.0;
            let n = c.ground_normal(x, z);
            rest.push(vec![
                c.rest_floor(x, z).into(),
                n[0].into(),
                n[1].into(),
                n[2].into(),
                c.ground_at(x, z).into(),
            ]);
        }
        let mut hit = Vec::new();
        for k in 0..120 {
            let o = [
                (r.next() - 0.5) * 20.0,
                (r.next() - 0.3) * 8.0,
                (r.next() - 0.5) * 20.0,
            ];
            let a = r.next() * std::f64::consts::PI * 2.0;
            let e = (r.next() - 0.7) * 2.6;
            let d = if k % 4 == 0 {
                [0.0, -1.0, 0.0]
            } else {
                [cos(e) * sin(a), sin(e), cos(e) * cos(a)]
            };
            let max = [0.5, 2.5, 8.0, 30.0][k % 4];
            let s = c.surface_hit(o, d, max, false);
            let mut row: Vec<C> = vec![
                s.dist.into(),
                s.bucket.map_or(C::Null, |b| C::S(c.key(b).to_string())),
            ];
            match s.normal {
                Some(n) => row.extend(n.map(C::F)),
                None => row.push(C::Null),
            }
            row.push(c.ground_hit(o, d, max).into());
            row.push(c.ray_hit(o, d, max).into());
            hit.push(row);
        }
        let mut moves = Vec::new();
        for k in 0..150 {
            let mut feet = [(r.next() - 0.5) * 16.0, 0.0, (r.next() - 0.5) * 16.0];
            let f = h.at(feet[0], feet[2]);
            feet[1] = (if f.is_finite() { f } else { 0.0 }) + (r.next() - 0.3) * 1.5;
            let span = if k % 5 == 0 { 3.0 } else { 0.4 };
            let dx = (r.next() - 0.5) * span;
            let dz = (r.next() - 0.5) * span;
            let dy = [0.0, 0.0, -0.05, -0.3, 0.08, -2.0][k % 6];
            let height = [1.8, 0.9, 0.3, 1.52][k % 4];
            let snap = k % 3 != 0;
            let o = c.move_feet(&mut feet, dx, dy, dz, height, snap);
            let mut row: Vec<C> = feet.map(C::F).into_iter().collect();
            row.push(o.grounded.into());
            row.push(o.hit_ceiling.into());
            row.push(o.ground_key.map_or(C::Null, |b| C::S(c.key(b).to_string())));
            moves.push(row);
        }
        out.push((format!("{name}.rest"), rest));
        out.push((format!("{name}.hit"), hit));
        out.push((format!("{name}.move"), moves));
    }
    out
}

#[test]
fn exterior_and_ground_match_js_bit_for_bit() {
    let root = root();
    let want = read(&format!("{root}terrain/pure.json"));
    let scenes = read(&format!("{root}terrain/traces.json"))["scenes"].clone();
    let (mut rows, mut bad) = (0usize, Vec::new());
    let sections = pure_rows(&scenes);
    assert_eq!(sections.len(), want.as_object().unwrap().len());
    for (name, got) in &sections {
        let w = want[name.as_str()]
            .as_array()
            .unwrap_or_else(|| panic!("{name}"));
        assert_eq!(got.len(), w.len(), "{name}: row count");
        for (k, (g, w)) in got.iter().zip(w).enumerate() {
            rows += 1;
            let c = canon(g);
            if fnv(&c) != w.as_str().unwrap() {
                bad.push(format!("{name} row {k}: got {c}"));
            }
        }
    }
    println!("terrain pure: {rows} rows");
    assert!(
        bad.is_empty(),
        "{} rows part from the JS (full rows: conformance/fixtures/terrain-full/pure.json):\n{}",
        bad.len(),
        bad[..bad.len().min(30)].join("\n")
    );
    assert!(rows >= 5000, "too few rows: {rows}");
}

// ---- the motor ----------------------------------------------------------------------------------------------------

/// The fixture's host: what its closures read.
struct Host {
    weight: Rc<Cell<f64>>,
    ench: Rc<Cell<bool>>,
}

fn answer(v: f64) -> Option<dfo_motor::client::Answer> {
    Some(Box::new(move || v))
}

fn mods(m: &mut PlayerMotor, name: &str) {
    let mods = &mut m.client.mods;
    match name {
        "run" => {
            mods.register_run("fleet", answer(1.07));
            mods.register_run("odd", answer(f64::NAN));
            mods.register_run("slow", answer(0.9));
        }
        "foot" => mods.register_foot("cell", answer(0.6)),
        "cap" => mods.register_cap(
            "pvp",
            Some(Box::new(|| {
                Some(MoveCap {
                    mps: 3.1,
                    jump: 0.8,
                })
            })),
        ),
        "fly" => {
            mods.register_fly("dragon", answer(2.5));
            mods.register_fly_sink("winded", answer(0.3));
            mods.register_fly_sink("none", answer(-1.0));
        }
        "hold" => mods.register_fly_hold(Some(Box::new(|| Some(0.4)))),
        "clear" => {
            for k in ["fleet", "odd", "slow"] {
                mods.register_run(k, None);
            }
            mods.register_foot("cell", None);
            mods.register_cap("pvp", None);
            mods.register_fly("dragon", None);
            mods.register_fly_sink("winded", None);
            mods.register_fly_sink("none", None);
            mods.register_fly_hold(None);
        }
        k => panic!("mods {k}"),
    }
}

fn v3(v: &Value) -> [f64; 3] {
    let a = hex_vec(v);
    [a[0], a[1], a[2]]
}

/// One host op; returns what the JS op returned, in the fixture's encoding.
fn op(
    m: &mut PlayerMotor,
    host: &Host,
    snap: &mut Option<dfo_motor::client::FallSnapshot>,
    kind: &str,
    v: &[Value],
) -> Value {
    let n = |i: usize| from_hex(&v[i]);
    let on = |i: usize| n(i) != 0.0;
    let hex = |x: f64| Value::String(format!("{:016x}", x.to_bits()));
    match kind {
        "time" => m.client.time_scale = n(0),
        "slow" => m.client.slow_falling = on(0),
        "ench" => host.ench.set(on(0)),
        "lev" => m.set_levitating(on(0)),
        "para" => m.client.paralyzed = on(0),
        "ww" => m.client.water_walking = on(0),
        "ext" => m.client.on_exterior_water = on(0),
        "ips" => m.is_player_swimming = on(0),
        "swim" => m.set_swimming(on(0)),
        "water" => m.water_surface_y = (!v[0].is_null()).then(|| n(0)),
        "weight" => host.weight.set(n(0)),
        "scale" => m.client.swim_speed_scale = n(0),
        "lme" => m.client.levitate_motor_enabled = on(0),
        "freeze" => m.client.freeze_motor = n(0),
        "push" => m.blow_push(n(0), n(1)),
        "rattle" => m.blow_rattle(n(0), n(1)),
        "down" => return Value::Bool(m.blow_knock_down(n(0), n(1))),
        "tech" => return Value::Bool(m.technique_launch(v3(&v[0]), n(1), n(2))),
        "arena" => {
            m.client.arena = Some(Arena {
                centre: v3(&v[0]),
                radius: n(1),
                ceil_above: if n(2).is_finite() { n(2) } else { f64::NAN },
                clamp: None,
            })
        }
        "clamp" => {
            let edge = n(1);
            m.client.arena = Some(Arena {
                centre: v3(&v[0]),
                radius: 1.0,
                ceil_above: f64::NAN,
                clamp: Some(Box::new(move |p, rad| {
                    (p[0] > edge - rad).then_some([edge - rad, p[2]])
                })),
            })
        }
        "arenaOff" => m.client.arena = None,
        "origin" => m.offset_origin(v3(&v[0])),
        "mods" => mods(m, v[0].as_str().unwrap()),
        "autorunStop" => m.stop_autorun(),
        "unsink" => m.force_unsink(),
        "stand" => m.force_stand(),
        "hold" => m.hold_frame(),
        "snap" => {
            *snap = m.fall_snapshot();
            return snap.map_or(Value::Null, |s| {
                Value::Array(vec![hex(s.above), hex(s.vel_y)])
            });
        }
        "spawn" => {
            let p = v3(&v[0]);
            m.spawn(p[0], p[1], p[2]);
        }
        "restore" => m.restore_fall(*snap),
        k => panic!("op {k}"),
    }
    Value::Null
}

/// The motor's state in the fixture's field order.
fn state(m: &PlayerMotor, c: &Collider, afloat: bool) -> (Vec<f64>, u32, u8, Option<String>) {
    let p = |v: f32| v as f64;
    let cl = &m.client;
    let ta = m.travel_at(None);
    let press = cl.slow_press.unwrap_or([0.0, 0.0]);
    let f = vec![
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
        m.eye()[1],
        m.height(),
        m.down_eye(),
        cl.push_x,
        cl.push_z,
        cl.rattle_left,
        cl.down_left,
        cl.freeze_motor,
        cl.cam_from,
        cl.cam_to,
        cl.slow_held,
        press[0],
        press[1],
        cl.origin[0],
        cl.origin[1],
        cl.origin[2],
        ta[0],
        ta[1],
        ta[2],
    ];
    let flags = [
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
        m.moving_less_than_half_speed,
        m.standing,
        m.anti_bump_in_range,
        m.jumped,
        m.levitating(),
        cl.sunk,
        cl.toggle_sink,
        cl.tech_flight,
        cl.on_exterior_water,
        cl.display_afloat_message,
        m.autorun,
        m.toggle_run,
        cl.arena.is_some(),
        afloat,
    ];
    let b = flags
        .iter()
        .enumerate()
        .fold(0u32, |s, (i, &v)| s | ((v as u32) << i));
    let h = match m.height_action {
        None => 0,
        Some(HeightAction::Crouch) => 1,
        Some(HeightAction::Stand) => 2,
        Some(HeightAction::Sink) => 3,
        Some(HeightAction::Unsink) => 4,
        // the fixture throws on an action it does not code, so these never match a recorded frame
        Some(_) => 99,
    };
    (f, b, h, m.ground_key.map(|k| c.key(k).to_string()))
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// The full fixture's state at `frame` of trace `t`, rebuilt from its change lists.
fn full_state(full: &Value, t: usize, frame: usize, nf: usize) -> (Vec<f64>, u64, u64, Value) {
    let states = full["traces"][t]["states"].as_array().unwrap();
    let (mut f, mut b, mut h, mut g) = (vec![0.0; nf], 0, 0, Value::Null);
    for s in &states[..=frame] {
        for ch in s["c"].as_array().unwrap() {
            f[ch[0].as_u64().unwrap() as usize] = from_hex(&ch[1]);
        }
        if let Some(v) = s.get("b") {
            b = v.as_u64().unwrap();
        }
        if let Some(v) = s.get("h") {
            h = v.as_u64().unwrap();
        }
        if let Some(v) = s.get("g") {
            g = v.clone();
        }
    }
    (f, b, h, g)
}

#[test]
fn motor_on_terrain_matches_js_bit_for_bit() {
    let root = root();
    let fx = read(&format!("{root}terrain/traces.json"));
    let full_path = format!("{root}terrain-full/traces.json");
    let full = std::path::Path::new(&full_path)
        .exists()
        .then(|| read(&full_path));
    let fields: Vec<String> = fx["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    let bools: Vec<String> = fx["bools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    let mut colliders: HashMap<String, Collider> = HashMap::new();
    let (mut traces, mut frames, mut bad) = (0usize, 0usize, Vec::new());
    for (ti, t) in fx["traces"].as_array().unwrap().iter().enumerate() {
        let name = t["name"].as_str().unwrap();
        let scene = t["scene"].as_str().unwrap();
        let c = colliders
            .entry(scene.to_string())
            .or_insert_with(|| collider_of(&fx["scenes"][scene]));
        let st = &t["stats"];
        let mut m = PlayerMotor::new(Stats {
            speed: st["speed"].as_f64().unwrap(),
            running: st["running"].as_f64().unwrap(),
            swimming: st["swimming"].as_f64().unwrap_or(0.0),
            jump: st["jump"].as_f64(),
        });
        let host = Host {
            weight: Rc::new(Cell::new(0.0)),
            ench: Rc::new(Cell::new(false)),
        };
        let (w, e) = (host.weight.clone(), host.ench.clone());
        m.client.carried_weight = Some(Box::new(move || w.get()));
        m.client.enhanced_jumping = Some(Box::new(move || e.get()));
        let start = hex_vec(&t["start"]);
        m.place([start[0], start[1], start[2]]);
        let mut snap = None;
        let mut row: Vec<Value> = vec![Value::Null; 6];
        traces += 1;
        let ops = t["ops"].as_array().unwrap();
        for (i, (delta, want)) in t["frames"]
            .as_array()
            .unwrap()
            .iter()
            .zip(t["hashes"].as_array().unwrap())
            .enumerate()
        {
            let mut op_bad = None;
            for o in ops.iter().filter(|o| o[0].as_u64() == Some(i as u64)) {
                let kind = o[1].as_str().unwrap();
                let ret = op(&mut m, &host, &mut snap, kind, o[2].as_array().unwrap());
                if ret != o[3] {
                    op_bad = Some(format!("op {kind} returned {ret} want {}", o[3]));
                }
            }
            for kv in delta.as_array().unwrap().chunks(2) {
                row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
            }
            let input = Input::of(
                from_hex(&row[3]),
                from_hex(&row[4]),
                row[5].as_u64().unwrap() as u32,
            );
            let ww = m.client.water_walking;
            m.update(
                c,
                from_hex(&row[0]),
                &input,
                from_hex(&row[1]),
                from_hex(&row[2]),
            );
            let afloat = m.afloat_message_step(ww);
            frames += 1;
            let (f, b, h, g) = state(&m, c, afloat);
            let mut canon_row: Vec<C> = f.iter().map(|&v| C::F(v)).collect();
            canon_row.push(C::F(b as f64));
            canon_row.push(C::F(h as f64));
            canon_row.push(g.clone().map_or(C::Null, C::S));
            if op_bad.is_none() && fnv(&canon(&canon_row)) == want.as_str().unwrap() {
                continue;
            }
            let mut diffs: Vec<String> = op_bad.into_iter().collect();
            if let Some(full) = &full {
                let (wf, wb, wh, wg) = full_state(full, ti, i, fields.len());
                for (k, (&g, &w)) in f.iter().zip(&wf).enumerate() {
                    if !same(g, w) {
                        diffs.push(format!(
                            "{} got {g:?} ({:016x}) want {w:?} ({:016x})",
                            fields[k],
                            g.to_bits(),
                            w.to_bits()
                        ));
                    }
                }
                for (k, name) in bools.iter().enumerate() {
                    if (b as u64 >> k) & 1 != (wb >> k) & 1 {
                        diffs.push(format!(
                            "{name} got {} want {}",
                            (b >> k) & 1,
                            (wb >> k) & 1
                        ));
                    }
                }
                if h as u64 != wh {
                    diffs.push(format!("heightAction got {h} want {wh}"));
                }
                if g.as_deref() != wg.as_str() {
                    diffs.push(format!("groundKey got {g:?} want {wg}"));
                }
            }
            bad.push(format!("{name} frame {i}: {}", diffs.join("; ")));
            break;
        }
    }
    println!("terrain motor: {traces} traces, {frames} frames");
    assert!(
        bad.is_empty(),
        "{} traces part from the JS:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(
        traces >= 13 && frames >= 4500,
        "too few frames: {traces} traces, {frames} frames"
    );
}
