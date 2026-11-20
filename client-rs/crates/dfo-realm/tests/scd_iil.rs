//! Improved Interior Lighting's flicker against the JS (conformance/assets/scd.mjs `iil`): the same rolls and steps,
//! the intensities hashed. Skips without the fixture.

use dfo_realm::iil::{iil_torch_color, step_flicker, Flicker, IilSettings};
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
fn fnv(bytes: &[u8]) -> String {
    let mut h: u32 = 0x811c9dc5;
    for &b in bytes {
        h = (h ^ b as u32).wrapping_mul(0x01000193);
    }
    format!("{h:08x}")
}
fn f64s(v: &[f64]) -> String {
    fnv(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}

#[test]
fn the_flicker_matches_the_js() {
    let Some(fx) = fixture("iil") else { return };
    let n = |v: &Value| v.as_f64().unwrap();
    for s in fx["steps"].as_array().unwrap() {
        let f = [n(&s["f"][0]), n(&s["f"][1]), n(&s["f"][2])];
        let (strength, base) = (n(&s["strength"]), n(&s["base"]));
        let mut st = Flicker { intensity: base, wait: 0.0 };
        let mut out = Vec::new();
        for (dt, r) in s["dts"].as_array().unwrap().iter().zip(s["rolls"].as_array().unwrap()) {
            out.push(step_flicker(&mut st, base, f, strength, n(dt), || n(r)));
        }
        assert_eq!(f64s(&out), s["out"].as_str().unwrap());
        assert_eq!(st.wait, n(&s["wait"]));
    }
    let t = iil_torch_color(&IilSettings::default()).unwrap();
    let want: Vec<f64> = fx["torch"].as_array().unwrap().iter().map(n).collect();
    assert_eq!(t.to_vec(), want);
}
