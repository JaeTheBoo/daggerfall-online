//! The ground frame's law matches the JS (conformance/groundframe.fixture.mjs over src/scenes/groundFrameHost.js
//! framePixelAt and recordFrame), bit for bit. The lift, the ground and the moves are the fixture's plain sums.
use dfo_hosts::land::ground_frame::{frame_pixel_at, scale_of, Frame, RecordFrame};
use serde_json::Value;

fn fixture() -> Value {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/groundframe/record_frame.json");
    serde_json::from_str(&std::fs::read_to_string(p).expect("run conformance/groundframe.fixture.mjs")).unwrap()
}

fn f(v: &Value) -> f64 {
    if v == "NaN" {
        f64::NAN
    } else {
        v.as_f64().unwrap()
    }
}

// JSON writes -0 as 0, so a zero matches either sign; NaN matches NaN.
fn same(a: f64, v: &Value, at: &str) {
    let b = f(v);
    if (a == 0.0 && b == 0.0) || (a.is_nan() && b.is_nan()) {
        return;
    }
    assert_eq!(a.to_bits(), b.to_bits(), "{at}: {a} vs {b}");
}

#[test]
fn pixels_match() {
    let fx = fixture();
    let ps = fx["pixels"].as_array().unwrap();
    assert!(ps.len() >= 50);
    for p in ps {
        let o = &p["origin"];
        let c = &p["c"];
        let fr = Frame {
            map_origin: [o[0].as_i64().unwrap() as i32, o[1].as_i64().unwrap() as i32],
            compensation: [f(&c[0]), f(&c[1]), f(&c[2])],
        };
        let got = frame_pixel_at(&fr, f(&p["x"]), f(&p["z"]));
        let want = [p["out"][0].as_i64().unwrap() as i32, p["out"][1].as_i64().unwrap() as i32];
        assert_eq!(got, want, "{p}");
    }
}

#[test]
fn records_match() {
    let fx = fixture();
    let lift = |x: f64, z: f64, before: bool| if before { 0.01 * x } else { 0.02 * x + 0.03 * z + 1.0 };
    let height = |x: f64, z: f64| if x > 400.0 { f64::NAN } else { 100.0 + 0.1 * x - 0.05 * z };
    let bay = |x: f64, _z: f64| x < 0.0;
    let moved = |_x: f64, z: f64| 0.5 + 0.001 * z;
    let town = |x: f64, _z: f64| if x > 50.0 { 2.0 } else { 0.0 };
    let meet = |_x: f64, z: f64| if z > 0.0 { 0.25 } else { 0.0 };
    let local = |nx: f64, nz: f64| [nx / 2.0 - 10.0, nz / 2.0 + 3.0];
    let mut restands = 0;
    for r in fx["records"].as_array().unwrap() {
        let moves = r["moves"].as_bool().unwrap();
        let rf = RecordFrame {
            landform: r["landform"].as_bool().unwrap(),
            compensation_y: 7.0,
            lift: &lift,
            height: &height,
            bay: &bay,
            moved: moves.then_some(&moved as &dyn Fn(f64, f64) -> f64),
            town_moved: moves.then_some(&town as &dyn Fn(f64, f64) -> f64),
            meet_moved: moves.then_some(&meet as &dyn Fn(f64, f64) -> f64),
        };
        let y = f(&r["y"]);
        if let Some(nat) = r.get("native") {
            same(rf.ground_frame_native(f(&nat[0]), f(&nat[1]), y, local), &r["height"], &format!("native {r}"));
            continue;
        }
        let (x, z) = (f(&r["x"]), f(&r["z"]));
        same(rf.ground_frame_height(y, x, z), &r["height"], &format!("height {x},{z},{y}"));
        for s in r["restand"].as_array().unwrap() {
            let (was, frame) = (f(&s[0]), s[1].as_u64().map(|v| v as u32));
            let at = format!("restand landform {} moves {moves} at {x},{z} y {y} was {was} law {frame:?}", rf.landform);
            same(rf.restand_height(y, x, z, was, frame), &s[2], &at);
            restands += 1;
        }
    }
    assert!(restands > 1000);
    for s in fx["scales"].as_array().unwrap() {
        same(scale_of(f(&s[0])), &s[1], "scale");
    }
}
