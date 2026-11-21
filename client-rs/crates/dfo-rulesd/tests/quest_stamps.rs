//! src/systems/quest/questStamps.js's rest held to the JS (`conformance/rulesd/quest_stamps.mjs`).

mod common;

use dfo_rulesd::systems::quest::stamps as s;
use serde_json::Value;

use common::f;

#[test]
fn stamps_match_the_js() {
    common::check("quest_stamps.json", 20, |name, args| match name {
        "legacy" => {
            let mut t = args[0].clone();
            s::shift_legacy_own_stamps(&mut t, f(&args[1]));
            t
        }
        "mark" => {
            let mut t = args[0].clone();
            s::mark_own_clock(&mut t, f(&args[1]));
            t
        }
        "block" => s::quest_block_on_own_clock(&args[0]),
        _ => Value::Null,
    });
}
