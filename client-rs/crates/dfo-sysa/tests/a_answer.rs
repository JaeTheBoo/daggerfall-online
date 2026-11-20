//! Holds part a's talk answer rules to the JS: each case in conformance/fixtures/sysa/a_answer.json is
//! `[name, args, answer]`, written by conformance/sysa/a_answer.mjs.

mod common;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_sysa::answer_pipeline as ap;

fn run(name: &str, a: &[Value]) -> Value {
    match name {
        "ans.qindex" => json!(ap::get_classic_question_index(f(&a[0]))),
        "ans.org" => num(ap::organization_info_record(f(&a[0]))),
        "ans.lookups" => json!(ap::REGIONAL_LOOKUP_INDEXES),
        "ans.key" => json!(ap::check_location_key_for_regional_building(f(&a[0]), f(&a[1]), f(&a[2]))),
        "ans.dungeon" => {
            let line = |id: i64| (id != 477).then(|| format!("Castle {id}..."));
            json!(ap::special_dungeon_name(a[0].as_str(), a[1].as_str(), line))
        }
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn answer_rules_match_the_js() {
    let all = common::cases("a_answer.json");
    assert!(all.len() >= 600, "a_answer.json shrank: {}", all.len());
    let mut failed = Vec::new();
    let mut has = 0;
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap_or(""), c[1].as_array().cloned().unwrap_or_default(), &c[2]);
        has += usize::from(name == "ans.key" && want == &json!(1));
        let got = run(name, &a);
        if !same(&got, want) && failed.len() < 8 {
            failed.push(format!("{name}({})\n  js:   {want}\n  rust: {got}", Value::from(a)));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
    assert!(has > 50, "too few keys said yes to prove the bits: {has}");
}
