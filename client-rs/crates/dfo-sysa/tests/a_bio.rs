//! Holds part a's biography effects to the JS: each case in conformance/fixtures/sysa/a_bio.json is
//! `[name, args, answer]`, written by conformance/sysa/a_bio.mjs.

mod common;

use common::{f, num, same};
use serde_json::{json, Value};

use dfo_items::ItemRules;
use dfo_sysa::biography as bio;

fn strs(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().map(|s| s.as_str().unwrap_or("").to_string()).collect()
}

fn run(rules: &ItemRules, name: &str, a: &[Value]) -> Value {
    match name {
        "bio.apply" => {
            let mut e = a[0].clone();
            let r = bio::apply_biography_effect(&mut e, a[1].as_str().unwrap_or(""), rules);
            let item = r.item.map(|i| json!([i.group, i.template_index, i.material.map(num)]));
            json!([r.kind, e, item])
        }
        "bio.digest" => {
            let fx = strs(&a[0]);
            let tags: Vec<String> = fx.iter().enumerate().map(|(q, x)| bio::tag_effect(x, q as f64)).collect();
            json!([bio::digest_rep_changes(&fx, 5), bio::biography_skill_bonuses(&fx), tags])
        }
        "bio.material" => num(bio::weapon_to_armor_material(f(&a[0]))),
        _ => json!(format!("#unknown case {name}")),
    }
}

#[test]
fn biography_matches_the_js() {
    let rules = ItemRules::default();
    let all = common::cases("a_bio.json");
    assert!(all.len() >= 550, "a_bio.json shrank: {}", all.len());
    let mut failed = Vec::new();
    let mut kinds = std::collections::BTreeSet::new();
    for c in &all {
        let (name, a, want) = (c[0].as_str().unwrap_or(""), c[1].as_array().cloned().unwrap_or_default(), &c[2]);
        if name == "bio.apply" {
            kinds.insert(want[0].to_string());
        }
        let got = run(&rules, name, &a);
        if !same(&got, want) && failed.len() < 8 {
            failed.push(format!("{name}({})\n  js:   {want}\n  rust: {got}", Value::from(a)));
        }
    }
    assert!(failed.is_empty(), "cases differ:\n{}", failed.join("\n"));
    assert!(kinds.len() >= 12, "too few kinds of effect proved: {kinds:?}");
}
