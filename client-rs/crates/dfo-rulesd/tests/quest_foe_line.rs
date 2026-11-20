//! src/systems/quest/questFoeLine.js held to the JS (`conformance/rulesd/quest_foe_line.mjs`).

mod common;
mod netkit;
mod quest_kit;

use dfo_quest::quest::LogEntry;
use dfo_rulesd::systems::quest::foe_line as fl;
use serde_json::{json, Value};

#[test]
fn foe_line_matches_the_js() {
    common::check("quest_foe_line.json", 250, |name, args| match name {
        "prefix" => json!(fl::QUEST_FOE_PREFIX),
        "title" => json!(fl::quest_title_of(args[0].as_str())),
        "line" => {
            let syms: Vec<&str> = args[1].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            let Some(mut q) = Some(netkit::st(args, 0)).filter(|n| !n.is_empty()).and_then(quest_kit::parse) else {
                return json!([[fl::quest_foe_line(None, "x")], [fl::quest_foe_line(None, "x")]]);
            };
            let mut out = Vec::new();
            for stage in 0..3 {
                if stage == 1 {
                    q.log.push(LogEntry { step: 0, message: 1010, time: 0.0 });
                }
                if stage == 2 {
                    q.complete = true;
                }
                out.push(syms.iter().map(|s| fl::quest_foe_line(Some(&q), s)).collect::<Vec<_>>());
            }
            Value::from(out.into_iter().map(|v| json!(v)).collect::<Vec<_>>())
        }
        _ => panic!("unknown case {name}"),
    });
}
