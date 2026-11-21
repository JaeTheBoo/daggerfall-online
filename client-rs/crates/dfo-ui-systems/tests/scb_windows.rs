//! The staff view's tags against the JS (conformance/assets/scb_windows.mjs: src/scenes/staffViewHost.js crowded, staffTagWords,
//! staffFlagKey). Skips when the fixture is missing.

use dfo_ui_systems::staff::{crowded, staff_flag_key, staff_tag_words, StaffFlag, TagMember};
use serde_json::{json, Value};

fn fixture() -> Option<Value> {
    let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/fixtures/assets/scb_windows.json");
    match std::fs::read_to_string(p) {
        Ok(s) => Some(serde_json::from_str(&s).unwrap()),
        Err(_) => {
            eprintln!("skip: no {p} (node conformance/run-part.mjs scb_windows)");
            None
        }
    }
}

fn flag(v: &Value) -> Option<StaffFlag> {
    (!v.is_null()).then(|| StaffFlag {
        level: v["level"].as_str().map(String::from),
        why: v["why"].as_str().unwrap_or("").into(),
        watch: v["watch"].as_bool().unwrap_or(false),
    })
}

#[test]
fn staff_tags_match_the_js() {
    let Some(fx) = fixture() else { return };
    let sv = &fx["staffView"];
    for (set, want) in sv["sets"].as_array().unwrap().iter().zip(sv["crowds"].as_array().unwrap()) {
        let tagged = set
            .as_array()
            .unwrap()
            .iter()
            .map(|t| {
                let s = |i: usize| t[i].as_str().unwrap().to_string();
                ([t[0].as_f64().unwrap(), t[1].as_f64().unwrap()], TagMember { id: s(2), name: s(3), line: s(4) })
            })
            .collect();
        let got: Vec<Value> = crowded(tagged)
            .iter()
            .map(|g| {
                let ids: Vec<&str> = g.members.iter().map(|m| m.id.as_str()).collect();
                json!({"key": g.key, "x": g.x, "y": g.y, "ids": ids})
            })
            .collect();
        let norm = |v: &Value| v.to_string().replace(".0,", ",").replace(".0}", "}");
        assert_eq!(norm(&Value::Array(got)), norm(want));
    }
    for c in sv["words"].as_array().unwrap() {
        let f = flag(&c["f"]);
        let got = staff_tag_words(f.as_ref(), c["n"].as_u64().unwrap() as u32, c["c"].as_bool().unwrap());
        assert_eq!(got, c["out"].as_str().unwrap(), "{c}");
    }
    for c in sv["keys"].as_array().unwrap() {
        assert_eq!(staff_flag_key(&flag(&c["f"]).unwrap()), c["out"].as_str().unwrap(), "{c}");
    }
}
