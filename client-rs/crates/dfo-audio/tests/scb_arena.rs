//! The Shattered Hour's air (dfo_audio::sd_air) against the JS (conformance/assets/scb_arena.mjs, src/scenes/
//! src/scenes/superDungeon/sdAir.js): the made loops from made voices (length, FNV of the f32 bytes, picked samples), the
//! events in a window and the wind's breath. Skips when the fixture is missing.

use dfo_audio::sd_air::*;
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_arena.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_arena)");
            None
        }
    }
}

fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ u32::from(b)).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}

/// The fixture's made voice: the same LCG the .mjs runs, into f32.
fn voice(n: usize, seed: i32) -> Vec<f32> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s = s.wrapping_mul(1103515245).wrapping_add(12345);
            (f64::from((s as u32) >> 8) / 16_777_216.0 * 2.0 - 1.0) as f32
        })
        .collect()
}

fn same(a: &[f32], w: &Value, what: &str) {
    assert_eq!(a.len() as u64, w["n"].as_u64().unwrap(), "{what} n");
    let bytes: Vec<u8> = a.iter().flat_map(|x| x.to_le_bytes()).collect();
    for (k, i) in [0usize, 1, 17, 1000, a.len() / 2, a.len() - 1].iter().enumerate() {
        assert_eq!(f64::from(a[*i]), w["at"][k].as_f64().unwrap(), "{what} sample {i}");
    }
    assert_eq!(fnv(&bytes), w["hash"].as_str().unwrap(), "{what} hash");
}

#[test]
fn sd_air_matches_js() {
    let Some(j) = fixture() else { return };
    let a = &j["air"];
    let (clunk, grind, bell, moan) = (voice(3000, 1), voice(5200, 2), voice(9000, 3), voice(7700, 4));
    same(&clunk, &a["voices"]["clunk"], "clunk voice");
    same(&moan, &a["voices"]["moan"], "moan voice");
    same(&build_hour_works(Some(&clunk), Some(&grind), SND_RATE), &a["works"], "works");
    same(&build_orrery_hum(Some(&bell), SND_RATE), &a["hum"], "hum");
    same(&build_void_wind(Some(&moan), SND_RATE), &a["wind"], "wind");
    same(&build_arena_gears(Some(&grind), SND_RATE), &a["gears"], "gears");
    for c in a["events"].as_array().unwrap() {
        let got = sd_air_events(c["a"].as_f64().unwrap(), c["b"].as_f64().unwrap());
        let want = c["out"].as_array().unwrap();
        assert_eq!(got.len(), want.len(), "events {} {}", c["a"], c["b"]);
        for (e, w) in got.iter().zip(want) {
            assert_eq!(e.t, w["t"].as_f64().unwrap(), "event t");
            assert_eq!(e.kind, w["kind"].as_str().unwrap());
            assert_eq!(e.clip, w["clip"].as_i64().unwrap());
            assert_eq!((e.volume, e.pitch), (w["volume"].as_f64().unwrap(), w["pitch"].as_f64().unwrap()), "{w}");
            assert!((e.az - w["az"].as_f64().unwrap()).abs() < 1e-12, "event az {w}");
            assert_eq!(e.lift, w["lift"].as_f64().unwrap());
        }
    }
    for c in a["gain"].as_array().unwrap() {
        let (got, want) = (sd_air_wind_gain(c["s"].as_f64().unwrap()), c["out"].as_f64().unwrap());
        assert!((got - want).abs() <= 1e-12, "gain {}: {got} != {want}", c["s"]);
    }
}
