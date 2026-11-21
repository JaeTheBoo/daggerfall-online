//! The dread (dfo_scene::dread) against src/world/dreadSky.js (conformance/assets/dread.mjs): its grade, its GLSL, its fade,
//! its strike schedule and a storm ticked over a minute. Skips without the fixture.

mod sdcommon;

use dfo_scene::dread::*;
use sdcommon::{f64s, fixture, same};
use serde_json::json;

const COLOURS: [[f64; 3]; 6] =
    [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.2, 0.5, 0.9], [0.9, 0.3, 0.1], [0.4, 0.4, 0.4], [0.05, 0.1, 0.02]];
const WEIGHTS: [f64; 7] = [0.0, 0.25, 0.5, 1.0, 1.5, -1.0, f64::NAN];

fn strike_rows(list: &[Strike]) -> Vec<f64> {
    list.iter()
        .flat_map(|s| [s.at_ms, s.seed as f64, s.bearing, s.distance, s.ground as u8 as f64, s.strength])
        .collect()
}

fn storm(ring: Ring, centre: Option<[f64; 3]>) -> String {
    let mut s = DreadStorm::new(ring);
    let mut rows = Vec::new();
    let mut t = 0.0;
    while t <= 60000.0 {
        let (strikes, sounds) = s.tick(1.7e12 + t, [10.0, 2.0, -30.0], 1.0, centre);
        for b in strikes {
            rows.extend([1.0, b.x, b.z, b.seed as f64, b.ground as u8 as f64, b.strength]);
        }
        for u in sounds {
            rows.extend([2.0, u.clip as f64, u.volume, u.x, u.z]);
        }
        t += 250.0;
    }
    f64s(&rows)
}

#[test]
fn dread_matches_the_js() {
    let Some(fx) = fixture("dread") else { return };
    let grade: Vec<f64> = COLOURS.iter().flat_map(|&c| WEIGHTS.iter().flat_map(move |&w| dread_grade(c, w))).collect();
    let ramp: Vec<f64> = [-1.0, 0.0, 0.1, 0.35, 0.5, 0.8, 2.0, f64::NAN].iter().flat_map(|&l| dread_ramp(l)).collect();
    let mut d = Dread::default();
    let mut fade = Vec::new();
    d.set(true, true);
    fade.extend((0..20).map(|_| d.tick(1.0)));
    d.set(false, true);
    fade.extend((0..5).map(|_| d.tick(2.5)));
    d.set(true, false);
    fade.extend([d.weight, d.on() as u8 as f64]);
    let wide = Ring { salt: 0x51ab, near: 100.0, split: 300.0, far: 900.0, near_share: 0.5 };
    let strikes = [
        strike_rows(&dread_strikes(1.7e12, 1.7e12 + 6000.0, 1.0, Ring::default())),
        strike_rows(&dread_strikes(1.7e12, 1.7e12 + 6e5, 0.6, Ring::default())),
        strike_rows(&dread_strikes(5000.0, 50000.0, 1.0, wide)),
    ]
    .map(|r| f64s(&r));
    let ring = Ring { salt: 7, near: 50.0, split: 200.0, far: 600.0, ..Ring::default() };
    let got = json!({
        "grade": f64s(&grade),
        "ramp": f64s(&ramp),
        "glsl": dread_glsl(),
        "fade": f64s(&fade),
        "slots": f64s(&[0, 1, 2, 1888888888, -5].map(|s| slot_hash(s) as f64)),
        "strikes": strikes,
        "storm": storm(Ring::default(), None),
        "stormRing": storm(ring, Some([500.0, 0.0, 500.0])),
        "thunder": f64s(&[0.0, 3999.0, 4000.0, 24999.0, 25000.0, -5.0].iter().flat_map(|&d| match thunder_of(d) {
            Some((delay, volume, clip)) => vec![delay, volume, clip as f64],
            None => vec![-1.0],
        }).collect::<Vec<_>>()),
        "glow": f64s(&[dread_cloud_glow(&[(true, 0.4), (false, 3.0), (true, 1.6)]), dread_cloud_glow(&[])]),
    });
    // thunderOf(NaN): the roll's clip with no delay or volume (NaN bits are the CPU's, so it is not hashed)
    let (delay, volume, clip) = thunder_of(f64::NAN).unwrap();
    assert!(delay.is_nan() && volume.is_nan() && clip == CLIP_ROLL);
    same("dread", &got, &fx);
}
