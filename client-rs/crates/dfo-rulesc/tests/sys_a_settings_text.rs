//! src/systems/settings/settingsText.js against the JS: conformance/fixtures/rulesc/a_settings_text.json.

mod common;

use dfo_rulesc::systems::settings::text as t;
use serde_json::json;

#[test]
fn settings_text() {
    common::check("a_settings_text.json", 5, |name, a| match name {
        "labels" => json!(t::SETTINGS_LABELS.iter().map(|(k, v)| [k, v]).collect::<Vec<_>>()),
        "info" => json!(t::SETTINGS_INFO.iter().map(|(k, v)| [k, v]).collect::<Vec<_>>()),
        "lookup" => {
            let k = a[0].as_str().unwrap();
            json!([t::settings_label(k), t::settings_info(k)])
        }
        _ => panic!("unknown case {name}"),
    });
}
