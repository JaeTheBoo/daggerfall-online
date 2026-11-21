//! A bundle's contents in the Aurum shop, against the JS (conformance/dfo-rulesn/g_shop_bundle.mjs).
mod common;

use std::collections::HashMap;

use common::check;
use dfo_rulesn::shop_bundle::shop_bundle_rows;
use serde_json::{json, Value};

#[test]
fn bundle_rows_match_js() {
    // the names and kind words, the host's text, as the first case hands them over
    let mut names: HashMap<String, String> = HashMap::new();
    let mut kinds: HashMap<String, String> = HashMap::new();
    check("g_shop_bundle.json", 151, |name, a| {
        let strs =
            |v: &Value| v.as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect::<Vec<_>>();
        if name == "names" {
            let ids = strs(&a[0]);
            let rows = shop_bundle_rows(
                &json!({}),
                &ids.iter().map(String::as_str).collect::<Vec<_>>(),
                |w| w.id.into(),
                |_| None,
            );
            let got = common::cases("g_shop_bundle.json")[0][2].clone();
            for ((id, r), want) in ids.iter().zip(&rows).zip(got.as_array().unwrap()) {
                names.insert(id.clone(), want[0].as_str().unwrap().into());
                let kind = id.split(':').next().unwrap().to_string();
                assert!(r.kind == kind, "a kind falls back to itself");
                kinds.insert(kind, want[1].as_str().unwrap().into());
            }
            return Value::Array(
                ids.iter().map(|id| json!([names[id], kinds[id.split(':').next().unwrap()]])).collect(),
            );
        }
        let gives = strs(&a[1]);
        let rows = shop_bundle_rows(
            &a[0],
            &gives.iter().map(String::as_str).collect::<Vec<_>>(),
            |w| names[w.id].clone(),
            |k| kinds.get(k).cloned(),
        );
        Value::Array(
            rows.into_iter()
                .map(|r| json!({"id": r.id, "name": r.name, "kind": r.kind, "held": r.held, "part": r.part}))
                .collect(),
        )
    });
}
