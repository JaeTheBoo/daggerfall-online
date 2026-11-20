//! src/net/stepSay.js's step words held to the JS: `conformance/net6/stepsay.mjs` ran a script of placements, time
//! scales and poses said through the real module (fixtures/net6/stepsay/steps.json); the same script here gives the
//! same words.

use dfo_net::step_say::StepSay;
use serde_json::Value;
use std::path::PathBuf;

#[test]
fn the_step_words_are_the_js_words() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/net6/stepsay/steps.json");
    let f: Value = serde_json::from_str(&std::fs::read_to_string(&p).expect("run node conformance/run-all.mjs net6"))
        .expect("JSON");
    let steps = f["steps"].as_array().expect("steps");
    assert!(steps.len() > 20);
    let mut say = StepSay::default();
    for (i, s) in steps.iter().enumerate() {
        match s["op"].as_str().unwrap() {
            "placed" => say.body_placed(s["now"].as_f64().unwrap()),
            "scale" => say.time_scale = s["n"].as_f64().unwrap(),
            "words" => assert_eq!(Value::Object(say.words(s["now"].as_f64().unwrap())), s["out"], "step {i}: {s}"),
            o => panic!("unknown op {o}"),
        }
    }
}
