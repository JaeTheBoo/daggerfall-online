//! Holds `dfo_motor::parkour` to the JS (src/player/parkour.js): the chains `conformance/parkour.fixture.mjs` ran over
//! synthetic geometry - every sensor and plan, each answer's numbers as IEEE hex - hashed whole and compared.
use dfo_motor::collider::Collider;
use dfo_motor::parkour::{self as p, Grip, Ledge, Move, Opts};
use serde_json::{json, Map, Value};

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex string"), 16).expect("hex"))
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

pub fn collider_of(buckets: &Value) -> Collider {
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

fn fnv64(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
}

/// The fixture's canonical text: keys sorted, no spaces (strings here are plain ASCII).
fn canon(v: &Value) -> String {
    match v {
        Value::Array(a) => format!("[{}]", a.iter().map(canon).collect::<Vec<_>>().join(",")),
        Value::Object(o) => {
            let mut keys: Vec<&String> = o.keys().collect();
            keys.sort();
            let body: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", Value::String((*k).clone()), canon(&o[*k])))
                .collect();
            format!("{{{}}}", body.join(","))
        }
        _ => v.to_string(),
    }
}

/// The first place two encoded answers part, as a path.
fn first_diff(a: &Value, b: &Value, path: &str) -> Option<String> {
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            let mut keys: Vec<&String> = x.keys().chain(y.keys()).collect();
            keys.sort();
            keys.dedup();
            keys.into_iter().find_map(|k| {
                let n = Value::Null;
                first_diff(
                    x.get(k).unwrap_or(&n),
                    y.get(k).unwrap_or(&n),
                    &format!("{path}.{k}"),
                )
            })
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() => x
            .iter()
            .zip(y)
            .enumerate()
            .find_map(|(i, (p, q))| first_diff(p, q, &format!("{path}[{i}]"))),
        _ if a == b => None,
        _ => Some(format!("{path}: got {a} want {b}")),
    }
}

fn h(x: f64) -> Value {
    Value::String(format!("{:016x}", x.to_bits()))
}
fn v3(a: [f64; 3]) -> Value {
    json!([h(a[0]), h(a[1]), h(a[2])])
}
fn key(c: &Collider, k: Option<usize>) -> Value {
    k.map_or(Value::Null, |k| Value::String(c.key(k).to_string()))
}
fn opt<T>(x: Option<T>, f: impl FnOnce(T) -> Value) -> Value {
    x.map_or(Value::Null, f)
}

fn ledge_out(c: &Collider, l: &Result<Ledge, &str>) -> Value {
    match l {
        Err(why) => json!({ "why": why }),
        Ok(l) => json!({
            "lipY": h(l.lip_y), "rise": h(l.rise), "normal": v3(l.normal), "into": v3(l.into), "face": v3(l.face),
            "depth": opt(l.depth, h), "faceKey": key(c, l.face_key),
            "mantle": opt(l.mantle, |m| json!({ "up": v3(m.up), "top": v3(m.top), "crouch": m.crouch, "split": h(m.split),
                "arc": h(m.arc), "key": key(c, m.key) })),
            "why": l.why, "crest": l.crest,
        }),
    }
}
fn over_out(c: &Collider, o: Option<p::Over>) -> Value {
    opt(
        o,
        |o| json!({ "up": v3(o.up), "over": v3(o.over), "depth": h(o.depth), "floorY": h(o.floor_y), "key": key(c, o.key) }),
    )
}
fn grip_out(c: &Collider, g: Option<&Grip>) -> Value {
    opt(g, |g| {
        json!({ "lipY": h(g.lip_y), "normal": v3(g.normal), "face": v3(g.face), "feet": v3(g.feet), "key": key(c, g.key),
            "eave": g.eave })
    })
}
fn move_out(c: &Collider, m: Option<&Move>) -> Value {
    opt(m, |m| {
        json!({
            "kind": m.kind.name(), "from": v3(m.path.from), "up": v3(m.path.up), "to": v3(m.path.to), "split": h(m.path.split),
            "arc": h(m.path.arc), "dur": h(m.dur), "crouch": m.crouch, "stand": m.stand,
            "exit": opt(m.exit, |e| json!([h(e[0]), h(e[1])])), "exitVy": h(m.exit_vy),
            "hang": opt(m.hang, |hg| json!({ "normal": v3(hg.normal), "lipY": h(hg.lip_y) })),
            "wall": opt(m.wall, v3), "bill": m.bill, "key": key(c, m.key), "next": move_out(c, m.next.as_deref()),
        })
    })
}
fn move_ride(c: &Collider, m: &Move) -> Value {
    let pts: Vec<Value> = [0.0, 0.1, 0.37, 0.5, 0.8, 1.0, 1.3]
        .iter()
        .map(|&t| v3(p::move_point(&m.path, t)))
        .collect();
    let mut copy = m.clone();
    p::offset_move(&mut copy, [0.25, -1.5, 3.75]);
    let mut c2 = m.clone();
    let (co, si) = (dfo_motor::jsmath::cos(0.3), dfo_motor::jsmath::sin(0.3));
    p::carry_move(
        &mut c2,
        &p::Pose {
            t: [1.0, 0.5, -2.0],
            r: None,
        },
        &p::Pose {
            t: [1.2, 0.4, -2.3],
            r: Some([co, 0.0, -si, 0.0, 1.0, 0.0, si, 0.0, co]),
        },
    );
    json!({ "pts": pts, "offset": move_out(c, Some(&copy)), "carried": move_out(c, Some(&c2)) })
}

