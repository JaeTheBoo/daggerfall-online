//! src/systems/quest/questPatches.js against the JS: conformance/fixtures/rulesc/a_quest_patches.json.

mod common;

use dfo_rulesc::systems::quest::patches as p;
use serde_json::json;

#[test]
fn quest_patches() {
    common::check("a_quest_patches.json", 40, |name, a| match name {
        "consts" => json!([p::SHAM_TRAIL_MESSAGE, p::SHAM_TRAIL_STEP, p::ENTRY_WIDTH]),
        "entryLines" => json!(p::entry_lines(a[0].as_str().unwrap(), common::f(&a[1]) as usize)),
        "apply" => match p::apply_quest_patches(a[0].as_str().unwrap(), a[1].as_str().unwrap(), p::SHAM_TRAIL_EN) {
            Ok(t) => json!({ "ok": t }),
            Err(e) => json!({ "err": e }),
        },
        _ => panic!("unknown case {name}"),
    });
}
