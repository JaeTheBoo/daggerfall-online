//! src/scenes/gsLedHost.js's stand ask (ledKind, ledMarks, ledTerms, ledGrant) against the JS
//! (conformance/dfo-rulesw/f_stand.mjs).
mod common;

use common::check;
use dfo_rulesw::stand_ask::*;
use serde_json::{json, Value};

#[test]
fn f_stand() {
    check("f_stand.json", 1000, |name, a| match name {
        "standAsk" => {
            let f = &a[0];
            let has = f.get("entity").is_some();
            let marks = if has { Value::Object(led_marks(f)) } else { Value::Null };
            let terms = if has { Value::Object(led_terms(f)) } else { Value::Null };
            json!([led_kind(f), marks, terms, Value::Object(led_grant(f))])
        }
        other => panic!("unknown case {other}"),
    });
}
