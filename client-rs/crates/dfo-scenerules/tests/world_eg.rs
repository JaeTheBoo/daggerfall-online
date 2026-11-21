//! The Spire's flagged-back world rules against the JS: conformance/fixtures/scenerules/world_eg.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::world::eg_hall_rules::eg_lane_open_ends;
use dfo_scenerules::world::eg_lights::{eg_floor_under, eg_spire_lights, SpireAsk};
use serde_json::{json, Value};

#[test]
fn world_eg_matches_js() {
    check("world_eg.json", 200, |name, a| match name {
        "laneOpen" => {
            let spec = &a[0];
            let l = &spec["lanes"][f(&a[1]) as usize];
            json!(eg_lane_open_ends(spec, l))
        }
        "laneOpenAll" => {
            let spec = &a[0];
            json!(spec["lanes"].as_array().unwrap().iter().map(|l| eg_lane_open_ends(spec, l)).collect::<Vec<_>>())
        }
        "floorUnder" => num(eg_floor_under(&a[0], f(&a[1]), f(&a[2]), a[3].as_f64())),
        "spireLights" => {
            let o = &a[1];
            let ask = SpireAsk {
                witness: o["witness"] == json!(true),
                still: o["still"] == json!(true),
                safety: o["palette"]["safety"].as_array().map(|c| [f(&c[0]), f(&c[1]), f(&c[2])]),
            };
            let ys = a[2].clone();
            let lights = eg_spire_lights(&a[0], 1_000_000.0, ask, &|s: &Value| {
                s.as_str().and_then(|k| ys.get(k)).and_then(Value::as_f64)
            });
            json!(lights
                .into_iter()
                .map(|l| json!({
                    "k": l.k, "x": num(l.p[0]), "y": num(l.p[1]), "z": num(l.p[2]), "h": num(l.h), "w": num(l.w),
                    "r": num(l.r), "c": l.c, "a": num(l.a), "f": num(l.f),
                }))
                .collect::<Vec<_>>())
        }
        _ => panic!("unknown case {name}"),
    });
}