fn opts(low: f64, high: f64, height: f64, footing: bool) -> Opts {
    Opts {
        low,
        high,
        radius: 0.35,
        stand: 1.8,
        crouch: 0.9,
        height,
        footing,
    }
}

/// parkour.fixture.mjs `chain`, call for call.
fn chain(c: &Collider, feet: [f64; 3], dir: [f64; 3], o: &Opts, skill: f64, jumping: f64) -> Value {
    let mut out = Map::new();
    let mut put = |k: &str, v: Value| {
        out.insert(k.to_string(), v);
    };
    let l = p::sense_ledge(c, feet, dir, o);
    put("ledge", ledge_out(c, &l));
    if let Ok(l) = &l {
        let vault = p::sense_vault(c, feet, l, o);
        let over = p::sense_over(c, feet, l, o, p::PARKOUR_OVER_DROP);
        let over2 = p::sense_over(c, feet, l, o, p::PARKOUR_HANG_DROP + p::PARKOUR_VAULT_CLEAR);
        let oh = p::sense_over_hang(c, feet, l, o);
        put("vault", over_out(c, vault));
        put("over", over_out(c, over));
        put("over2", over_out(c, over2));
        put(
            "overHang",
            opt(
                oh,
                |oh| json!({ "up": v3(oh.up), "over": v3(oh.over), "grip": grip_out(c, Some(&oh.grip)) }),
            ),
        );
        if let Some(m) = p::plan_mantle(feet, l, skill) {
            put("mantle", move_out(c, Some(&m)));
            put("mantleRide", move_ride(c, &m));
        }
        if let Some(ov) = &over {
            put(
                "clamber",
                move_out(c, Some(&p::plan_clamber(feet, l, ov, skill))),
            );
        }
        if let Some(v) = &vault {
            put(
                "vaultMove",
                move_out(c, Some(&p::plan_vault(feet, l, v, jumping, 2.75))),
            );
            put(
                "vaultSlow",
                move_out(c, Some(&p::plan_vault(feet, l, v, jumping, 0.0))),
            );
        }
        if let Some(oh) = &oh {
            let m = p::plan_over_hang(feet, l, oh, skill);
            put("overHangMove", move_out(c, Some(&m)));
            put("overHangRide", move_ride(c, &m));
        }
        let g = p::sense_grip(c, l.face, l.normal, l.lip_y, o, true, true);
        put("grip", grip_out(c, g.as_ref()));
        put(
            "gripPlain",
            grip_out(
                c,
                p::sense_grip(c, l.face, l.normal, l.lip_y, o, false, false).as_ref(),
            ),
        );
        if let Some(g) = &g {
            put("catchClear", Value::Bool(p::catch_clear(c, feet, g, 1.8)));
            let m = p::plan_catch(feet, g);
            put("catch", move_out(c, Some(&m)));
            put("catchRide", move_ride(c, &m));
            put("moveClear", Value::Bool(p::move_clear(c, &m, 0.9)));
            put(
                "eaveLedge",
                ledge_out(c, &Ok(p::sense_eave_ledge(c, g.feet, g, o))),
            );
            put("hang", hang_chain(c, g, skill, jumping));
        }
    }
    put(
        "eaveAhead",
        grip_out(c, p::sense_eave_ahead(c, feet, dir, o).as_ref()),
    );
    let run = p::sense_wall_run(
        c,
        feet,
        dir,
        p::wall_run_height(skill, jumping),
        o.high + p::PARKOUR_AIR_REACH,
        o,
    );
    put(
        "wallRun",
        opt(run.as_ref(), |r| {
            json!({ "up": v3(r.up), "to": v3(r.to), "grip": grip_out(c, r.grip.as_ref()), "normal": v3(r.normal),
                "key": key(c, r.key) })
        }),
    );
    if let Some(r) = &run {
        put("wallRunMove", move_out(c, Some(&p::plan_wall_run(feet, r))));
    }
    put(
        "drop",
        Value::Bool(p::sense_drop(c, feet, dir, 0.35, p::PARKOUR_RUNLEAP_EDGE)),
    );
    let contact = |reach: f64| {
        opt(
            p::wall_contact(c, feet, dir, o.height, 0.35, reach),
            |w| json!({ "dist": h(w.dist), "normal": v3(w.normal), "key": key(c, w.key) }),
        )
    };
    put(
        "contact",
        json!([contact(p::PARKOUR_CONTACT), contact(p::PARKOUR_WALL_REACH)]),
    );
    let e = p::sense_edge(c, feet, dir, o);
    put("edge", grip_out(c, e.as_ref()));
    if let Some(g) = &e {
        put("lower", move_out(c, Some(&p::plan_lower(feet, g, skill))));
    }
    put(
        "fits",
        json!([
            p::capsule_fits(c, feet, 1.8),
            p::capsule_fits(c, feet, 0.9),
            p::bands_clear(c, feet, 1.8)
        ]),
    );
    Value::Object(out)
}

