//! Holds part a's condition mend on load to the JS: each case in conformance/fixtures/sysa/a_cond.json is
//! `[name, args, answer]`, written by conformance/sysa/a_cond.mjs.

mod common;

use common::same;
use serde_json::{json, Value};

use dfo_items::{Item, ItemRules};
use dfo_sysa::condition_repair::{is_questions_dagger, ConditionRepair};

#[test]
fn condition_repair_matches_the_js() {
    let rules = ItemRules::default();
    let cr = ConditionRepair::default();
    let all = common::cases("a_cond.json");
    assert!(all.len() >= 1000, "a_cond.json shrank: {}", all.len());
    let mut failed = Vec::new();
    let mut moved = 0;
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap_or(""), &c[1], &c[2]);
        let got = match name {
            "cr.unminted" => {
                let mut items = a[0].as_array().cloned().unwrap_or_default();
                let n = cr.repair_unminted_conditions(&rules, &mut items);
                json!([n, items])
            }
            "cr.repool" => {
                let mut it = a[0].clone();
                let ok = cr.repool_weapon(&rules, &mut it);
                moved += usize::from(ok);
                json!([ok, it])
            }
            "cr.dagger" => json!(Item::from_value(&a[0]).is_some_and(|i| is_questions_dagger(&i))),
            _ => Value::from(format!("#unknown case {name}")),
        };
        if !same(&got, want) && failed.len() < 10 {
            failed.push(format!("{name}({a})\n  js:   {want}\n  rust: {got}"));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
    assert!(moved > 30, "too few weapons moved to prove the pool: {moved}");
}
