//! src/ui/packSort.js sortedItems and sortInPlace against the JS: conformance/fixtures/rulese/scenes_pack_sort.json.

mod common;

use dfo_rulese::scenes::pack_sort as p;
use serde_json::{json, Value};

fn facts(v: &Value) -> Option<p::SortFacts> {
    (!v.is_null()).then(|| p::SortFacts {
        quest: v["quest"].as_bool().unwrap(),
        page: common::f(&v["page"]),
        rank: common::f(&v["rank"]),
        horse: v["horse"].as_bool().unwrap(),
        name: v["name"].as_str().unwrap().into(),
        value: common::f(&v["value"]),
        quickslot: v["quickslot"].as_str().map(String::from),
    })
}

#[test]
fn pack_sort() {
    common::check("scenes_pack_sort.json", 300, |name, a| match name {
        "SORT_STORE_KINDS" => json!(p::SORT_STORE_KINDS),
        "sortedItems" => {
            let items: Vec<Option<p::SortFacts>> = a[0].as_array().unwrap().iter().map(facts).collect();
            let order = p::sorted_order(&items);
            json!([order, p::sort_moves(&items), order.len()])
        }
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn collation_reads_numbers_and_sets_case_aside() {
    use std::cmp::Ordering::*;
    assert_eq!(p::collate("Dagger 9", "Dagger 10"), Less);
    assert_eq!(p::collate("iron dagger", "Iron Dagger"), Equal);
    assert_eq!(p::collate("Élan", "Elan"), Equal);
    assert_eq!(p::collate("", "a"), Less);
}