/// parkour.fixture.mjs `hangChain`.
fn hang_chain(c: &Collider, g: &Grip, skill: f64, jumping: f64) -> Value {
    let o = opts(0.0, 0.0, 1.8, false);
    let n = g.normal;
    let back = 0.35 + p::PARKOUR_HANG_GAP;
    let face = [g.feet[0] - n[0] * back, 0.0, g.feet[2] - n[2] * back];
    let along: Vec<Value> = [-0.6, -0.2, 0.15, 0.5, 1.1]
        .iter()
        .map(|&d| {
            let at = [face[0] - n[2] * d, 0.0, face[2] + n[0] * d];
            json!([
                grip_out(c, p::sense_grip(c, at, n, g.lip_y, &o, true, true).as_ref()),
                grip_out(
                    c,
                    p::sense_grip(c, at, n, g.lip_y, &o, false, true).as_ref()
                )
            ])
        })
        .collect();
    let mid = [
        g.feet[0] + n[0] * 0.3,
        g.feet[1] + 0.05,
        g.feet[2] + n[2] * 0.3,
    ];
    let corner = p::plan_corner(g.feet, mid, g, skill, 117.0);
    let held = p::Held {
        face: [face[0], g.lip_y, face[2]],
        normal: n,
        lip_y: g.lip_y,
        feet: g.feet,
    };
    let leap = |way: p::LeapWay, reach: f64, side: f64| {
        opt(
            p::sense_leap_hold(c, g.feet, &held, way, reach, &o, side),
            |lh| {
                json!({ "grip": grip_out(c, Some(&lh.grip)), "up": v3(lh.up), "split": h(lh.split),
                    "move": move_out(c, Some(&p::plan_leap(g.feet, &lh, jumping))) })
            },
        )
    };
    let wall_above = p::wall_contact(
        c,
        [g.feet[0], g.lip_y + p::PARKOUR_LIP_FOLLOW, g.feet[2]],
        [-n[0], 0.0, -n[2]],
        1.8,
        0.35,
        p::PARKOUR_WALL_REACH,
    )
    .is_some();
    json!({
        "along": along,
        "corner": move_out(c, Some(&corner)),
        "leapUp": leap(p::LeapWay::Up, p::leap_up_reach(jumping), 0.0),
        "leapRight": leap(p::LeapWay::Side, p::leap_side_reach(jumping), 1.0),
        "leapLeft": leap(p::LeapWay::Side, p::leap_side_reach(jumping), -1.0),
        "wallAbove": wall_above,
        "crest": opt(p::crest_top(c, [g.feet[0], 0.0, g.feet[2]], [-n[0], 0.0, -n[2]], back, g.lip_y - 0.1, g.lip_y + 0.1), h),
    })
}

