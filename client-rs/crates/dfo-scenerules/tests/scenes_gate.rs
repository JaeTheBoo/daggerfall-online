//! The Oblivion gate's scene rules against the JS: conformance/fixtures/scenerules/scenes_gate.json.

mod common;

use common::{check, f, num};
use dfo_events::gate::brain::{AtkWord, Captive};
use dfo_scenerules::scenes::gate::*;
use serde_json::{json, Value};

#[test]
fn gate_matches_js() {
    check("scenes_gate.json", 450, |name, a| match name {
        "screenBearing" => num(screen_bearing([f(&a[0][0]), f(&a[0][1])], f(&a[1]))),
        "wayOut" => {
            let (cx, cz, r) = (f(&a[0][0]), f(&a[0][1]), f(&a[0][2]));
            let inside = |x: f64, z: f64| (x - cx).powi(2) + (z - cz).powi(2) < r * r;
            way_out(inside, f(&a[1]), f(&a[2]), f(&a[3]) as usize)
                .map_or(Value::Null, |w| json!({ "dir": [num(w.dir[0]), num(w.dir[1])], "m": num(w.m) }))
        }
        "orderPeril" => order_peril(&a[0], a[1].as_f64()).map_or(Value::Null, |o| {
            let mut v = json!({ "t": o.t, "now": o.now, "color": o.color, "arrow": o.arrow.map(num) });
            for (k, x) in [("name", o.name), ("order", o.order)] {
                if !x.is_null() {
                    v[k] = x;
                }
            }
            if v["t"].is_null() {
                v.as_object_mut().unwrap().remove("t");
            }
            v
        }),
        "spoilsKeep" => {
            let k = spoils_keep(f(&a[0]), f(&a[1]));
            json!({ "centre": k.centre.map(num).to_vec(), "r": num(k.r), "floorY": num(k.floor_y) })
        }
        "gateSeatRegion" => gate_seat_region(f(&a[0]), None).map_or(Value::Null, num),
        "vanguardLine" => json!(vanguard_line(&a[0], a[1].as_str().unwrap())),
        "captiveShown" => {
            let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_f64).unwrap_or(f64::NAN);
            let cp = a[0].as_object().map(|_| Captive {
                at: n(&a[0], "at"),
                n: 0.0,
                f: 0.0,
                w: n(&a[0], "w"),
                s: n(&a[0], "s"),
            });
            let atk = a[1].as_object().map(|_| AtkWord {
                i: n(&a[1], "i"),
                a: n(&a[1], "a"),
                at: n(&a[1], "at"),
                x: 0.0,
                z: 0.0,
                yw: 0.0,
                tg: vec![],
                pk: None,
            });
            json!(captive_shown(cp.as_ref(), atk.as_ref(), a[2].as_bool().unwrap(), a[3].as_bool().unwrap(), f(&a[4])))
        }
        _ => panic!("unknown case {name}"),
    });
}
