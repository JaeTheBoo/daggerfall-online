//! src/systems/quest/questLists.js held to the JS (`conformance/rulesd/quest_lists.mjs`).

mod common;
mod netkit;
mod quest_kit;

use std::collections::HashMap;

use dfo_rulesd::systems::quest::quest_lists::{select_quest, QuestData, QuestLists};
use serde_json::{json, Value};

use common::f;

fn row(q: &QuestData) -> Value {
    json!([q.name, q.group, q.membership.map(String::from), q.min_req, q.one_time, q.adult])
}

fn pools(p: &[(i32, Vec<QuestData>)]) -> Value {
    Value::Array(p.iter().map(|(g, l)| json!([g, l.iter().map(row).collect::<Vec<_>>()])).collect())
}

fn names(p: Option<Vec<QuestData>>) -> Value {
    p.map_or(Value::Null, |l| json!(l.iter().map(|q| q.name.as_str()).collect::<Vec<_>>().join(" ")))
}

fn load(registered: &[&str], mods: &HashMap<String, String>, nudity: bool) -> QuestLists {
    let read = |name: &str| -> Option<String> {
        if name == "Classic" || name == "DFU" {
            let p = quest_kit::root().join(format!("vendor/dfu-quests/Tables/QuestList-{name}.txt"));
            let t = std::fs::read_to_string(p).ok()?;
            return Some(t.strip_prefix('\u{feff}').unwrap_or(&t).to_string());
        }
        mods.get(name).cloned()
    };
    QuestLists::load(&read, registered, nudity)
}

#[test]
fn quest_lists_match_the_js() {
    let all = common::cases("quest_lists.json");
    let full = all
        .iter()
        .find(|c| c[0] == "load" && !c[1][0].as_array().unwrap().is_empty())
        .expect("the registered load case");
    let registered: Vec<String> = full[1][0].as_array().unwrap().iter().map(|v| v.as_str().unwrap().into()).collect();
    let registered: Vec<&str> = registered.iter().map(String::as_str).collect();
    let mods: HashMap<String, String> =
        full[1][1].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().into())).collect();
    let base = load(&registered, &mods, false);

    common::check("quest_lists.json", 300, |name, args| match name {
        "load" => {
            let regs: Vec<&str> = args[0].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
            let l = load(&regs, &mods, false);
            json!({ "guilds": pools(&l.guilds), "social": pools(&l.social),
                    "init": l.init.iter().map(row).collect::<Vec<_>>() })
        }
        "meta" => {
            base.find_quest_meta(netkit::st(args, 0)).map_or(Value::Null, |m| json!([m.scope, m.group, m.quest.name]))
        }
        "guildPool" | "socialPool" => {
            let mut l = load(&registered, &mods, netkit::b(args, 0));
            let g = f(&args[1]) as i32;
            let mut out = Vec::new();
            for rep in args[3].as_array().unwrap() {
                for x in args[4].as_array().unwrap() {
                    let (rep, x) = (f(rep) as i32, f(x) as i32);
                    out.push(names(if name == "guildPool" {
                        let s = netkit::st(args, 2).chars().next().unwrap();
                        l.guild_quest_pool(g, s, rep, x)
                    } else {
                        l.social_quest_pool(g, netkit::b(args, 2), rep, x)
                    }));
                }
            }
            Value::Array(out)
        }
        "select" => {
            let pool: Option<Vec<QuestData>> = args[0].as_array().map(|a| {
                a.iter()
                    .map(|n| QuestData {
                        name: n.as_str().unwrap().into(),
                        group: String::new(),
                        membership: None,
                        min_req: 0,
                        one_time: false,
                        adult: false,
                    })
                    .collect()
            });
            let rolls: Vec<f64> = args[2].as_array().unwrap().iter().map(f).collect();
            let mut i = 0;
            let mut roll = || {
                i += 1;
                rolls[i - 1]
            };
            let mut loads = Vec::new();
            let mut ld = |q: &QuestData| -> Result<Option<String>, String> {
                loads.push(q.name.clone());
                match args[1][&q.name].as_str().unwrap() {
                    "throw" => Err("no".into()),
                    "null" => Ok(None),
                    _ => Ok(Some(q.name.clone())),
                }
            };
            let got = select_quest(pool.as_deref(), &mut roll, &mut ld);
            json!([got, loads])
        }
        "oneTime" => {
            let mut l = load(&registered, &mods, false);
            if !netkit::b(args, 0) {
                l.mark_one_time_accepted("MODZ");
            }
            let mut out = Vec::new();
            for op in args[1].as_array().unwrap() {
                let s = |i: usize| op[i].as_str().unwrap();
                out.push(match s(0) {
                    "has" => json!(l.has_accepted_one_time(s(1))),
                    "note" => {
                        l.note_quest_started(s(1), op[2].as_bool().unwrap());
                        Value::Null
                    }
                    "mark" => {
                        l.mark_one_time_accepted(s(1));
                        Value::Null
                    }
                    _ => {
                        let st = s(2).chars().next().unwrap();
                        names(l.guild_quest_pool(f(&op[1]) as i32, st, f(&op[3]) as i32, f(&op[4]) as i32))
                    }
                });
            }
            json!([out, l.one_time_accepted])
        }
        _ => panic!("unknown case {name}"),
    });
}
