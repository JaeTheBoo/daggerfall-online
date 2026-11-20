//! The text databases against the JS: conformance/fixtures/sysb/sw_textdb.json.

mod common;

use common::check;
use serde_json::{json, Value};

use dfo_sysb::sw::text_databases as td;

#[test]
fn sw_textdb_matches_js() {
    check("sw_textdb.json", 7, |_, a| {
        let doc = a[0].as_str();
        let rows: Vec<Value> = a[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|k| {
                let k = k.as_str().unwrap();
                json!([
                    td::has_text(doc, k),
                    td::get_text(doc, k),
                    td::database_text(doc, k, "EN"),
                    td::database_text(doc, k, "en2")
                ])
            })
            .collect();
        json!([td::has_database(doc), rows])
    });
}
