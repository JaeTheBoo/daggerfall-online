//! The delve host's rules against the JS: conformance/fixtures/scenerules/scenes_delve2.json.

mod common;

use common::{check, f, num};
use dfo_scenerules::scenes::delve::delve_host::*;
use serde_json::{json, Value};

#[test]
fn scenes_delve2_matches_js() {
    check("scenes_delve2.json", 130, |name, a| match name {
        "delveStandsNone" => {
            json!(delve_stands_none(Some(&a[0]).filter(|v| !v.is_null()), a[1] == json!(true), a[2] == json!(true)))
        }
        "delveKindsFor" => json!(delve_kinds_for(a[0] == json!(true))),
        "delveKeySite" => num(delve_key_site(Some(&a[0]))),
        "delveKeyWeight" => {
            delve_key_weight(Some(&a[0])).map_or(Value::Null, |(i, j)| json!({ "i": num(i), "j": num(j) }))
        }
        "nearLine" => json!(near_line(a[0].as_str().unwrap(), f(&a[1]), a[2].as_str().unwrap())),
        "sealedLine" => json!(sealed_line(a[0].as_str().unwrap())),
        "wonLine" => json!(won_line(a[0].as_str().unwrap())),
        "failedLine" => json!(failed_line(a[0].as_str().unwrap(), &a[1])),
        _ => panic!("no case {name}"),
    });
}

#[test]
fn bits_and_toward() {
    assert_eq!(bits(0.0), 0);
    assert_eq!(bits(7.0), 3);
    assert_eq!(bits(-1.0), 32);
    assert_eq!(toward((0.0, 0.0), [0.0, 1.0, 0.0], 2.0), [0.0, 1.0, 0.0]);
    assert_eq!(toward((3.0, 4.0), [0.0, 1.0, 0.0], 5.0), [3.0, 1.0, 4.0]);
}
