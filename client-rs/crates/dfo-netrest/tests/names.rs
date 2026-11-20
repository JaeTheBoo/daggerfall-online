//! The region name generators held to the JS: every case of `conformance/fixtures/netrest/names.json`.

mod common;
use common::{check, f};

use dfo_netrest::names::region as rn;
use serde_json::{json, Value};

fn opt_s(v: &Value) -> Option<&str> {
    v.as_str()
}

#[test]
fn names_match_js() {
    check("names.json", 3700, |name, a| match name {
        "hash" => json!(rn::name_hash(a[0].as_str().unwrap_or(""))),
        "mix" => json!(rn::mix_seed(f(&a[0]), f(&a[1]))),
        "race" => json!(rn::culture_of_race(opt_s(&a[0]))),
        "bank" => json!(rn::culture_of_bank(f(&a[0]))),
        "province" => json!(rn::province_of_home(opt_s(&a[0]))),
        "at" => json!(rn::culture_at(a[0].as_str().unwrap_or(""), opt_s(&a[1]), f(&a[2]))),
        "families" => json!(rn::region_families(a[0].as_str().unwrap_or(""), f(&a[1]))),
        "name" => json!(rn::region_name(
            a[0].as_str().unwrap_or(""),
            f(&a[1]),
            f(&a[2]),
            f(&a[3]),
            opt_s(&a[4]),
            a[5].as_str().unwrap_or("")
        )),
        "person" => json!(rn::seeded_person_name(f(&a[0]), f(&a[1]), f(&a[2]), opt_s(&a[3]), f(&a[4]), opt_s(&a[5]))),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn unknown_culture_is_none() {
    assert_eq!(rn::region_name("dragon", 0.0, 1.0, 5.0, None, ""), None);
    assert_eq!(rn::seeded_person_name(1.0, 9.0, 0.0, None, -1.0, None), None);
}
