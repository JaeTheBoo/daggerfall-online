//! src/systems/frontWords.js frontCardLine, against the JS.

mod common;
mod netkit;

use dfo_rulesd::js::number_to_string;
use dfo_rulesd::systems::front_words::front_card_line;
use serde_json::json;

#[test]
fn front_words() {
    common::check("sys_front_words.json", 200, |name, args| match name {
        "frontCardLine" => {
            let now = if args[0].is_null() { f64::NAN } else { common::f(&args[0]) };
            json!(front_card_line(now, common::f(&args[1]), &|ms| format!("@{}", number_to_string(ms))))
        }
        _ => panic!("unknown case {name}"),
    });
}
