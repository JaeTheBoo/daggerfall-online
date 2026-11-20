//! The reverb impulses and the pack naming match the JS on the cases conformance/assets/audiofx.mjs records from
//! src/systems/reverbPresets.js, src/systems/musicReplacement.js and src/systems/soundReplacer.js.
use std::path::PathBuf;

use dfo_audio::packs::*;
use dfo_audio::reverb::*;
use serde_json::Value;

fn fixture() -> Option<Value> {
    dfo_assets::arena2_path()?;
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/audiofx.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

macro_rules! fixture_or_skip {
    () => {
        match fixture() {
            Some(fx) => fx,
            None => {
                eprintln!("skipped: no ARENA2 or no fixture (node conformance/run-all.mjs)");
                return;
            }
        }
    };
}

#[test]
fn reverb_impulses_match() {
    let fx = fixture_or_skip!();
    for c in fx["mb"].as_array().unwrap() {
        let (mb, g) = (c["mb"].as_f64().unwrap(), c["g"].as_f64().unwrap());
        assert!((mb_to_gain(mb) - g).abs() <= 1e-15 * g.max(1.0), "{c}");
    }
    let stride = fx["impulses"]["stride"].as_u64().unwrap() as usize;
    let cases = fx["impulses"]["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 9);
    for c in cases {
        let p = reverb_preset(c["name"].as_str().unwrap()).unwrap();
        let rate = c["rate"].as_f64().unwrap();
        let got = reverb_impulse_samples(&p, rate);
        assert_eq!(got[0].len() as u64, c["length"].as_u64().unwrap(), "{} {rate}", c["name"]);
        for (ch, want) in c["channels"].as_array().unwrap().iter().enumerate() {
            let g = &got[ch];
            let first = g.iter().position(|&s| s != 0.0).map_or(-1, |i| i as i64);
            assert_eq!(first, want["first"].as_i64().unwrap(), "{} {rate} ch{ch}", c["name"]);
            let energy: f64 = g.iter().map(|&s| s as f64 * s as f64).sum();
            let we = want["energy"].as_f64().unwrap();
            assert!((energy - we).abs() <= 1e-9 * we, "{} {rate} ch{ch}: {energy} vs {we}", c["name"]);
            let every = want["every"].as_array().unwrap();
            assert_eq!(every.len(), g.len().div_ceil(stride));
            for (k, w) in every.iter().enumerate() {
                let (a, b) = (g[k * stride] as f64, w.as_f64().unwrap());
                // the same f64 maths rounded to f32; an exp() a unit off in its last place may move a sample one f32 step
                assert!(
                    (a - b).abs() <= 2.0 * f32::EPSILON as f64 * b.abs().max(1e-6),
                    "{} {rate} ch{ch} [{}]: {a} vs {b}",
                    c["name"],
                    k * stride
                );
            }
        }
    }
}

#[test]
fn pack_names_match() {
    let fx = fixture_or_skip!();
    for c in fx["keys"].as_array().unwrap() {
        let n = c["n"].as_str().unwrap();
        assert_eq!(replacement_key(n), c["key"].as_str().unwrap(), "{n}");
        let want = c["entry"].as_object().map(|e| (e["key"].as_str().unwrap().to_string(), e["ext"].as_str().unwrap()));
        assert_eq!(replacement_entry(n), want, "{n}");
    }
    let names =
        ["a/GDAY___D.wav", "song_gday___d.mp3", "gday___d.ogg", "x.mp3", "X.flac", "y.wav", "Y.m4a", "cover.png"];
    let ix = index_replacements(&names);
    let want = fx["index"].as_object().unwrap();
    assert_eq!(ix.len(), want.len());
    for (k, w) in want {
        assert_eq!(ix[k], (w["ext"].as_str().unwrap(), w["fileName"].as_str().unwrap().to_string()), "{k}");
    }
    for c in fx["sounds"].as_array().unwrap() {
        assert_eq!(sound_entry(c["n"].as_str().unwrap()), c["entry"].as_str(), "{c}");
    }
}
