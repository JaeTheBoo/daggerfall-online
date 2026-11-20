//! The map's quest marks against the JS: conformance/fixtures/scenerules/ui_quest_marks.json.

mod common;

use common::{check, f};
use dfo_scenerules::ui::quest::quest_marks::*;
use dfo_scenerules::ui::top::event_map_marks::MarkBox;
use serde_json::{json, Value};

#[test]
fn ui_quest_marks_match_js() {
    let pixel_of = |find: &Value| match find["locationName"].as_str() {
        Some("Daggerfall") => Some(json!({ "x": 207, "y": 213 })),
        Some("Wayrest") => Some(json!({ "x": 800, "y": 300 })),
        Some("Riften") => Some(json!({ "x": 3100, "y": 2400 })),
        Some("Bad") => Some(json!({ "x": 1.5, "y": 2 })),
        _ => None,
    };
    check("ui_quest_marks.json", 15, |name, a| match name {
        "timeLeftWords" => json!(time_left_words(f(&a[0]))),
        "questMapMarks" => json!(quest_map_marks(&a[0], &a[1], &pixel_of)),
        "readQuestMarks" => {
            let b = &a[1];
            json!(read_quest_marks(&a[0], MarkBox { x0: f(&b["x0"]), y0: f(&b["y0"]), w: f(&b["w"]), h: f(&b["h"]) }))
        }
        "questMarksKey" => json!(quest_marks_key(a[0].as_array().unwrap())),
        _ => panic!("unknown case {name}"),
    });
}
