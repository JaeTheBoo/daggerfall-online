//! The world-data variants against the JS: conformance/fixtures/sysb/sw_variants.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::world_data_variants::WorldDataVariants;

fn new_index(name: &str) -> f64 {
    match name {
        "Newtown" => 42.0,
        "Far" => 7.0,
        _ => -1.0,
    }
}

#[test]
fn sw_variants_matches_js() {
    check("sw_variants.json", 1, |_, a| {
        let mut w = WorldDataVariants::default();
        let mut out = Vec::new();
        for s in a[0].as_array().unwrap() {
            let st = |i: usize| s[i].as_str().unwrap_or("");
            let r = match s[0].as_str().unwrap() {
                "loc" => json!(w.set_location_variant(f(&s[1]), f(&s[2]), st(3))),
                "newloc" => json!(w.set_new_location_variant(f(&s[1]), new_index(st(2)), st(3))),
                "block" => json!(w.set_block_variant(st(1), st(2), f(&s[3]))),
                "bld" => json!(w.set_building_variant(st(1), f(&s[2]), st(3), f(&s[4]))),
                "getloc" => {
                    let (v, n) = w.get_location_variant(f(&s[1]));
                    json!({ "variant": v, "newLocation": n })
                }
                "here" => json!(w.get_block_variant_here(st(1))),
                "bhere" => json!(w.get_building_variant_here(st(1), f(&s[2]), st(3))),
                "last" => {
                    w.set_last_location_key_to(f(&s[1]), f(&s[2]));
                    Value::Null
                }
                "read" => {
                    w.note_reading_location(f(&s[1]), f(&s[2]));
                    Value::Null
                }
                "keys" => json!([num(w.last_location_key()), num(w.reading_location_key())]),
                "any" => json!(w.any_block_variant()),
                "gb" => json!(w.get_block_variant(f(&s[1]), f(&s[2]), st(3))),
                "gbl" => json!(w.get_building_variant(f(&s[1]), f(&s[2]), st(3), f(&s[4]))),
                "save" => w.save_data(),
                "restore" => {
                    w.restore(&s[1]);
                    Value::Null
                }
                _ => {
                    w.clear();
                    Value::Null
                }
            };
            out.push(r);
        }
        Value::Array(out)
    });
}
