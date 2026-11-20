//! src/systems/quest/questGuidance.js against the JS: conformance/fixtures/rulesc/a_quest_guidance.json.

mod common;

use dfo_rulesc::systems::quest::guidance as g;
use serde_json::{json, Value};

fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

fn mark_json(m: &g::QuestMark) -> Value {
    json!({ "at": m.at.map(common::num), "name": m.name, "followed": m.followed })
}

fn mark_of(v: &Value) -> g::QuestMark {
    g::QuestMark {
        at: [0, 1, 2].map(|i| common::f(&v["at"][i])),
        name: v["name"].as_str().unwrap().into(),
        followed: v["followed"].as_bool().unwrap(),
    }
}

#[test]
fn quest_guidance() {
    common::check("a_quest_guidance.json", 45, |name, a| match name {
        "consts" => json!([g::GUIDANCE_PREF, g::GUIDANCE_TIERS]),
        "questEnded" => Value::Array(arr(&a[0]).iter().map(|b| json!(g::quest_ended(Some(b)))).collect()),
        "dungeonQuestMarks" => {
            let r = g::MarkReaders {
                box_of: &|s| s.get("box").cloned(),
                followed_id: a[3].as_str(),
                item_name: &|_, r| r.get("itemName").and_then(Value::as_str).map(String::from),
                foe_name: &|f| f.get("label").and_then(Value::as_str).map(String::from),
                behaviour_of: &|f| f.get("questBehaviour").filter(|b| !b.is_null()).cloned(),
            };
            let got = g::dungeon_quest_marks(&arr(&a[0]), &arr(&a[1]), &arr(&a[2]), &r);
            Value::Array(got.iter().map(mark_json).collect())
        }
        "questCompassPick" => {
            let marks: Vec<g::QuestMark> = arr(&a[0]).iter().map(mark_of).collect();
            let feet = a[1].as_array().map(|f| [0, 1, 2].map(|i| common::f(&f[i])));
            json!(g::quest_compass_pick(&marks, feet).map(|p| p.map(common::num)))
        }
        "townQuestBuildings" => {
            let map_id = (a[1] != "#undefined").then_some(&a[1]);
            let got = g::town_quest_buildings(&arr(&a[0]), map_id, a[2].as_str());
            Value::Array(got.iter().map(|t| json!({ "buildingKey": t.building_key, "followed": t.followed })).collect())
        }
        "townBuildingLocal" => Value::Array(
            arr(&a[0])
                .iter()
                .map(|s| json!(g::town_building_local(s, 4096.0 / 40.0).map(|p| p.map(common::num))))
                .collect(),
        ),
        _ => panic!("unknown case {name}"),
    });
}
