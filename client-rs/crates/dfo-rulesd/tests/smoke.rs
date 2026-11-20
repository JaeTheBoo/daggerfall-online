//! The crate builds and its fixture reader finds the fixture folder.

mod common;

#[test]
fn reader_numbers() {
    assert!(common::same(&common::num(-0.0), &serde_json::json!("#num:-0")));
}
