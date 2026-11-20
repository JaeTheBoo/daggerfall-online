//! The questlines' small leftovers against the JS: conformance/fixtures/rulesf/b_questlines.json.

mod common;

use dfo_rulesf::systems::questlines::ql_law;
use serde_json::json;

#[test]
fn questlines_match_js() {
    common::check("b_questlines.json", 15, |name, a| match name {
        "BINDING_KINDS" => json!(ql_law::BINDING_KINDS),
        "QUESTLINES_PREF" => json!(ql_law::QUESTLINES_PREF),
        "QL_PLACE_ROWS" => json!(ql_law::QL_PLACE_ROWS),
        "bindingSymbols" => {
            let mut out = Vec::new();
            ql_law::binding_symbols(&a[0], &mut out);
            json!(out.into_iter().map(|(kind, name)| json!({"kind": kind, "name": name})).collect::<Vec<_>>())
        }
        _ => panic!("{name}"),
    });
}
