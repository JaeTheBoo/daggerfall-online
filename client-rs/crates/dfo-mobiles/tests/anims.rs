//! The neutral rig's clips match the JS (conformance/assets/anims.mjs): every clip sampled over its length and the
//! mouse direction map. Without the fixture (`node conformance/run-all.mjs` not run) the test passes empty.
use dfo_mobiles::anims::{clip, direction_to_strike, sample_clip, MOUSE_DIRECTIONS, STRIKES};
use serde_json::Value;
use std::collections::BTreeMap;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/anims.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

#[test]
fn clips_sample_as_the_js() {
    let Some(fx) = fixture() else { return };
    assert_eq!(fx["strikes"].as_array().unwrap().len(), STRIKES.len());
    for (d, row) in MOUSE_DIRECTIONS.iter().zip(fx["dirs"].as_array().unwrap()) {
        assert_eq!(row[0].as_str().unwrap(), *d);
        assert_eq!(direction_to_strike(d), row[1].as_str(), "{d}");
    }
    let mut n = 0;
    for s in fx["samples"].as_array().unwrap() {
        let (g, name) = (s["g"].as_str().unwrap(), s["name"].as_str().unwrap());
        let c = clip(g, name).unwrap_or_else(|| panic!("{g}.{name} missing"));
        let got = sample_clip(c, s["t"].as_f64().unwrap());
        if s["s"].is_null() {
            assert!(got.is_none(), "{g}.{name} at {} should be done", s["t"]);
            continue;
        }
        let want: BTreeMap<&str, f64> =
            s["s"].as_array().unwrap().iter().map(|r| (r[0].as_str().unwrap(), r[1].as_f64().unwrap())).collect();
        let got: BTreeMap<&str, f64> = got.unwrap().into_iter().collect();
        assert_eq!(got.len(), want.len(), "{g}.{name}");
        for (k, w) in want {
            assert!((got[k] - w).abs() <= 1e-12, "{g}.{name} {k} at {}: {} vs {w}", s["t"], got[k]);
        }
        n += 1;
    }
    assert!(n > 500);
}
