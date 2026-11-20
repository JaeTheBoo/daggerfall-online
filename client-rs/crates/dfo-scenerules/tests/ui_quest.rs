//! The quest lens's words and news against the JS: conformance/fixtures/scenerules/ui_quest.json.

mod common;

use common::check;
use dfo_scenerules::ui::quest::quest_lens::*;
use serde_json::{json, Value};

fn quest(v: &Value) -> NewsQuest {
    NewsQuest {
        id: v["id"].clone(),
        title: v["title"].clone(),
        main: v["main"].clone(),
        clock_seconds: v["clockSeconds"].as_f64(),
        urgent: v["urgent"].as_bool().unwrap(),
        entries: v["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| NewsEntry {
                key: e["key"].as_str().unwrap().into(),
                step_id: e["stepID"].clone(),
                message_id: e["messageID"].clone(),
            })
            .collect(),
        done: v["objectivesDone"].as_array().unwrap().iter().map(|o| (o["id"].clone(), o["text"].clone())).collect(),
    }
}

#[test]
fn ui_quest_matches_js() {
    let mut news = QuestNews::default();
    check("ui_quest.json", 20, |name, a| match name {
        "targetWords" => {
            json!(target_words(&a[0])
                .map(|w| json!({ "where": w.where_, "note": w.note, "find": w.find, "town": w.town })))
        }
        "locationInRegionText" => json!(location_in_region_text(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "currentObjective" => current_objective(&a[0]),
        "look" => {
            let quests: Vec<NewsQuest> = a[0].as_array().unwrap().iter().map(quest).collect();
            let ended: Vec<(Value, bool)> =
                a[1].as_array().unwrap().iter().map(|e| (e["id"].clone(), e["success"].as_bool().unwrap())).collect();
            json!(news.look(&quests, &ended, a[2].as_array().unwrap()))
        }
        _ => panic!("unknown case {name}"),
    });
}
