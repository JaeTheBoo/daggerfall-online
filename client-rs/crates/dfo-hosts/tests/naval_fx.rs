//! A sea fight's particles match the JS (conformance/assets/navalfx.mjs): the same scripted fight on the same
//! seeded random source and turning wind, every step's count, kinds and digest, and the whole draw list now and then.
//! Without the fixture the test passes empty.
use dfo_hosts::naval_fx::{NavalFx, Shot};
use dfo_mw::jsmath::v8math::{cos, sin};
use serde_json::Value;
use std::cell::Cell;

fn fixture() -> Option<Value> {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/navalfx.json");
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

fn script<R: FnMut() -> f64, W: Fn() -> [f64; 3]>(fx: &mut NavalFx<R, W>, i: usize) {
    let fi = i as f64;
    let p = [fi * 0.5, 1.0 + (i % 3) as f64, -fi * 0.25];
    let d = [cos(fi * 0.3), 0.1, sin(fi * 0.3)];
    let s = [None, Some(Shot::Grape), Some(Shot::Chain), Some(Shot::Heated)][i % 4];
    match i % 13 {
        0 => fx.shot_muzzle(p, d, 1.0 + (i % 2) as f64, s),
        1 => fx.shot_splash(p, i.is_multiple_of(2), s, [0.0, 1.0, 2.5, f64::NAN][i % 4]),
        2 => fx.shot_hit(p, d, i % 2 == 1, [1.0, 3.0, 0.0][i % 3], s),
        3 => fx.shot_tear(p, d, s),
        4 => fx.burn(p, 0.05 + (i % 3) as f64 * 0.04),
        5 => fx.glint(p, (i % 5) as f64 / 4.0, 0.05),
        6 => fx.timber(p, 1 + i % 3),
        7 => fx.smolder(p, [p[0] + 10.0, p[1], p[2] + 3.0], 0.08, 0.9),
        8 => fx.founder(p, 0.1, 6.0),
        9 => fx.drench(p, [p[0] + 3.0, p[1], p[2] - 4.0], (i % 4) as f64 / 3.0),
        10 => fx.blast(p),
        11 => fx.spout(p, true, 2.0),
        _ => fx.muzzle(p, [0.0; 3], 1.5),
    }
}

#[test]
fn fight_matches() {
    let Some(fx_json) = fixture() else { return };
    let k = Cell::new(0.0f64);
    let wind = || {
        let v = k.get();
        k.set(v + 1.0);
        [cos(v * 0.1), 0.0, sin(v * 0.1)]
    };
    let mut fx = NavalFx::new(mulberry32(7), wind);
    for row in fx_json["steps"].as_array().unwrap() {
        let i = row["i"].as_u64().unwrap() as usize;
        for e in 0..1 + i % 4 {
            script(&mut fx, i * 4 + e);
        }
        if i == 250 {
            fx.offset_all([5.0, -1.0, 2.0]);
        }
        fx.step([0.016, 0.05, 0.1, 0.0][i % 4]);
        let list = fx.draw_list();
        assert_eq!(fx.count() as u64, row["count"].as_u64().unwrap(), "step {i} count");
        let kinds: String = list
            .iter()
            .map(|q| {
                let mut s = q.kind.name()[..1].to_string();
                if q.add {
                    s.push('+');
                }
                if q.flat {
                    s.push('_');
                }
                if q.solid {
                    s.push('#');
                }
                s
            })
            .collect();
        assert_eq!(kinds, row["kinds"].as_str().unwrap(), "step {i} kinds");
        let mut sum = 0.0;
        for (j, q) in list.iter().enumerate() {
            let w = ((j % 11) + 1) as f64;
            sum += w * (q.pos[0] + 2.0 * q.pos[1] + 3.0 * q.pos[2] + q.size + q.color[3] + q.rot + q.aspect);
        }
        assert_eq!(sum.to_bits(), row["sum"].as_f64().unwrap().to_bits(), "step {i} digest {sum} vs {}", row["sum"]);
        if let Some(whole) = row["whole"].as_array() {
            for (q, w) in list.iter().zip(whole) {
                for c in 0..3 {
                    assert_eq!(q.pos[c], w["pos"][c].as_f64().unwrap(), "step {i} pos");
                }
                for c in 0..4 {
                    assert_eq!(q.color[c], w["color"][c].as_f64().unwrap(), "step {i} color");
                }
                assert_eq!(q.size, w["size"].as_f64().unwrap());
                assert_eq!(q.rot, w["rot"].as_f64().unwrap());
            }
        }
    }
}
