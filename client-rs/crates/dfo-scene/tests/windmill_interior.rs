//! The windmill's room against the JS bake (conformance/assets/windmill_interior.mjs): every field the bake writes, record for
//! record. Skips without the fixture.

use dfo_scene::windmill_interior::{windmill_interior, windmill_sub_record};
use serde_json::Value;
use std::path::PathBuf;

/// Every key of `js` (recursively) holds the same value in `rs`.
fn covers(rs: &Value, js: &Value, at: &str) {
    match js {
        Value::Object(m) => m.iter().for_each(|(k, v)| covers(&rs[k], v, &format!("{at}.{k}"))),
        Value::Array(a) => {
            assert_eq!(rs.as_array().map(Vec::len), Some(a.len()), "{at} length");
            a.iter().enumerate().for_each(|(i, v)| covers(&rs[i], v, &format!("{at}[{i}]")));
        }
        _ => assert_eq!(rs, js, "{at}"),
    }
}

#[test]
fn windmill_room_matches_the_bake() {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../conformance/fixtures/assets/windmill_interior.json");
    let Ok(text) = std::fs::read_to_string(p) else {
        eprintln!("windmill: no fixture, skipped");
        return;
    };
    let fx: Value = serde_json::from_str(&text).expect("fixture is JSON");
    covers(&serde_json::to_value(windmill_interior()).unwrap(), &fx["interior"], "interior");
}

#[test]
fn the_sub_record_is_an_empty_exterior_round_the_room() {
    let s = windmill_sub_record();
    assert!(s.exterior.block3d_object_records.is_empty() && s.exterior.header.num3d_object_records == 0);
    assert_eq!(s.interior.block3d_object_records.len(), 16);
    assert_eq!(s.interior.header.num_people_records, 1);
}
