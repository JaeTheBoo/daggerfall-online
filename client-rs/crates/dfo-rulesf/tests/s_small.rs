//! The small top-level systems files against the JS: conformance/fixtures/rulesf/s_small.json.

mod common;

use dfo_rulesf::systems::racial_live;
use serde_json::Value;

#[test]
fn small_files_match_js() {
    common::check("s_small.json", 10, |name, a| match name {
        "liveVampirism" => racial_live::live_vampirism(&a[0]).cloned().unwrap_or(Value::Null),
        _ => panic!("unknown case {name}"),
    });
}
