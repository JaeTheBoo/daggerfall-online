//! The Captain page's contracts and charts, against the JS (conformance/dfo-rulesn/m_office.mjs).
mod common;

use common::{check, f};
use dfo_rulesn::office_page::{page_charts, page_contracts};
use serde_json::{json, Value};

#[test]
fn office_page_matches_js() {
    check("m_office.json", 400, |_, a| {
        let contracts = a[0].as_array().unwrap();
        let charts = a[1].as_array().unwrap();
        let rows: Vec<Value> = page_contracts(contracts, f(&a[2]))
            .into_iter()
            .map(|r| json!({ "title": r.title, "state": r.state, "done": false, "line": r.line }))
            .collect();
        let marks: Vec<Value> =
            page_charts(charts).into_iter().map(|(t, l)| json!({ "title": t, "line": l })).collect();
        json!([rows, marks])
    });
}
