//! More rules of the files directly in src/scenes against the JS: conformance/fixtures/scenerules/scenes_top2.json.

mod common;

use std::collections::BTreeMap;

use common::{check, f};
use dfo_scenerules::scenes::top::{landform_sites_host::*, poi_host::*};
use serde_json::{json, Value};

fn plan(v: &Value) -> BTreeMap<i64, String> {
    v.as_array().unwrap().iter().map(|r| (f(&r[0]) as i64, r[1].as_str().unwrap().to_string())).collect()
}

#[test]
fn scenes_top2_matches_js() {
    check("scenes_top2.json", 140, |name, a| match name {
        "sitesMoved" => json!(sites_moved(&plan(&a[0]), &plan(&a[1]))),
        "sameBuild" => json!(same_build(&a[0], &a[1])),
        "sameStand" => json!(same_stand(&a[0], &a[1])),
        _ => panic!("unknown case {name}"),
    });
}
