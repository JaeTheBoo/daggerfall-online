//! The stock classes against the JS: conformance/fixtures/sysb/sw_stockcls.json.

mod common;

use common::{check, f};
use serde_json::json;

use dfo_sysb::sw::stock_classes as sc;

#[test]
fn sw_stockcls_matches_js() {
    check("sw_stockcls.json", 70, |name, a| match name {
        "reviseStockCareer" => sc::revise_stock_career(f(&a[0]), &a[1]),
        "reviseClassDescription" => sc::revise_class_description(f(&a[0]), &a[1]),
        "isWholeRevision" => {
            let r = sc::stock_class_revisions().iter().find(|r| a[0].as_str() == Some(r.0.as_str())).expect("a class");
            json!([sc::is_whole_revision(r), sc::revision_skills(r)])
        }
        _ => panic!("unknown case {name}"),
    });
}
