//! src/systems/quest/onlineGuard.js and src/systems/quest/castMarkers.js against the JS: conformance/fixtures/rulesc/a_quest_small.json.

mod common;

use dfo_rulesc::systems::quest::cast_markers::lay_cast_markers;
use dfo_rulesc::systems::quest::online_guard as g;
use serde_json::{json, Value};

#[test]
fn quest_small() {
    common::check("a_quest_small.json", 35, |name, a| match name {
        "guardWindows" => {
            let (k, w) = g::ONLINE_GUARD_WINDOWS[0];
            json!({ k: { "place": w.place, "delaySeconds": w.delay_seconds, "lengthSeconds": w.length_seconds } })
        }
        "guardSteps" => {
            let want = common::cases("a_quest_small.json")
                .into_iter()
                .find(|c| c[0] == "guardSteps" && c[1][0] == a[0])
                .unwrap()[2]
                .clone();
            let win = g::ONLINE_GUARD_WINDOWS[0].1;
            let mut s = g::GuardState::default();
            let out: Vec<Value> = want
                .as_array()
                .unwrap()
                .iter()
                .map(|step| {
                    let (here, now) = (step[0].as_bool().unwrap(), common::f(&step[1]));
                    let open = g::guard_window_step(&mut s, here, now, &win);
                    json!([here, common::num(now), open, s.anchor.map(common::num), s.away])
                })
                .collect();
            Value::Array(out)
        }
        "layCastMarkers" => {
            let mut site = a[2].clone();
            let moved = lay_cast_markers(&mut site, &a[3]);
            json!([moved, site])
        }
        _ => panic!("unknown case {name}"),
    });
}
