//! hallOfRecords.js hallOfRecordsRoll against the JS (conformance/rulesz/c_hall.mjs).
mod common;

use common::check;
use dfo_rulesz::hall_roll::hall_of_records_roll;
use serde_json::{json, Value};

#[test]
fn the_roll_of_arms_is_the_js_one() {
    check("c_hall.json", 500, |name, a| {
        assert_eq!(name, "roll");
        // the case's table: tag -> [the name it answers to, or null for any; the arms]
        let table = a[2].clone();
        let arms_of = |tag: &str, n: &str| {
            let e = table.get(tag)?;
            (e[0].is_null() || e[0] == n).then(|| e[1].clone())
        };
        let lookup: Option<&dyn Fn(&str, &str) -> Option<Value>> = if table.is_null() { None } else { Some(&arms_of) };
        json!(hall_of_records_roll(&a[0], &a[1], lookup))
    });
}
