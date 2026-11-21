//! src/world/landforms.js landformSitesBeyond against the JS (conformance/dfo-rulesl/h_landform.mjs).
mod common;

use common::{check, f};
use serde_json::json;

use dfo_rulesl::landform_beyond::{landform_sites_beyond, SiteRow};

#[test]
fn h_landform() {
    check("h_landform.json", 60, |name, a| match name {
        "beyond" => {
            let rows = a[0].as_array().unwrap().iter().map(|r| SiteRow {
                px: f(&r["px"]) as i32,
                py: f(&r["py"]) as i32,
                exterior: r["exterior"].as_bool().unwrap(),
                width: f(&r["width"]) as i32,
                height: f(&r["height"]) as i32,
                first_block: r["first"].as_str().unwrap(),
                town_city: r["city"].as_bool().unwrap(),
            });
            json!(landform_sites_beyond(rows).into_iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>())
        }
        _ => panic!("unknown case {name}"),
    });
}
