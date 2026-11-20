//! The Elite Gates' air and fall (`dfo_scene::elite::{atmos, fall}`) against the JS's (conformance/assets/egair.mjs):
//! each band's air value for value, and the fall camera over a sweep, bit for bit. Without the fixture it skips.

use std::path::PathBuf;

use dfo_scene::elite::atmos::{eg_atmos_of, Atmos};
use dfo_scene::elite::fall::{eg_fall_camera, eg_fall_depth, eg_fall_pitch, FALL_SPAN};
use dfo_scene::elite::keyart::key_art;
use serde_json::{json, Map, Value};

fn fixture() -> Option<Value> {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/egair.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

/// The air as the JS's object.
fn atmos_json(a: &Atmos) -> Value {
    let sky: Map<String, Value> = a.sky.iter().map(|(k, c)| (k.to_string(), json!(c))).collect();
    json!({
        "fog": { "mode": "exp", "density": a.fog_density, "color": a.fog_color },
        "tri": { "sky": a.tri_sky, "equator": a.tri_equator, "ground": a.tri_ground },
        "key": { "scale": a.key_scale, "dir": a.key_dir, "color": a.key_color },
        "grade": { "adaptKey": a.grade[0], "adaptMax": a.grade[1], "bloom": a.grade[2], "vignette": a.grade[3], "contrast": a.grade[4] },
        "lamp": a.lamp,
        "motes": a.motes.iter().map(|m| json!({ "kind": m.kind, "n": m.n, "lo": m.lo, "hi": m.hi })).collect::<Vec<_>>(),
        "sky": sky,
    })
}

/// Every number as an f64 (JSON's 1 and 1.0 are one number to the JS).
fn floats(v: &Value) -> Value {
    match v {
        Value::Number(n) => json!(n.as_f64().unwrap()),
        Value::Array(a) => Value::Array(a.iter().map(floats).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), floats(x))).collect()),
        x => x.clone(),
    }
}

#[test]
fn air_and_fall_match_the_js() {
    let Some(fx) = fixture() else {
        eprintln!("egair: no fixture, skipped");
        return;
    };
    let key = key_art();
    let rgba = key.rgba.iter().fold(0x811c9dc5u32, |h, &b| (h ^ b as u32).wrapping_mul(0x01000193));
    assert_eq!(json!({ "w": key.width, "h": key.height, "rgba": format!("{rgba:08x}") }), fx["key"], "key art");
    for band in 0..4 {
        assert_eq!(floats(&atmos_json(&eg_atmos_of(band))), floats(&fx["atmos"][band as usize]), "band {band}");
    }
    for (b, want) in [-2, 0, 3, 7].iter().zip(fx["clamp"].as_array().unwrap()) {
        assert_eq!(eg_atmos_of(*b), eg_atmos_of(want.as_i64().unwrap() as i32), "clamp {b}");
    }
    assert_eq!(FALL_SPAN, fx["span"].as_f64().unwrap());
    for s in fx["fall"].as_array().unwrap() {
        let (t, aspect) = (s["t"].as_f64().unwrap(), s["aspect"].as_f64().unwrap());
        assert_eq!(eg_fall_depth(t), s["depth"].as_f64().unwrap(), "depth {t}");
        assert_eq!(eg_fall_pitch(t), s["pitch"].as_f64().unwrap(), "pitch {t}");
        let c = eg_fall_camera(t, aspect);
        let f = |v: &[f32]| v.iter().map(|&x| x as f64).collect::<Vec<_>>();
        let g = |v: &Value| v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect::<Vec<_>>();
        assert_eq!(f(&c.eye), g(&s["eye"]), "eye {t}");
        assert_eq!(f(&c.view), g(&s["view"]), "view {t} {aspect}");
        assert_eq!(f(&c.proj), g(&s["proj"]), "proj {t} {aspect}");
    }
}
