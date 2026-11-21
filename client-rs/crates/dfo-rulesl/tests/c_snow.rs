//! src/scenes/snowCoverHost.js createSnowCover `readNow` against the JS (conformance/dfo-rulesl/c_snow.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesl::snow_read::read_now;
use dfo_travel::air::AirParams;
use dfo_travel::snowpack::PackPoint;

fn pack(v: &Value) -> Vec<f32> {
    v.as_array().unwrap().iter().map(|x| f(x) as f32).collect()
}

#[test]
fn c_snow() {
    check("c_snow.json", 400, |name, a| match name {
        "readNow" => {
            let pt = PackPoint {
                i: 0,
                j: 0,
                x: 0.0,
                z: 0.0,
                p: AirParams::default(),
                ceil: 0.0,
                top: 0,
                n: f(&a[3]) as usize,
                swe: pack(&a[0]),
                prev: pack(&a[1]),
                step: f(&a[2]),
                origin: 0.0,
                empty: false,
                spin: None,
            };
            let (t, b) = read_now(&pt, f(&a[4]), f(&a[5]), f(&a[6]));
            let l = |x: [f32; 3]| json!(x.map(|v| num(f64::from(v))));
            json!({ "target": l(t), "build": l(b) })
        }
        _ => panic!("unknown case {name}"),
    });
}
