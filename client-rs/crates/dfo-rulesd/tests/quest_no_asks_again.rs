//! quest/noAsksAgain.js held to the JS (`conformance/rulesd/quest_no_asks_again.mjs`).

mod common;
mod netkit;
mod quest_kit;

use dfo_quest::questlines::state::{QlState, QL_STAMP};
use dfo_quest::Quest;
use dfo_rulesd::systems::quest::no_asks_again as n;
use serde_json::{json, Value};

use common::f;

fn quest(args: &[Value]) -> Quest {
    let mut q = quest_kit::parse(netkit::st(args, 0)).expect("parse");
    if netkit::b(args, 1) {
        q.ql = Some(QlState { stamp: QL_STAMP, ..QlState::default() });
    }
    q
}

#[test]
fn no_asks_again_matches_the_js() {
    common::check("quest_no_asks_again.json", 1500, |name, args| match name {
        "names" => {
            let q = quest_kit::parse(netkit::st(args, 0)).expect("parse");
            json!(q.tasks.iter().map(|t| t.actions.iter().map(n::names_of).collect::<Vec<_>>()).collect::<Vec<_>>())
        }
        "sheet" => {
            let mut s: Vec<String> = n::sheet_read_tasks(&quest(args)).into_iter().collect();
            s.sort();
            json!(s)
        }
        "verdicts" => json!(n::prompts_that_ask_again(&quest(args))
            .into_iter()
            .map(|(t, i, v)| json!([t, i, v.no, v.clears]))
            .collect::<Vec<_>>()),
        "ask" => {
            let mut q = quest(args);
            let st = &args[2];
            let set: Vec<&str> = st["set"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            let done: Vec<(&str, usize)> = st["done"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p[0].as_str().unwrap(), f(&p[1]) as usize))
                .collect();
            for t in &mut q.tasks {
                t.triggered = set.contains(&t.symbol.name.as_str());
                let tn = t.symbol.name.clone();
                for (i, a) in t.actions.iter_mut().enumerate() {
                    a.is_complete = done.contains(&(tn.as_str(), i));
                }
            }
            let plan = n::ask_again(&q);
            let mut log = Vec::new();
            for r in &plan {
                if r.clear_task {
                    log.push(r.task.clone());
                }
                log.push(r.no.clone());
            }
            let mut flipped: Vec<(String, usize)> = plan.iter().map(|r| (r.task.clone(), r.prompt)).collect();
            let order = |t: &str| q.tasks.iter().position(|x| x.symbol.name == t);
            flipped.sort_by_key(|(t, i)| (order(t), *i));
            json!([plan.len(), log, flipped])
        }
        _ => panic!("unknown case {name}"),
    });
}