fn laws(s: f64, t: f64) -> (Vec<f64>, Vec<f64>) {
    let (eo, eu) = p::eject_launch(s);
    let (ra, ru) = p::run_leap_launch(s, 20.0 - t);
    let out = vec![
        p::parkour_reach(s, t),
        p::parkour_catch_hold(s),
        p::grip_seconds(s, t),
        p::shimmy_speed(s, s),
        p::free_climb_speed(4.2 + t, s, t > 0.5, s),
        p::free_start_seconds(s),
        p::mantle_duration(t * 2.0 - 0.5, s),
        p::vault_duration(t * 2.0 - 0.5, s),
        p::lower_duration(s),
        p::leap_side_reach(s),
        p::leap_up_reach(s),
        p::leap_speed(s),
        eo,
        eu,
        ra,
        ru,
        p::wall_run_height(s, t * 100.0),
    ];
    let skill = vec![
        p::parkour_skill(&p::ParkourInputs {
            climbing: s,
            khajiit: t > 0.5,
            enhanced: t > 0.9,
            ..Default::default()
        }),
        p::jumping_skill(&p::ParkourInputs {
            jumping: s,
            ..Default::default()
        }),
    ];
    (out, skill)
}

fn fixtures() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/").to_string()
}

#[test]
fn parkour_laws_match_js() {
    let root = fixtures();
    let fx: Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{root}parkour/pure.json")).unwrap())
            .unwrap();
    let k = &fx["consts"];
    for (name, got) in [
        ("facingDot", p::facing_dot()),
        ("topMinNy", p::top_min_ny()),
        ("topRun", p::top_run()),
        ("cornerLook", p::corner_look()),
        ("faceFollow", p::face_follow()),
        ("edgeFloorNy", p::edge_floor_ny()),
        ("wallMaxNy", p::wall_max_ny()),
    ] {
        assert_eq!(got.to_bits(), from_hex(&k[name]).to_bits(), "{name}");
    }
    let mut n = 0;
    for l in fx["laws"].as_array().unwrap() {
        let (s, t) = (from_hex(&l["in"][0]), from_hex(&l["in"][1]));
        let (out, skill) = laws(s, t);
        for (i, (g, w)) in out
            .iter()
            .chain(&skill)
            .zip(
                l["out"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .chain(l["skill"].as_array().unwrap()),
            )
            .enumerate()
        {
            let w = from_hex(w);
            assert!(
                g.to_bits() == w.to_bits() || (g.is_nan() && w.is_nan()),
                "law {i} at ({s}, {t}): got {g} want {w}"
            );
            n += 1;
        }
    }
    assert!(n > 1000, "too few law values: {n}");
}

#[test]
fn parkour_sensors_match_js_bit_for_bit() {
    let root = fixtures();
    let scenes: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{root}parkour/scenes.json")).unwrap(),
    )
    .unwrap();
    let c = collider_of(&scenes["course"]);
    let fx: Value =
        serde_json::from_str(&std::fs::read_to_string(format!("{root}parkour/pure.json")).unwrap())
            .unwrap();
    // the whole answers, when a run of the fixture left them (git-ignored): a mismatch is shown where it parts
    let full: Option<Value> = std::fs::read_to_string(format!("{root}parkour-full/pure.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let cases = fx["cases"].as_array().unwrap();
    let mut bad = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        let a: Vec<Value> = case[0].as_array().unwrap().clone();
        let x: Vec<f64> = a[..11].iter().map(from_hex).collect();
        let o = opts(x[6], x[7], x[8], a[11].as_bool().unwrap());
        let got = chain(&c, [x[0], x[1], x[2]], [x[3], x[4], x[5]], &o, x[9], x[10]);
        if fnv64(&canon(&got)) != case[1].as_str().unwrap() {
            let at = full
                .as_ref()
                .and_then(|f| first_diff(&got, &f[i], ""))
                .unwrap_or_else(|| {
                    "rerun node conformance/parkour.fixture.mjs to see where".into()
                });
            bad.push(format!("probe {i}: {at}"));
        }
    }
    println!("parkour conformance: {} probes", cases.len());
    assert!(
        bad.is_empty(),
        "{} of {} probes part from the JS:\n{}",
        bad.len(),
        cases.len(),
        bad.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
    );
    assert!(cases.len() >= 500, "too few probes: {}", cases.len());
}

// ---- the motor's lane -------------------------------------------------------------------------------------------

use dfo_motor::motor::lane::{ParkourDeps, WallMode};
use dfo_motor::motor::{HeightAction, Input, PlayerMotor, Stats};
use std::cell::RefCell;
use std::rc::Rc;

/// The fixture's deps: the switch the frame says, the trace's skills, and every call written down as the JS writes it.
struct Deps {
    on: Rc<RefCell<bool>>,
    calls: Rc<RefCell<String>>,
    inputs: p::ParkourInputs,
}
impl ParkourDeps for Deps {
    fn enabled(&mut self) -> bool {
        self.calls.borrow_mut().push('e');
        *self.on.borrow()
    }
    fn leap(&mut self) -> bool {
        self.calls.borrow_mut().push('l');
        true
    }
    fn inputs(&mut self) -> p::ParkourInputs {
        self.calls.borrow_mut().push('i');
        self.inputs
    }
    fn tally(&mut self) {
        self.calls.borrow_mut().push('t');
    }
    fn say(&mut self, line: &str) {
        self.calls.borrow_mut().push_str(&format!("s({line})"));
    }
    fn hold(&mut self) -> bool {
        self.calls.borrow_mut().push('h');
        false
    }
}

const NAN: f64 = f64::NAN;
fn q(x: Option<f64>) -> f64 {
    x.unwrap_or(NAN)
}

/// The motor's state in the fixture's order: numbers, flags, names.
fn lane_state(m: &PlayerMotor, c: &Collider) -> (Vec<f64>, u64, Vec<String>) {
    let mv = m.pk.mv.as_ref();
    let w = m.pk.wall.as_ref();
    let st = w.and_then(|w| w.sidestep);
    let pt = |f: fn(&Move) -> [f64; 3], i: usize| q(mv.map(|m| f(m)[i]));
    let f = vec![
        m.pos[0] as f64,
        m.pos[1] as f64,
        m.pos[2] as f64,
        m.vel_y,
        m.grounded_time,
        m.fall_start,
        m.air_vel_x,
        m.air_vel_z,
        m.move_forward,
        m.move_strafe,
        m.move_speed,
        m.height_timer,
        m.height_timer_max,
        m.standing_height_adjustment,
        m.speed,
        m.pk.grip,
        m.pk.wall_tally,
        m.pk.pace,
        m.pk.quiet as f64,
        q(mv.map(|m| m.t)),
        q(mv.map(|m| m.dur)),
        pt(|m| m.path.from, 0),
        pt(|m| m.path.from, 1),
        pt(|m| m.path.from, 2),
        pt(|m| m.path.up, 0),
        pt(|m| m.path.up, 1),
        pt(|m| m.path.up, 2),
        pt(|m| m.path.to, 0),
        pt(|m| m.path.to, 1),
        pt(|m| m.path.to, 2),
        q(mv.map(|m| m.speed)),
        q(mv.map(|m| m.turn)),
        q(w.map(|w| w.normal[0])),
        q(w.map(|w| w.normal[2])),
        q(w.and_then(|w| w.lip_y)),
        q(w.and_then(|w| w.past)),
        q(w.and_then(|w| w.gap)),
        q(w.map(|w| w.corner_refused)),
        q(w.and_then(|w| w.corner)),
        q(st.map(|s| s.want)),
        q(st.map(|s| s.gone)),
        q(st.map(|s| s.dir)),
        q(m.pk.side.map(|s| s.0)),
        q(m.pk.side.map(|s| s.1)),
        q(m.pk.fc_start.map(|s| s.t)),
        q(m.pk.off_edge.map(|o| o.t)),
        q(m.pk.arm.map(|a| a.t)),
        q(m.pk.leap.map(|d| d[0])),
        q(m.pk.leap.map(|d| d[2])),
        m.odometer_h,
        m.odometer_v,
    ];
    let b = [
        m.grounded,
        m.jumping,
        m.falling,
        m.is_running,
        m.crouching,
        m.standing,
        m.moving_less_than_half_speed,
        m.pk.jump_latch,
        m.pk.jump_was,
        m.pk.said,
        w.is_some(),
        w.is_some_and(|w| w.seek),
        w.is_some_and(|w| w.stuck),
        w.is_some_and(|w| w.down),
        w.is_some_and(|w| w.up_refused),
        w.is_some_and(|w| w.warned),
        m.pk.arm.is_some_and(|a| a.air),
        m.pk.on,
        m.pk.left_wall,
        m.pk.drop_req,
        m.pk.crouch_restore,
        m.pk.off_edge.is_some_and(|o| o.ok == Some(true)),
        m.pk.off_edge.is_some_and(|o| o.ok.is_some()),
    ]
    .iter()
    .enumerate()
    .fold(0u64, |s, (i, &v)| s | ((v as u64) << i));
    let name = |k: Option<usize>| k.map_or(String::new(), |k| c.key(k).to_string());
    let s = vec![
        match m.height_action {
            None => "",
            Some(HeightAction::Crouch) => "crouch",
            Some(HeightAction::Stand) => "stand",
            Some(HeightAction::Sink) => "sink",
            Some(HeightAction::Unsink) => "unsink",
            Some(HeightAction::Mount) => "mount",
            Some(HeightAction::Dismount) => "dismount",
        }
        .to_string(),
        mv.map_or("", |m| m.kind.name()).to_string(),
        w.map_or("", |w| match w.mode {
            WallMode::Hang => "hang",
            WallMode::Climb => "climb",
        })
        .to_string(),
        m.pk.parkoured.join(","),
        name(w.and_then(|w| w.key)),
        name(m.ground_key),
        name(mv.and_then(|m| m.key)),
        mv.and_then(|m| m.next.as_ref())
            .map_or("", |n| n.kind.name())
            .to_string(),
    ];
    (f, b, s)
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// One frame's state as the fixture's canonical line: the numbers' hex, the flags, the names, the deps' calls.
fn line(f: &[f64], b: u64, s: &[String], calls: &str) -> String {
    let hexes: Vec<String> = f.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    format!("{}|{b}|{}|{calls}", hexes.join(","), s.join(";"))
}

/// Runs one trace; `check` sees each frame's state and the deps' calls and answers a mismatch to stop at.
fn run_trace(
    c: &Collider,
    t: &Value,
    mut check: impl FnMut(usize, &(Vec<f64>, u64, Vec<String>), &str) -> Option<String>,
) -> (usize, Option<String>) {
    let i = &t["inputs"];
    let on = Rc::new(RefCell::new(true));
    let calls = Rc::new(RefCell::new(String::new()));
    let mut m = PlayerMotor::new(Stats {
        speed: 50.0,
        running: 30.0,
        swimming: 30.0,
        jump: None,
    });
    m.parkour = Some(Box::new(Deps {
        on: on.clone(),
        calls: calls.clone(),
        inputs: p::ParkourInputs {
            climbing: from_hex(&i["climbing"]),
            jumping: from_hex(&i["jumping"]),
            khajiit: i["khajiit"].as_bool().unwrap(),
            enhanced: i["enhanced"].as_bool().unwrap(),
            fatigue: from_hex(&i["fatigue"]),
            load: from_hex(&i["load"]),
        },
    }));
    let start: Vec<f64> = t["start"]
        .as_array()
        .unwrap()
        .iter()
        .map(from_hex)
        .collect();
    m.place([start[0], start[1], start[2]]);
    let mut row: Vec<Value> = vec![Value::Null; 6];
    let frames = t["frames"].as_array().unwrap();
    for (k, delta) in frames.iter().enumerate() {
        for kv in delta.as_array().unwrap().chunks(2) {
            row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
        }
        *on.borrow_mut() = row[5].as_u64() == Some(1);
        calls.borrow_mut().clear();
        let input = Input::of(
            from_hex(&row[2]),
            from_hex(&row[3]),
            row[4].as_u64().unwrap() as u32,
        );
        m.update(c, from_hex(&row[0]), &input, from_hex(&row[1]), 0.0);
        if let Some(bad) = check(k, &lane_state(&m, c), &calls.borrow()) {
            return (k + 1, Some(bad));
        }
    }
    (frames.len(), None)
}

/// Where a trace parts from the JS's whole states (parkour-full/), frame by frame.
fn trace_diff(c: &Collider, t: &Value, fields: &[String], bools: &[String]) -> Option<String> {
    let states = t["states"].as_array()?.clone();
    let mut want_f = vec![0.0f64; fields.len()];
    let mut want_b = 0u64;
    let mut want_s = vec![String::new(); 8];
    run_trace(c, t, |k, (got_f, got_b, got_s), calls| {
        let s = &states[k];
        for ch in s["c"].as_array().unwrap() {
            want_f[ch[0].as_u64().unwrap() as usize] = from_hex(&ch[1]);
        }
        if let Some(b) = s.get("b") {
            want_b = b.as_u64().unwrap();
        }
        for ch in s.get("s").and_then(Value::as_array).into_iter().flatten() {
            want_s[ch[0].as_u64().unwrap() as usize] = ch[1].as_str().unwrap().to_string();
        }
        let want_d = s.get("d").and_then(Value::as_str).unwrap_or("");
        let mut diffs = Vec::new();
        for (j, (&g, &w)) in got_f.iter().zip(&want_f).enumerate() {
            if !same(g, w) {
                diffs.push(format!("{} got {g:?} want {w:?}", fields[j]));
            }
        }
        for (j, name) in bools.iter().enumerate() {
            if (got_b >> j) & 1 != (want_b >> j) & 1 {
                diffs.push(format!("{name} got {}", (got_b >> j) & 1));
            }
        }
        if *got_s != want_s {
            diffs.push(format!("names got {got_s:?} want {want_s:?}"));
        }
        if calls != want_d {
            diffs.push(format!("deps calls got {calls:?} want {want_d:?}"));
        }
        (!diffs.is_empty()).then(|| format!("frame {k}: {}", diffs.join("; ")))
    })
    .1
}

#[test]
fn parkour_motor_matches_js_bit_for_bit() {
    let root = fixtures();
    let read = |f: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(format!("{root}{f}")).unwrap()).unwrap()
    };
    let c = collider_of(&read("parkour/scenes.json")["course"]);
    let fx = read("parkour/traces.json");
    let full: Option<Value> = std::fs::read_to_string(format!("{root}parkour-full/traces.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let names = |k: &str| -> Vec<String> {
        fx[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };
    let (fields, bools) = (names("fields"), names("bools"));
    let (mut traces, mut frames, mut bad) = (0, 0, Vec::new());
    for (ti, t) in fx["traces"].as_array().unwrap().iter().enumerate() {
        let name = t["name"].as_str().unwrap();
        let marks = t["marks"].as_array().unwrap();
        let mut text = String::new();
        let mut next = 0;
        let (n, parted) = run_trace(&c, t, |k, (f, b, s), calls| {
            text.push_str(&line(f, *b, s, calls));
            text.push('\n');
            let mark = marks.get(next)?;
            if mark[0].as_u64() != Some(k as u64) {
                return None;
            }
            next += 1;
            (fnv64(&text) != mark[1].as_str().unwrap()).then(|| format!("by frame {k}"))
        });
        traces += 1;
        frames += n;
        if let Some(at) = parted {
            let detail = full
                .as_ref()
                .and_then(|f| trace_diff(&c, &f["traces"][ti], &fields, &bools))
                .unwrap_or_else(|| {
                    "rerun node conformance/parkour.fixture.mjs to see where".into()
                });
            bad.push(format!("{name} {at}: {detail}"));
        }
    }
    println!("parkour motor conformance: {traces} traces, {frames} frames");
    assert!(
        bad.is_empty(),
        "{} traces part from the JS:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(
        traces >= 20 && frames >= 7000,
        "too few: {traces} traces, {frames} frames"
    );
}
