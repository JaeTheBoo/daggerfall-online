//! src/systems/questlines/qlLadders.js held to the JS (`conformance/rulesd/quest_ladders.mjs`).

mod common;
mod netkit;
mod quest_kit;

use dfo_rulesd::systems::quest::quest_lists::QuestLists;
use dfo_rulesd::systems::questlines::ladders::{guild_of_membership, ladders};
use dfo_society::guild_words::English;
use dfo_society::guilds::{Membership, Memberships};
use serde_json::{json, Value};

use common::f;

fn lists() -> QuestLists {
    let read = |name: &str| -> Option<String> {
        let p = quest_kit::root().join(format!("vendor/dfu-quests/Tables/QuestList-{name}.txt"));
        let t = std::fs::read_to_string(p).ok()?;
        Some(t.strip_prefix('\u{feff}').unwrap_or(&t).to_string())
    };
    QuestLists::load(&read, &[], false)
}

#[test]
fn ladders_match_the_js() {
    let ql = lists();
    common::check("quest_ladders.json", 140, |name, args| match name {
        "guildOf" => json!(guild_of_membership(netkit::st(args, 0)).map(|g| g.name)),
        "ladders" => {
            let book: Memberships = args[0]
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, m)| {
                    let mem = Membership {
                        guild: m["guild"].as_str().unwrap().into(),
                        rank: f(&m["rank"]) as i64,
                        last_rank_change: 0.0,
                        probation: false,
                    };
                    (k.parse().unwrap(), mem)
                })
                .collect();
            let done: Vec<&str> = args[1].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            let got = ladders(&book, &ql.guilds, &|n| done.contains(&n), f(&args[2]), netkit::b(args, 3), &English);
            Value::Array(
                got.iter()
                    .map(|l| {
                        let rungs: Vec<Value> = l
                            .rungs
                            .iter()
                            .map(|r| {
                                let qs: Vec<Value> = r
                                    .quests
                                    .iter()
                                    .map(|q| json!({"name": q.name, "done": q.done, "flagship": q.flagship}))
                                    .collect();
                                json!({"rank": r.rank, "title": r.title, "reached": r.reached, "quests": qs})
                            })
                            .collect();
                        json!({"key": l.key, "group": l.group, "factionId": l.faction_id, "rank": l.rank,
                               "rankTitle": l.rank_title, "rungs": rungs})
                    })
                    .collect(),
            )
        }
        _ => panic!("unknown case {name}"),
    });
}
