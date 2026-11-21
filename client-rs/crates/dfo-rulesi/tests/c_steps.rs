//! The Unmoored Steps' frame against the JS (conformance/dfo-rulesi/c_steps.mjs).
mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_events::elite::span::Step;
use dfo_rulesi::sd_steps_ride::{sd_breath_band, sd_step_key, Body, Course, SdStepsRide};
use dfo_worldrules::sd::steps::Checkpoint;

fn course(v: &Value) -> Course {
    Course {
        steps: v["steps"].as_array().unwrap().iter().map(|s| (Step::from_json(s), f(&s["span"]))).collect(),
        checkpoints: v["checkpoints"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| Checkpoint { x: f(&c["x"]), y: f(&c["y"]), z: f(&c["z"]), r: f(&c["r"]) })
            .collect(),
        end: f(&v["end"]),
    }
}
fn v3(a: [f64; 3]) -> Value {
    json!([num(a[0]), num(a[1]), num(a[2])])
}

fn ride(a: &[Value]) -> Value {
    let mut r = SdStepsRide::new(course(&a[0]), a[1].as_bool().unwrap());
    let mut out = vec![];
    for (n, fr) in a[2].as_array().unwrap().iter().enumerate() {
        let b = &fr["body"];
        let body = (!b.is_null()).then(|| Body {
            grounded: b["grounded"].as_bool().unwrap(),
            jumping: b["jumping"].as_bool().unwrap(),
            ground_key: b["groundKey"].as_str().map(String::from),
            pos: Some([f(&b["pos"][0]), f(&b["pos"][1]), f(&b["pos"][2])]),
        });
        let o = r.ride(f(&fr["t"]), f(&fr["dt"]), body.as_ref(), fr["live"].as_bool().unwrap());
        out.push(json!({
            "ret": o.cast_back.map_or(Value::Null, v3),
            "carry": o.carry.map_or(Value::Null, v3),
            "move": o.push.map_or(Value::Null, |(dx, up)| json!([num(dx), 0, 0, up])),
            "T": if n % 15 == 0 { json!(r.steps.iter().map(|s| v3(s.t)).collect::<Vec<_>>()) } else { Value::Null },
        }));
    }
    Value::Array(out)
}

#[test]
fn steps_conform() {
    check("c_steps.json", 15, |name, a| match name {
        "band" => sd_breath_band(&course(&a[0]), a[1].as_bool().unwrap()).map_or(Value::Null, |(x, y)| json!([x, y])),
        "ride" => ride(a),
        "stepKey" => json!(sd_step_key(f(&a[0]))),
        o => panic!("unknown case {o}"),
    });
}
