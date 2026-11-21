//! The questlines' place rows laid against the JS (conformance/dfo-rulesi/e_ql.mjs).
mod common;

use common::check;
use serde_json::{json, Value};

use dfo_rulesi::ql_places::with_ql_place_rows;

#[test]
fn ql_places_conform() {
    let real = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../vendor/dfu-quests/Tables/Quests-Places.txt"),
    )
    .unwrap();
    check("e_ql.json", 3, |_, a| {
        let src = match a[0].as_str().unwrap() {
            "real" => real.as_str(),
            s => s,
        };
        let t = with_ql_place_rows(src).unwrap();
        let row = |k: &str| -> Value {
            if !t.has_value(k) {
                return Value::Null;
            }
            json!(["p1", "p2", "p3"].iter().map(|c| t.value(c, k).unwrap()).collect::<Vec<_>>())
        };
        json!({ "rows": t.row_count(), "has": t.has_value("templeArkay"), "row": row("templeArkay"), "home": row("home") })
    });
}
