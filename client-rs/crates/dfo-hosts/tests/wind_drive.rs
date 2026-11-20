//! The frame's wind matches the JS (conformance/assets/winddrive.mjs), bit for bit. Without the fixture the test
//! passes empty.
use dfo_hosts::wind_drive::{flora_sway_of, gust_clock, gust_phase_after_shift, legacy_gust, wind_drive};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/winddrive.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(f64::NAN)
}
// JSON writes -0 as 0, so a zero matches either sign.
fn same(a: f64, v: &Value, at: &str) {
    if a == 0.0 && f(v) == 0.0 {
        return;
    }
    assert_eq!(a.to_bits(), f(v).to_bits(), "{at}: {a} vs {v}");
}
fn pair(v: &Value) -> [f64; 2] {
    [f(&v[0]), f(&v[1])]
}

#[test]
fn wind_matches() {
    let Some(fx) = fixture() else { return };
    for (i, d) in fx["drives"].as_array().unwrap().iter().enumerate() {
        let tsec = f(&d["tsec"]);
        let gust = (d["envelope"].as_bool().unwrap() && !d["wind"].is_null()).then_some(1.0 + 0.01 * tsec);
        let wind = (!d["wind"].is_null()).then(|| pair(&d["wind"]));
        let dt = if d["dt"] == "NaN" { f64::NAN } else { f(&d["dt"]) };
        let got = wind_drive(wind, gust, tsec, dt);
        let o = &d["out"];
        let at = format!("drive {i}");
        assert_eq!(got.on, o["on"].as_bool().unwrap(), "{at} on");
        for c in 0..2 {
            same(got.w[c], &o["w"][c], &at);
            same(got.dir[c], &o["dir"][c], &at);
            same(got.wind_v[c], &o["windV"][c], &at);
            same(got.step[c], &o["step"][c], &at);
        }
        same(got.slider, &o["slider"], &at);
        same(got.strength01, &o["strength01"], &at);
        same(got.gust, &o["gust"], &at);
    }
    for p in fx["phases"].as_array().unwrap() {
        let off = [f(&p[1][0]), f(&p[1][1]), f(&p[1][2])];
        same(gust_phase_after_shift(f(&p[0]), off, pair(&p[2])), &p[3], "phase");
    }
    for (i, p) in fx["phases"].as_array().unwrap().iter().enumerate() {
        same(gust_clock(i as f64 * 1.3, f(&p[0])), &p[4], "clock");
    }
    for s in fx["sways"].as_array().unwrap() {
        let (a, h) = (s[0].as_i64().unwrap() as i32, f(&s[1]));
        same(flora_sway_of(a, &[504], h), &s[2], "sway");
        same(flora_sway_of(a, &[504, 505], h), &s[3], "sway set");
    }
    for l in fx["legacy"].as_array().unwrap() {
        same(legacy_gust(f(&l[0])), &l[1], "legacy");
    }
}
