//! src/systems/item/knownItemsOnly.js against the JS: conformance/fixtures/rulesc/a_known_items.json.

mod common;

use dfo_items::templates::TemplateBook;
use dfo_rulesc::systems::item::known_only::drop_unknown_items;
use serde_json::json;

#[test]
fn known_items() {
    let book = TemplateBook::embedded(false);
    common::check("a_known_items.json", 10, |name, a| match name {
        "dropUnknownItems" => {
            let mut snap = a[0].clone();
            let gone = drop_unknown_items(&book, &mut snap);
            json!([gone, snap])
        }
        _ => panic!("unknown case {name}"),
    });
}
