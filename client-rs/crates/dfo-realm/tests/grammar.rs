//! Holds `dfo_realm::grammar` (DFU's French rules) to `conformance/realm/grammar.mjs`, its cases in order on one state.
mod common;

use dfo_realm::grammar::French;
use std::cell::RefCell;

#[test]
fn french_matches_js() {
    let fr = RefCell::new(French::default());
    common::run("grammar", |f, a| match f {
        "process" => {
            Some(Ok(serde_json::json!(fr.borrow_mut().process(a[0].as_str()?, a[1].as_bool()?, a[2].as_bool()?))))
        }
        _ => None,
    });
}
