//! src/systems/questlines/qlLineRunner.js rows and waitingWords, and src/systems/questlines/qlLines.js opensWords, held to the JS
//! (`conformance/rulesd/quest_line_rows.mjs`).

mod common;

use std::collections::BTreeMap;

use dfo_quest::questlines::layer::LineRecord;
use dfo_quest::questlines::lines::{line_by_id, LineProbe, Need};
use dfo_rulesd::systems::questlines::line_rows::{opens_words, rows};
use serde_json::{json, Value};

use common::f;

struct Probe {
    level: i64,
    done: Vec<String>,
    online: bool,
    registered: bool,
    needs: Value,
}

fn need_key(n: Need) -> &'static str {
    match n {
        Need::LootRarity => "lootRarity",
        Need::KingsGambit => "kingsGambit",
        Need::Naval => "naval",
        Need::Renown => "renown",
        Need::Starfall => "starfall",
    }
}

impl LineProbe for Probe {
    fn level(&self) -> i64 {
        self.level
    }
    fn line_done(&self, id: &str) -> bool {
        self.done.iter().any(|d| d == id)
    }
    fn online(&self) -> bool {
        self.online
    }
    fn registered(&self) -> bool {
        self.registered
    }
    fn need(&self, n: Need) -> bool {
        self.needs[need_key(n)].as_bool().unwrap_or(true)
    }
}

fn record(v: &Value) -> LineRecord {
    let map = |k: &str| -> BTreeMap<String, Value> {
        v[k].as_object().map(|o| o.iter().map(|(a, b)| (a.clone(), b.clone())).collect()).unwrap_or_default()
    };
    LineRecord {
        step: f(&v["step"]) as usize,
        outcomes: map("outcomes"),
        done: v["done"].as_bool().unwrap_or(false),
        wait: f(&v["wait"]),
        claims: map("claims").into_iter().filter_map(|(k, s)| s.as_str().map(|s| (k, s.to_string()))).collect(),
        begun: f(&v["begun"]),
        lettered: f(&v["lettered"]),
        aside: v["aside"].as_bool().unwrap_or(false),
        taken: v["taken"].as_bool().unwrap_or(false),
        stalled: v["stalled"].as_bool().unwrap_or(false),
        retry: v["retry"].as_bool().unwrap_or(false),
    }
}

#[test]
fn line_rows_match_js() {
    common::check("quest_line_rows.json", 400, |name, args| match name {
        "opensWords" => {
            let l = line_by_id(args[0].as_str().unwrap()).unwrap();
            let p = &args[1];
            let probe = Probe {
                level: f(&p["level"]) as i64,
                done: p["done"].as_array().unwrap().iter().map(|d| d.as_str().unwrap().to_string()).collect(),
                online: p["online"].as_bool().unwrap(),
                registered: p["registered"].as_bool().unwrap(),
                needs: p["needs"].clone(),
            };
            json!(opens_words(l, &probe, f(&args[2]) as usize))
        }
        "rows" => {
            let a = &args[0];
            let lines: BTreeMap<String, LineRecord> =
                a["lines"].as_object().unwrap().iter().map(|(k, v)| (k.clone(), record(v))).collect();
            let env = &a["env"];
            let service = env["service"].as_bool().unwrap();
            let probe = Probe {
                level: f(&env["level"]) as i64,
                done: lines.iter().filter(|(_, r)| r.done).map(|(k, _)| k.clone()).collect(),
                online: service && env["online"].as_bool().unwrap(),
                registered: service && !env["guest"].as_bool().unwrap(),
                needs: a["needs"].clone(),
            };
            let running = a["running"].as_array().unwrap();
            let step_quest = |q: &str| running.iter().find(|r| r[0] == q).map(|r| r[1].as_bool().unwrap());
            let asked = a["asked"].as_array().unwrap();
            let refused = |line: &str, step: usize| {
                asked
                    .iter()
                    .find(|c| {
                        c[0] == line
                            && f(&c[1]) as usize == step
                            && matches!(c[3].as_str(), Some("ql-closed") | Some("ql-body"))
                    })
                    .map(|c| c[3].as_str().unwrap().to_string())
            };
            serde_json::to_value(rows(&lines, &probe, &step_quest, &refused)).unwrap()
        }
        _ => panic!("unknown case {name}"),
    });
}
