//! src/systems/quest/localizedQuest.js parseLocalizedQuest against the JS: conformance/fixtures/rulesc/a_localized_quest.json.

mod common;

use dfo_quest::table::Table;
use dfo_rulesc::systems::quest::localized::parse_localized_quest;
use serde_json::{json, Value};

#[test]
fn localized_quest() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../vendor/dfu-quests/Tables/Quests-StaticMessages.txt");
    let table = Table::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    common::check("a_localized_quest.json", 11, |name, a| match name {
        "parseLocalizedQuest" => {
            let lines: Vec<&str> = a[0].as_array().unwrap().iter().map(|l| l.as_str().unwrap()).collect();
            match parse_localized_quest(&lines, &table) {
                Ok(None) => Value::Null,
                Ok(Some(q)) => json!({ "displayName": q.display_name,
                    "messages": q.messages.iter().map(|(k, v)| json!([common::num(*k), v])).collect::<Vec<_>>() }),
                Err(e) => json!({ "err": e }),
            }
        }
        _ => panic!("unknown case {name}"),
    });
}
