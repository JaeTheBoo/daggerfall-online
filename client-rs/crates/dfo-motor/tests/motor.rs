//! Replays every motor trace `conformance/motor.fixture.mjs` recorded from the JS PlayerMotor and requires the Rust
//! motor's whole state to match the JS's bits after every frame. The fixture holds one FNV-1a 64 digest per frame;
//! with `MOTOR_FIXTURE_FULL=1 node conformance/motor.fixture.mjs` run first, a mismatch names the fields that differ.
use dfo_motor::collider::Collider;
use dfo_motor::motor::{HeightAction, Input, PlayerMotor, Stats};
use serde_json::Value;
use std::collections::HashMap;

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

/// The motor's state in the fixture's field order.
fn state(m: &PlayerMotor, c: &Collider) -> (Vec<f64>, u32, u8, Option<String>) {
    let p = |v: f32| v as f64;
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
    ];
    let b = flags
        .iter()
        .enumerate()
        .fold(0u32, |s, (i, &v)| s | ((v as u32) << i));
    let h = match m.height_action {
        None => 0,
        Some(HeightAction::Crouch) => 1,
        Some(HeightAction::Stand) => 2,
        Some(_) => 3,
    };
    (f, b, h, m.ground_key.map(|k| c.key(k).to_string()))
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// FNV-1a 64 over a state, as motor.fixture.mjs stateDigest: each field's little-endian bits (NaN canonical), the
/// bool mask, the height action, then 0 for no ground key or 1 and its bytes.
fn digest(f: &[f64], b: u32, h: u8, g: &Option<String>) -> u64 {
    let mut bytes: Vec<u8> = f
        .iter()
        .flat_map(|&x| if x.is_nan() { f64::NAN } else { x }.to_le_bytes())
        .collect();
    bytes.extend(b.to_le_bytes());
    bytes.push(h);
    match g {
        None => bytes.push(0),
        Some(k) => {
            bytes.push(1);
            bytes.extend(k.as_bytes());
        }
    }
    bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The JS's full states (MOTOR_FIXTURE_FULL=1) by trace name, when written.
fn full(path: &str) -> Option<Value> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Replays one fixture folder; returns (traces, frames, the traces that part from the JS).
fn replay(dir: &str, full: &Option<Value>) -> (usize, usize, Vec<String>) {
    let read = |f: &str| -> Value {
        serde_json::from_str(
            &std::fs::read_to_string(format!("{dir}{f}"))
                .expect("run node conformance/run-all.mjs"),
        )
        .unwrap()
    };
    let scenes = read("scenes.json");
    let fx = read("traces.json");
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
    for t in fx["traces"].as_array().unwrap() {
        let name = t["name"].as_str().unwrap();
        let scene = t["scene"].as_str().unwrap();
        let c = colliders
            .entry(scene.to_string())
            .or_insert_with(|| collider_of(&scenes[scene]));
        let st = &t["stats"];
        let mut m = PlayerMotor::new(Stats {
            speed: st["speed"].as_f64().unwrap(),
            running: st["running"].as_f64().unwrap(),
            swimming: st["swimming"].as_f64().unwrap_or(0.0),
            jump: st["jump"].as_f64(),
        });
        let start: Vec<f64> = t["start"]
            .as_array()
            .unwrap()
            .iter()
            .map(from_hex)
            .collect();
        m.place([start[0], start[1], start[2]]);
        if !t["acc"].is_null() {
            m.acc = from_hex(&t["acc"]);
        }
        let mut row: Vec<Value> = vec![Value::Null; 7];
        let digests: Vec<u64> = base64(t["digests"].as_str().unwrap())
            .chunks(8)
            .map(|w| u64::from_le_bytes(w.try_into().unwrap()))
            .collect();
        let delta_rows = t["frames"].as_array().unwrap();
        assert_eq!(digests.len(), delta_rows.len(), "{name}: digests per frame");
        traces += 1;
        for (i, (delta, &want)) in delta_rows.iter().zip(&digests).enumerate() {
            for op in t["ops"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|o| o[0].as_u64() == Some(i as u64))
            {
                let v: Vec<f64> = op[2].as_array().unwrap().iter().map(from_hex).collect();
                match op[1].as_str().unwrap() {
                    "spawn" => m.spawn(v[0], v[1], v[2]),
                    "place" => m.place([v[0], v[1], v[2]]),
                    _ => m.acc = v[0],
                }
            }
            for kv in delta.as_array().unwrap().chunks(2) {
                row[kv[0].as_u64().unwrap() as usize] = kv[1].clone();
            }
            let surf = if row[6].is_null() {
                None
            } else {
                Some(from_hex(&row[6]))
            };
            m.set_water(surf);
            let input = Input::of(
                from_hex(&row[3]),
                from_hex(&row[4]),
                row[5].as_u64().unwrap() as u32,
            );
            m.update(
                c,
                from_hex(&row[0]),
                &input,
                from_hex(&row[1]),
                from_hex(&row[2]),
            );
            frames += 1;
            let (got_f, got_b, got_h, got_g) = state(&m, c);
            let got = digest(&got_f, got_b, got_h, &got_g);
            if got == want {
                continue;
            }
            let Some(s) = full.as_ref().map(|f| &f[name][i]).filter(|s| s.is_array()) else {
                bad.push(format!(
                    "{name} frame {i}: digest {got:016x} want {want:016x} (run MOTOR_FIXTURE_FULL=1 node conformance/motor.fixture.mjs for the fields)"
                ));
                break;
            };
            let want_f: Vec<f64> = s[0].as_array().unwrap().iter().map(from_hex).collect();
            let want_b = s[1].as_u64().unwrap() as u32;
            let want_h = s[2].as_u64().unwrap() as u8;
            let want_g = s[3].as_str().map(str::to_string);
            let mut diffs = Vec::new();
            for (k, (&g, &w)) in got_f.iter().zip(&want_f).enumerate() {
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
                if (got_b >> k) & 1 != (want_b >> k) & 1 {
                    diffs.push(format!(
                        "{name} got {} want {}",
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
            if diffs.is_empty() {
                diffs.push(
                    "digest only: the full states are stale, rerun MOTOR_FIXTURE_FULL=1".into(),
                );
            }
            bad.push(format!("{name} frame {i}: {}", diffs.join("; ")));
            break;
        }
    }
    (traces, frames, bad)
}

/// FNV-1a 64 over a file's bytes, as motor.fixture.mjs writes it in arena2.json.
fn fnv64(bytes: &[u8]) -> String {
    let h = bytes.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{h:016x}")
}

#[test]
fn motor_matches_js_bit_for_bit() {
    // MOTOR_FIXTURES names a soak run's folder (motor.fixture.mjs MOTOR_SOAK) in place of the committed one
    if let Ok(d) = std::env::var("MOTOR_FIXTURES") {
        let (traces, frames, bad) = replay(&format!("{d}/"), &full(&format!("{d}/full.json")));
        println!("motor soak: {traces} traces, {frames} frames");
        assert!(
            bad.is_empty(),
            "{} traces part from the JS:\n{}",
            bad.len(),
            bad.join("\n")
        );
        return;
    }
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/");
    let full = full(&format!("{root}motor-full/full.json"));
    let (mut traces, mut frames, mut bad) = replay(&format!("{root}motor/"), &full);
    // The ARENA2 traces are regenerated from the game data, never committed; arena2.json says what a run must hold.
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{root}motor/arena2.json")).expect("arena2.json"),
    )
    .unwrap();
    let real = format!("{root}motor-arena2/");
    if std::path::Path::new(&real).exists() {
        for (f, want) in manifest["files"].as_object().unwrap() {
            let bytes = std::fs::read(format!("{real}{f}")).unwrap();
            assert_eq!(
                (bytes.len() as u64, fnv64(&bytes)),
                (
                    want[0].as_u64().unwrap(),
                    want[1].as_str().unwrap().to_string()
                ),
                "{f} differs from arena2.json: rerun node conformance/run-all.mjs"
            );
        }
        let (t, n, b) = replay(&real, &full);
        assert_eq!(t, manifest["traces"].as_array().unwrap().len());
        (traces, frames) = (traces + t, frames + n);
        bad.extend(b);
    } else {
        println!("motor conformance: no {real}; ARENA2 traces skipped (set ARENA2_PATH, run node conformance/run-all.mjs)");
    }
    println!("motor conformance: {traces} traces, {frames} frames");
    assert!(
        bad.is_empty(),
        "{} traces part from the JS:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert!(
        traces >= 15 && frames >= 5000,
        "too few traces: {traces} traces, {frames} frames"
    );
}
