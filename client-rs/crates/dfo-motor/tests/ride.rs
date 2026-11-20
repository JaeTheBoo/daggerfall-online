//! Replays `conformance/ride.fixture.mjs`: the JS PlayerMotor ridden (horse, cart, dragon) and carried by movers, the
//! late-solid gate, the hands-full carry, the mount rig's terrain ring and look floor and the dragon's saddle. Every
//! motor frame's state must hash to the JS's sum; with `fixtures/ride-full/` present (a fresh fixture run) a frame that
//! parts names its fields.
use dfo_motor::collider::Collider;
use dfo_motor::motor::{HeightAction, Input, PlayerMotor, Stats};
use dfo_motor::movers::{
    carry_step, trs, widen, CarrySay, CarryState, LateBody, LateSolids, Mover,
};
use dfo_motor::ride::{
    is_horse_ride, look_pitch_floor, mount_mode, riding_y_adj, saddle_rect, DragonRide,
    TerrainRing, TransportMode,
};
use serde_json::Value;
use std::cell::Cell;

const IDENTITY: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/");

fn from_hex(v: &Value) -> f64 {
    f64::from_bits(u64::from_str_radix(v.as_str().expect("hex string"), 16).expect("hex"))
}

fn hexes(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(from_hex).collect()
}

fn hex_c(x: f64) -> String {
    if x.is_nan() {
        "7ff8000000000000".to_string()
    } else {
        format!("{:016x}", x.to_bits())
    }
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

fn fnv64(s: &str) -> String {
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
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

fn doubles(v: &Value) -> Vec<f64> {
    base64(v.as_str().unwrap())
        .chunks(8)
        .map(|w| f64::from_le_bytes(w.try_into().unwrap()))
        .collect()
}

fn read(f: &str) -> Value {
    serde_json::from_str(
        &std::fs::read_to_string(format!("{ROOT}{f}")).expect("run node conformance/run-all.mjs"),
    )
    .unwrap()
}

fn mode_of(s: &str) -> TransportMode {
    match s {
        "Foot" => TransportMode::Foot,
        "Horse" => TransportMode::Horse,
        "Cart" => TransportMode::Cart,
        "Ship" => TransportMode::Ship,
        "Dragon" => TransportMode::Dragon,
        _ => panic!("mode {s}"),
    }
}

/// The fixture's matrixHash: FNV-1a 32 over a pose's 16 singles' bits.
fn matrix_hash(m: &[f32; 16]) -> f64 {
    let h = m.iter().fold(0x811c_9dc5u32, |h, v| {
        (h ^ v.to_bits()).wrapping_mul(0x0100_0193)
    });
    h as f64
}

/// A mover and its tween's state ("start", "forward", "reverse", "end").
struct Moving {
    mover: Mover,
    duration: f64,
    state: String,
}

/// The fixture's state record, in its field order.
fn state(m: &PlayerMotor, c: &Collider, movers: &[Moving]) -> (Vec<f64>, u64, u8, Option<String>) {
    let p = |v: f32| v as f64;
    let d = m.ride.dragon.as_ref().unwrap();
    let mut f = vec![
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
        m.speed,
        m.move_speed,
        m.height_timer,
        m.height_timer_max,
        m.acc,
        m.alpha,
        m.odometer_h,
        m.odometer_v,
        m.travel[0],
        m.travel[1],
        m.travel[2],
        m.step_hit_distance,
        m.eye_level(),
        m.height(),
        m.ride.carried_yaw,
        m.ride.fly_mult(),
        m.ride.fly_sink(),
        m.ride.fly_hold().unwrap_or(f64::NAN),
    ];
    for o in movers {
        f.push(o.mover.t);
        f.push(matrix_hash(&o.mover.matrix));
    }
    let mut flags = vec![
        m.grounded,
        m.jumping,
        m.falling,
        m.cancel_movement,
        m.is_running,
        m.is_sneaking,
        m.crouching,
        m.run_mode,
        m.moving_less_than_half_speed,
        m.standing,
        m.anti_bump_in_range,
        m.jumped,
        m.ride.walking,
        m.levitating(),
        m.riding(),
        d.aloft(),
        d.mounted(),
        d.cruising(),
    ];
    for o in movers {
        flags.push(o.state == "forward" || o.state == "reverse");
    }
    let b = flags
        .iter()
        .enumerate()
        .fold(0u64, |s, (i, &v)| s | ((v as u64) << i));
    let h = match m.height_action {
        None => 0,
        Some(HeightAction::Crouch) => 1,
        Some(HeightAction::Stand) => 2,
        Some(HeightAction::Mount) => 3,
        Some(HeightAction::Dismount) => 4,
        // the fixture throws on an action it does not code, so these never match a recorded frame
        Some(_) => 99,
    };
    (f, b, h, m.ground_key.map(|k| c.key(k).to_string()))
}

/// The JS gates the traces set (ride.fixture.mjs GATES).
fn set_gate(m: &mut PlayerMotor, name: &str) {
    let g = &mut m.ride.gates;
    match name {
        "walk" => g.walk = Some(Box::new(|mode, run| mode == TransportMode::Horse && !run)),
        "gallop" => {
            g.gallop = Some(Box::new(|mode, _| {
                (mode == TransportMode::Horse).then_some(true)
            }))
        }
        "canRun" => {
            g.can_run = Some(Box::new(|mode| {
                (mode == TransportMode::Cart).then_some(false)
            }))
        }
        _ => panic!("gate {name}"),
    }
}

/// Replays one motor trace; answers its frame count, or where it parts from the JS.
fn replay(
    t: &Value,
    scenes: &Value,
    full: Option<&Value>,
    fields: &[String],
    bools: &[String],
) -> Result<usize, String> {
    let name = t["name"].as_str().unwrap();
    let scene = &scenes[t["scene"].as_str().unwrap()];
    let mut c = Collider::new();
    let world = doubles(&scene["world"]);
    let idx: Vec<usize> = (0..world.len() / 3).collect();
    c.add_mesh("world", &world, &idx, &IDENTITY, None);
    let mut movers: Vec<Moving> = Vec::new();
    for d in scene["movers"].as_array().unwrap() {
        // the JS holds a mover's mesh in a Float32Array
        let positions: Vec<f64> = doubles(&d["tris"])
            .iter()
            .map(|&v| v as f32 as f64)
            .collect();
        let b = hexes(&d["base"]);
        let base = trs(b[0], b[1], b[2], b[3], b[4], b[5]);
        let tr = hexes(&d["translation"]);
        let ro = hexes(&d["rotation"]);
        let mover = Mover {
            key: d["key"].as_str().unwrap().to_string(),
            indices: (0..positions.len() / 3).collect(),
            positions,
            base,
            translation: [tr[0], tr[1], tr[2]],
            rotation: [ro[0], ro[1], ro[2]],
            t: 0.0,
            matrix: base,
        };
        mover.place(&mut c, Some(&base));
        movers.push(Moving {
            mover,
            duration: from_hex(&d["duration"]),
            state: "start".to_string(),
        });
    }
    let mut m = PlayerMotor::new(Stats {
        speed: 55.0,
        running: 40.0,
        swimming: 30.0,
        jump: None,
    });
    let start = hexes(&t["start"]);
    m.place([start[0], start[1], start[2]]);
    m.ride.dragon = Some(DragonRide::new());
    let mut row: Vec<Value> = vec![Value::Null; 6];
    let sums = t["sums"].as_str().unwrap();
    let events = t["events"].as_array().unwrap();
    let mut want_f = vec![0.0f64; fields.len() + 2 * movers.len()];
    let (mut want_b, mut want_h, mut want_g) = (0u64, 0u8, None::<String>);
    let frames = t["frames"].as_array().unwrap();
    for (i, delta) in frames.iter().enumerate() {
        for op in t["ops"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o[0].as_u64() == Some(i as u64))
        {
            let (kind, v, w) = (op[1].as_str().unwrap(), &op[2], &op[3]);
            let d = m.ride.dragon.as_mut().unwrap();
            match kind {
                "mode" => m.set_transport_mode(mode_of(v.as_str().unwrap())),
                "scale" => m.ride.speed_scale = from_hex(v),
                "gates" => {
                    for g in v.as_str().unwrap().split(' ') {
                        set_gate(&mut m, g);
                    }
                }
                "cruise" => d.set_cruise(v.as_bool().unwrap()),
                "winded" => d.winded = v.as_bool().unwrap(),
                "water" => m.water_surface_y = (!v.is_null()).then(|| from_hex(v)),
                "carryBy" => {
                    let a = hexes(v);
                    m.carry_by(&c, a[0], a[1], a[2]);
                }
                "carryTurn" => m.carry_turn(from_hex(v)),
                "pin" => {
                    let a = hexes(v);
                    m.pin_feet(a[0], a[1], a[2]);
                }
                "go" => {
                    let key = v.as_str().unwrap();
                    movers
                        .iter_mut()
                        .find(|o| o.mover.key == key)
                        .unwrap()
                        .state = w.as_str().unwrap().to_string();
                }
                _ => panic!("op {kind}"),
            }
        }
        for kv in delta.as_array().unwrap().chunks(2) {
            row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
        }
        let aloft = m.ride.dragon.as_ref().unwrap().aloft();
        m.set_levitating(aloft);
        let input = Input::of(
            from_hex(&row[3]),
            from_hex(&row[4]),
            row[5].as_u64().unwrap() as u32,
        );
        let dt = from_hex(&row[0]);
        m.update(&c, dt, &input, from_hex(&row[1]), from_hex(&row[2]));
        // actionSystem.js update: each playing tween stepped, the body met
        for o in movers.iter_mut() {
            let dir = match o.state.as_str() {
                "forward" => 1.0,
                "reverse" => -1.0,
                _ => continue,
            };
            if o.mover.tween(&mut c, dt, dir, o.duration, Some(&mut m)) {
                o.state = if dir > 0.0 { "end" } else { "start" }.to_string();
            }
        }
        let heard: Vec<&str> = m
            .ride
            .dragon
            .as_mut()
            .unwrap()
            .heard
            .drain(..)
            .map(|h| match h {
                dfo_motor::ride::Heard::TookOff => "took-off",
                dfo_motor::ride::Heard::Landed => "landed",
            })
            .collect();
        let want_heard: Vec<&str> = events
            .iter()
            .find(|e| e[0].as_u64() == Some(i as u64))
            .map(|e| {
                e[1].as_array()
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str().unwrap())
                    .collect()
            })
            .unwrap_or_default();
        if heard != want_heard {
            return Err(format!(
                "{name} frame {i}: heard {heard:?} want {want_heard:?}"
            ));
        }
        let (got_f, got_b, got_h, got_g) = state(&m, &c, &movers);
        let line = format!(
            "{}|{}|{}|{}",
            got_f
                .iter()
                .map(|&v| hex_c(v))
                .collect::<Vec<_>>()
                .join(","),
            got_b,
            got_h,
            got_g.clone().unwrap_or_default()
        );
        if fnv64(&line) == sums[i * 16..i * 16 + 16] {
            continue;
        }
        let mut diffs = vec!["state sum differs".to_string()];
        if let Some(full) = full {
            diffs.clear();
            // a full record holds the changes since the frame before: replay them all to this frame
            want_f.iter_mut().for_each(|v| *v = 0.0);
            for s in full[name].as_array().unwrap().iter().take(i + 1) {
                for ch in s["c"]
                    .as_str()
                    .unwrap()
                    .split(' ')
                    .filter(|c| !c.is_empty())
                {
                    let mut p = ch.split(':');
                    let k: usize = p.next().unwrap().parse().unwrap();
                    want_f[k] = f64::from_bits(u64::from_str_radix(p.next().unwrap(), 16).unwrap());
                }
                if let Some(b) = s.get("b") {
                    want_b = b.as_u64().unwrap();
                }
                if let Some(h) = s.get("h") {
                    want_h = h.as_u64().unwrap() as u8;
                }
                if let Some(g) = s.get("g") {
                    want_g = g.as_str().map(str::to_string);
                }
            }
            for (k, (&g, &w)) in got_f.iter().zip(&want_f).enumerate() {
                if !same(g, w) {
                    let field = fields.get(k).cloned().unwrap_or(format!("mover field {k}"));
                    diffs.push(format!(
                        "{field} got {g:?} ({:016x}) want {w:?} ({:016x})",
                        g.to_bits(),
                        w.to_bits()
                    ));
                }
            }
            for k in 0..bools.len() + movers.len() {
                if (got_b >> k) & 1 != (want_b >> k) & 1 {
                    let flag = bools.get(k).cloned().unwrap_or(format!("mover flag {k}"));
                    diffs.push(format!(
                        "{flag} got {} want {}",
                        (got_b >> k) & 1,
                        (want_b >> k) & 1
                    ));
                }
            }
            if got_h != want_h {
                diffs.push(format!("heightAction got {got_h} want {want_h}"));
            }
            if got_g != want_g {
                diffs.push(format!("groundKey got {got_g:?} want {want_g:?}"));
            }
        }
        return Err(format!("{name} frame {i}: {}", diffs.join("; ")));
    }
    Ok(frames.len())
}

#[test]
fn ride_and_movers_match_js_bit_for_bit() {
    let fx = read("ride/motor.json");
    let names = |k: &str| -> Vec<String> {
        fx[k]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };
    let (fields, bools) = (names("fields"), names("bools"));
    let full: Option<Value> = std::fs::read_to_string(format!("{ROOT}ride-full/states.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());
    let (mut traces, mut frames, mut bad) = (0, 0, Vec::new());
    for t in fx["traces"].as_array().unwrap() {
        traces += 1;
        match replay(t, &fx["scenes"], full.as_ref(), &fields, &bools) {
            Ok(n) => frames += n,
            Err(e) => bad.push(e),
        }
    }
    println!("ride conformance: {traces} traces, {frames} frames");
    assert!(
        bad.is_empty(),
        "{} traces part from the JS:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(
        traces >= 15 && frames >= 5000,
        "too few: {traces} traces, {frames} frames"
    );
}

/// ride.fixture.mjs's `solid`: a box's six faces, two triangles each.
fn solid(t: &mut Vec<f64>, a: [f64; 3], b: [f64; 3]) {
    let [x0, y0, z0] = a;
    let [x1, y1, z1] = b;
    let mut quad = |p: [f64; 3], q: [f64; 3], r: [f64; 3], s: [f64; 3]| {
        for v in [p, q, r, p, r, s] {
            t.extend(v);
        }
    };
    quad([x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
    quad([x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
    quad([x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
    quad([x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
    quad([x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
    quad([x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}

fn body_of(v: &Value) -> Option<LateBody> {
    if !v.is_object() {
        return None;
    }
    let p = hexes(&v["pos"]);
    Some(LateBody {
        pos: [p[0], p[1], p[2]],
        height: Some(from_hex(&v["height"])),
    })
}

#[test]
fn late_solids_match_js() {
    let fx = read("ride/parts.json");
    let mut c = Collider::new();
    let mut floor = Vec::new();
    let mut x = -12.0;
    while x < 12.0 {
        let mut z = -12.0;
        while z < 12.0 {
            for v in [
                [x, 0.0, z],
                [x, 0.0, z + 4.0],
                [x + 4.0, 0.0, z + 4.0],
                [x, 0.0, z],
                [x + 4.0, 0.0, z + 4.0],
                [x + 4.0, 0.0, z],
            ] {
                floor.extend(v);
            }
            z += 4.0;
        }
        x += 4.0;
    }
    let idx: Vec<usize> = (0..floor.len() / 3).collect();
    c.add_mesh("floor", &floor, &idx, &IDENTITY, None);
    let mut gate = LateSolids::new();
    let keys = [
        "floor",
        "decor:1",
        "decor:2",
        "decor:2:a",
        "pix",
        "pix:b",
        "rock",
        "pixel",
        "pixel:b",
    ];
    let probes = [
        [0.0, 0.5, 0.0],
        [0.0, 1.5, 0.0],
        [3.0, 0.5, 3.0],
        [10.0, 1.0, 10.0],
        [-4.0, 0.4, 2.0],
    ];
    let ops = fx["late"].as_array().unwrap();
    for (n, rec) in ops.iter().enumerate() {
        let op = &rec["op"];
        let (kind, key) = (op[0].as_str().unwrap(), op[1].as_str().unwrap_or(""));
        let mut r = Value::Null;
        match kind {
            "add" | "replace" => {
                let bx: Vec<Vec<f64>> = op[2].as_array().unwrap().iter().map(hexes).collect();
                let mut tris = Vec::new();
                solid(
                    &mut tris,
                    [bx[0][0], bx[0][1], bx[0][2]],
                    [bx[1][0], bx[1][1], bx[1][2]],
                );
                let idx: Vec<usize> = (0..tris.len() / 3).collect();
                let a = hexes(&op[3]);
                let mat = widen(&trs(a[0], a[1], a[2], a[3], a[4], a[5]));
                if kind == "add" {
                    let body = if op[4].as_str() == Some("guard") {
                        gate.guarded()
                    } else {
                        body_of(&op[4])
                    };
                    r = Value::Bool(gate.add(&mut c, key, &tris, &idx, &mat, None, body));
                } else {
                    gate.replace(&mut c, key, &tris, &idx, &mat);
                }
            }
            "settle" => r = Value::from(gate.settle(&mut c, body_of(&op[4]))),
            "remove" => gate.remove(&mut c, key),
            "rename" => gate.rename(key, op[2].as_str().unwrap()),
            _ => panic!("late op {kind}"),
        }
        let at = format!("late op {n} ({kind} {key})");
        assert_eq!(r, rec["r"], "{at}: answer");
        assert_eq!(
            gate.size() as u64,
            rec["size"].as_u64().unwrap(),
            "{at}: size"
        );
        let withheld: Vec<&str> = keys.iter().copied().filter(|k| gate.withheld(k)).collect();
        let want: Vec<&str> = rec["withheld"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(withheld, want, "{at}: withheld");
        let stands: Vec<&str> = keys
            .iter()
            .copied()
            .filter(|k| c.bucket_of(k).is_some())
            .collect();
        let want: Vec<&str> = rec["stands"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(stands, want, "{at}: stands");
        let b = c.bounds().map(|(mn, mx)| [mn, mx].concat());
        let want = (!rec["bounds"].is_null()).then(|| hexes(&rec["bounds"]));
        assert_eq!(
            b.map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()),
            want.map(|v| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>()),
            "{at}: bounds"
        );
        let inside: Vec<bool> = probes.iter().map(|&p| c.inside_solid(p)).collect();
        let want: Vec<bool> = rec["inside"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_bool().unwrap())
            .collect();
        assert_eq!(inside, want, "{at}: insideSolid");
    }
    assert!(ops.len() >= 20);
}

#[test]
fn carry_step_matches_js() {
    let fx = read("ride/parts.json");
    let cases = fx["carry"].as_array().unwrap();
    for case in cases {
        let st = &case["st"];
        let drop = st[4].as_bool().unwrap();
        let asked = Cell::new(0u64);
        let out = carry_step(
            CarryState {
                carrying: st[0].as_bool().unwrap(),
                sheathed: st[1].as_bool(),
                forced: st[2].as_bool().unwrap(),
                let_go_at: 1000.0,
            },
            from_hex(&st[3]),
            &mut || {
                asked.set(asked.get() + 1);
                drop
            },
        );
        let r = &case["r"];
        let say = out.say.map(|s| match s {
            CarrySay::HandsFull => "handsFull",
            CarrySay::LetGo => "letGo",
        });
        assert_eq!(out.forced, r[0].as_bool().unwrap(), "{case}");
        assert_eq!(
            out.let_go_at.map(f64::to_bits),
            (!r[1].is_null()).then(|| from_hex(&r[1]).to_bits()),
            "{case}"
        );
        assert_eq!(out.sheathe, r[2].as_bool().unwrap(), "{case}");
        assert_eq!(say, r[3].as_str(), "{case}");
        assert_eq!(asked.get(), r[4].as_u64().unwrap(), "{case}");
    }
    assert_eq!(cases.len(), 96);
}

#[test]
fn mount_rig_numbers_match_js() {
    let fx = read("ride/parts.json");
    let rig = &fx["rig"];
    for mt in rig["mounts"].as_array().unwrap() {
        let (mode, barred) = (mode_of(mt[0].as_str().unwrap()), mt[1].as_bool().unwrap());
        let before = mode_of(mt[2].as_str().unwrap());
        // the fixture's player holds no dragon
        let after = mount_mode(mode, false, barred).unwrap_or(before);
        assert_eq!(after, mode_of(mt[3].as_str().unwrap()), "setMode {mt}");
    }
    let (ch, art_h) = (
        rig["canvas"][1].as_f64().unwrap(),
        rig["art"][1].as_f64().unwrap(),
    );
    let mut ring = TerrainRing::default();
    let frames = rig["frames"].as_array().unwrap();
    for (i, f) in frames.iter().enumerate() {
        let mode = mode_of(f["mode"].as_str().unwrap());
        let paused = f["paused"].as_bool().unwrap();
        let enhanced = &f["enhanced"];
        let horse = is_horse_ride(mode);
        let asks = f["asks"].as_array().unwrap();
        let sampled = !enhanced.is_null() && horse && !paused;
        assert_eq!(!asks.is_empty(), sampled, "rig frame {i}: sampled");
        if sampled {
            let (x, z) = (from_hex(&f["pos"][0]), from_hex(&f["pos"][1]));
            let here = hexes(&asks[0]);
            let ahead = hexes(&asks[1]);
            assert_eq!(
                (here[0].to_bits(), here[1].to_bits()),
                (x.to_bits(), z.to_bits()),
                "rig frame {i}: here"
            );
            let (ax, az) = TerrainRing::ahead(x, z, from_hex(&f["yaw"]));
            assert_eq!(
                (ahead[0].to_bits(), ahead[1].to_bits()),
                (ax.to_bits(), az.to_bits()),
                "rig frame {i}: ahead"
            );
            ring.sample(here[2], ahead[2]);
        }
        let drew = f["drew"].as_bool().unwrap();
        assert_eq!(drew, horse && !paused, "rig frame {i}: drew");
        if drew && !enhanced.is_null() {
            ring.follow(
                from_hex(&enhanced["soften"]),
                enhanced["following"].as_bool().unwrap(),
            );
            let y_adj = riding_y_adj(from_hex(&f["pitch"]), ring.angle);
            let scale_y = ch / 200.0;
            let y = ch - ((art_h + y_adj) * scale_y) - 0.0;
            assert!(
                same(y, from_hex(&f["y"])),
                "rig frame {i}: lifted y {y} want {}",
                from_hex(&f["y"])
            );
        }
        assert!(
            same(ring.angle, from_hex(&f["angle"])),
            "rig frame {i}: terrain angle {} want {}",
            ring.angle,
            from_hex(&f["angle"])
        );
        let floor = look_pitch_floor(ring.pitch_floor(!enhanced.is_null(), horse, paused));
        assert!(
            same(floor, from_hex(&f["floor"])),
            "rig frame {i}: pitch floor {floor} want {}",
            from_hex(&f["floor"])
        );
    }
    assert!(frames.len() >= 150);
    for s in fx["saddles"].as_array().unwrap() {
        let a: Vec<f64> = s["in"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        let got = saddle_rect(a[0], a[1], a[2], a[3], 0.0);
        let want = hexes(&s["rect"]);
        for k in 0..4 {
            assert!(same(got[k], want[k]), "saddle {a:?}: {got:?} want {want:?}");
        }
    }
}
