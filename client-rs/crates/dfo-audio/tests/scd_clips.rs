//! DAGGER.SND's named clips, the swing and the hit against the JS (conformance/assets/scd.mjs `sound`). Skips
//! without the fixture.

use dfo_audio::clips::{hit_sound_for, sound, swing_sound_for, Swinger};
use serde_json::Value;

fn fixture(section: &str) -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/scd.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("scd: no fixture, skipped");
        return None;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    Some(fx[section].clone())
}

#[test]
fn the_clips_match_the_js() {
    let Some(fx) = fixture("sound") else { return };
    let table = fx["table"].as_array().unwrap();
    assert_eq!(table.len(), sound::NAMED.len());
    for row in table {
        let name = row[0].as_str().unwrap();
        let v = sound::NAMED.iter().find(|n| n.0 == name).unwrap_or_else(|| panic!("{name}")).1;
        assert_eq!(row[1].as_i64().unwrap(), v as i64, "{name}");
    }
    for s in fx["swing"].as_array().unwrap() {
        let w = match s[0].as_u64() {
            Some(t) => Swinger::Weapon { template: t as u32, custom: None },
            None => Swinger::Fist,
        };
        assert_eq!(swing_sound_for(w) as i64, s[1].as_i64().unwrap(), "{s}");
    }
    for h in fx["hits"].as_array().unwrap() {
        assert_eq!(hit_sound_for(h[0].as_bool().unwrap(), h[1].as_f64().unwrap()) as i64, h[2].as_i64().unwrap());
    }
}
