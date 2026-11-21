//! The watch's smaller laws, against the JS (conformance/dfo-rulesaa/e_small.mjs).
mod common;

use common::replay::{roster, v3};
use common::{check, f, num};
use dfo_rulesaa::civil::{civilian_hit, swing_view, CivilHit};
use dfo_rulesaa::roster::{fall_damage, led_health, player_spares, player_spares_person, zone_watch};
use serde_json::{json, Value};

fn same_ask(ask: &Value, eye: [f64; 3], dir: [f64; 3], dist: f64) -> f64 {
    let same = |x: f64, w: &Value| x.to_bits() == f(w).to_bits() || (x.is_nan() && f(w).is_nan());
    assert!((0..3).all(|k| same(eye[k], &ask[1][k]) && same(dir[k], &ask[2][k])) && same(dist, &ask[3]), "ask {ask}");
    f(&ask[4])
}

#[test]
fn small_laws_match_js() {
    check("e_small.json", 400, |name, a| match name {
        "zone" => {
            let b = &a[1];
            let hm = (!b[3].is_null()).then(|| f(&b[3]));
            let ds = if b[2].is_null() { f64::NAN } else { f(&b[2]) };
            match zone_watch(f(&b[0]), ds, hm, f(&a[0])) {
                Some((mh, ds, hm)) => json!([num(mh), num(mh), num(ds), num(hm), true]),
                None => b.clone(),
            }
        }
        "fall" => {
            let d = fall_damage(f(&a[0]));
            json!(num(if d > 0.0 { f(&a[1]) - d } else { f(&a[1]) }))
        }
        "led" => {
            let (mh, hp) = led_health(f(&a[0]), f(&a[1]), f(&a[2]), f(&a[3]), a[4] == true);
            json!([num(mh), num(hp)])
        }
        "spares" => {
            let (prot, raid, fight) = (a[0] == true, a[1] == true, a[2] == true);
            let each: Vec<bool> =
                a[3].as_array().unwrap().iter().map(|d| player_spares(d == true, prot, raid)).collect();
            json!([each, player_spares_person(raid, prot, fight)])
        }
        "view" => {
            let (eye, prot, raid) = (v3(&a[0]), a[1] == true, a[2] == true);
            let w = roster(&a[3]);
            let asks = a[4].as_array().unwrap();
            let mut at = 0;
            let mut seen = Vec::new();
            for (i, g) in w.guards.iter().enumerate() {
                if g.dead || player_spares(g.defender, prot, raid) {
                    continue;
                }
                let v = swing_view(eye, g.feet, Some(g.height), |e, d, m| {
                    at += 1;
                    same_ask(&asks[at - 1], e, d, m)
                });
                seen.push(json!([i, { "dist": num(v.dist), "inView": v.centre[0] > eye[0], "losClear": v.los_clear }]));
            }
            assert_eq!(at, asks.len(), "every ask made");
            json!(seen)
        }
        "civil" => {
            let walkers: Vec<([f64; 3], bool)> =
                a[2].as_array().unwrap().iter().map(|w| (v3(&w[0]), w[1] == true)).collect();
            let defenders: Vec<[f64; 3]> = a[3].as_array().unwrap().iter().map(v3).collect();
            let ray = &a[4];
            let hit = civilian_hit(
                v3(&a[0]),
                v3(&a[1]),
                &walkers,
                &defenders,
                |e, d, m| {
                    assert!(!ray.is_null(), "the JS cast no wall ray");
                    same_ask(ray, e, d, m)
                },
                a[5] == true,
            );
            json!(match hit {
                CivilHit::Missed => "missed".to_string(),
                CivilHit::Spared => "spared".to_string(),
                CivilHit::Murder(i) => format!("murder:{i}"),
                CivilHit::Assault(i) => format!("assault:{i}"),
            })
        }
        "saved" => {
            let w = roster(&a[0]);
            json!(w.saved().iter().map(|&i| num(w.guards[i].feet[0])).collect::<Vec<_>>())
        }
        _ => unreachable!(),
    });
}
