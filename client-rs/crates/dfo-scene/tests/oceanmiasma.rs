//! The abyss miasma (`dfo_scene::ocean_miasma`) against conformance/assets/oceanmiasma.mjs: two pits' plumes on a
//! fixed Lehmer roll, prewarmed and stepped, every puff's numbers; the size curve and the reach.

mod sdcommon;

use dfo_scene::ocean_miasma::{evaluate_size_curve, miasma_reach, Miasma};
use sdcommon::{f64s, fixture, same};
use serde_json::{json, Value};

fn lehmer(seed: f64) -> impl FnMut() -> f64 {
    let mut s = seed;
    move || {
        s = (s * 16807.0) % 2147483647.0;
        s / 2147483647.0
    }
}

const PITS: [[f64; 4]; 2] = [[72.0, 300.0, 40.0, 1.0], [7.5, 120.0, 12.0, 99.0]];

#[test]
fn miasma_matches_js() {
    let Some(want) = fixture("oceanmiasma") else { return };
    let pits: Vec<Value> = PITS
        .iter()
        .map(|&[count, height, radius, seed]| {
            let mut roll = lehmer(seed);
            let mut m = Miasma::new(count, height, radius, &mut roll);
            let frames: Vec<Value> = [1.0 / 60.0, 0.0, 0.5, 1.0 / 30.0, 3.0, 40.0, 1.0 / 60.0]
                .iter()
                .map(|&dt| {
                    m.step(dt, &mut roll);
                    let nums: Vec<f64> = m
                        .particles
                        .iter()
                        .flat_map(|q| {
                            let mut v = q.p.to_vec();
                            v.extend(q.v);
                            v.extend([q.size, q.rot, q.age, Miasma::size_of(q)]);
                            v
                        })
                        .collect();
                    json!([m.particles.len(), f64s(&nums)])
                })
                .collect();
            json!({ "rate": m.rate, "max": m.max, "frames": frames, "reach": miasma_reach(height, radius) })
        })
        .collect();
    let curve: Vec<f64> = (0..201).map(|i| evaluate_size_curve(i as f64 / 100.0 - 0.25)).collect();
    same("oceanmiasma", &json!({ "pits": pits, "curve": f64s(&curve) }), &want);
}

#[test]
fn a_puff_grows_then_fades() {
    assert_eq!(evaluate_size_curve(0.0), 0.0);
    assert_eq!(evaluate_size_curve(0.5), 1.0);
    assert_eq!(evaluate_size_curve(1.0), 0.0);
}
