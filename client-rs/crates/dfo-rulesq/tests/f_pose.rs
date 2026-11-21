//! src/net/peer/peerGather.js createGatherPose against the JS (conformance/dfo-rulesq/f_pose.mjs).
mod common;

use common::{check, f};
use dfo_audio::gather::ActState;
use dfo_rulesq::gather_pose::{GatherPose, PoseFields};
use serde_json::{json, Map, Value};

fn state(s: &Value) -> ActState {
    let i = |k: &str| s[k].as_i64().unwrap_or(0);
    let b = |k: &str| s[k] == true;
    let st = |k: &str| s[k].as_str().unwrap_or("").to_string();
    ActState {
        kind: st("kind"),
        chops: i("chops"),
        last: st("last"),
        creaked: b("creaked"),
        done: b("done"),
        strikes: i("strikes"),
        bruised: b("bruised"),
        spot: i("spot"),
        hits: s["hits"].as_array().unwrap().iter().map(|h| *h == true).collect(),
        gentle: b("gentle"),
        tracing: b("tracing"),
        reached: i("reached"),
        points: s["points"].as_array().map(Vec::len),
        slips: i("slips"),
        phase: st("phase"),
        cancelled: b("cancelled"),
        throw_m: f(&s["throwM"]),
        ..ActState::default()
    }
}

fn fields(p: PoseFields) -> Value {
    let mut m = Map::new();
    if let Some(x) = p.ga {
        m.insert("ga".into(), json!(x));
    }
    if let Some(x) = p.gb {
        m.insert("gb".into(), json!(x));
    }
    if let Some(x) = p.gm {
        m.insert("gm".into(), json!(x));
    }
    Value::Object(m)
}

#[test]
fn f_pose() {
    check("f_pose.json", 60, |name, args| {
        assert_eq!(name, "script");
        let mut pose = GatherPose::new();
        let mut held: Option<ActState> = None;
        let mut out = Vec::new();
        for op in args[0].as_array().unwrap() {
            if op[0] == "stop" {
                pose.stop();
            } else {
                let shown = &op[1];
                held = (!shown.is_null()).then(|| state(&shown["state"]));
                let id = shown["id"].as_u64();
                pose.frame(id.map(|i| (i, held.as_ref())));
            }
            out.push(fields(pose.fields(held.as_ref())));
        }
        Value::Array(out)
    });
}
