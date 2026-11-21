//! The riding sprite's trot and sound match the JS (conformance/assets/riding.mjs): a scripted ride frame for frame
//! on the same seeded roll, and the screen rects. Without the fixture the test passes empty.
use dfo_fpview::riding::{riding_rect, RideInput, RideMode, RidingAnimator};
use serde_json::Value;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/riding.json");
    Some(serde_json::from_str(&std::fs::read_to_string(p).ok()?).expect("fixture is JSON"))
}

fn mulberry32(seed: u32) -> impl FnMut() -> f64 {
    let mut a = seed;
    move || {
        a = a.wrapping_add(0x6d2b79f5);
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        ((t ^ (t >> 14)) as f64) / 4294967296.0
    }
}

fn input(i: usize) -> RideInput {
    use RideMode::*;
    RideInput {
        mode: [Horse, Horse, Horse, Cart, Horse, Foot, Dragon][(i / 60) % 7],
        standing_still: i % 47 < 6,
        grounded: i % 89 != 3,
        paused: i % 131 == 7,
        moving_less_than_half_speed: (i / 23).is_multiple_of(3),
        running: i.is_multiple_of(5),
        walking: (i / 37) % 4 == 1,
        sound_volume: (i % 10) as f64 / 9.0,
    }
}

#[test]
fn ride_matches() {
    let Some(fx) = fixture() else { return };
    let mut rolls = mulberry32(5);
    let mut a = RidingAnimator::default();
    for (i, w) in fx["frames"].as_array().unwrap().iter().enumerate() {
        if i % 300 == 0 {
            a.mount(if i % 600 != 0 { RideMode::Cart } else { RideMode::Horse }, rolls());
        }
        let got = a.update([0.016, 0.05, 0.13, 0.3][i % 4], &input(i), &mut rolls);
        assert_eq!(u64::from(got.frame), w["frame"].as_u64().unwrap(), "frame {i}");
        assert_eq!(got.clip, w["clip"].as_str(), "clip {i}");
        assert_eq!(got.playing, w["playing"].as_bool().unwrap(), "playing {i}");
        assert_eq!(got.volume.to_bits(), w["volume"].as_f64().unwrap().to_bits(), "volume {i}");
        assert_eq!(got.pitch, w["pitch"].as_f64().unwrap(), "pitch {i}");
        assert_eq!(got.neigh, w["neigh"].as_bool().unwrap(), "neigh {i}");
    }
    for r in fx["rects"].as_array().unwrap() {
        let p = |v: &Value| [v[0].as_f64().unwrap(), v[1].as_f64().unwrap()];
        let got = riding_rect(p(&r[0]), p(&r[1]), r[2].as_f64().unwrap());
        let w = &r[3];
        assert_eq!(
            got,
            [w["x"].as_f64().unwrap(), w["y"].as_f64().unwrap(), w["w"].as_f64().unwrap(), w["h"].as_f64().unwrap()]
        );
    }
}
