//! The talk's tone for Project Legacy's rows against the JS (conformance/dfo-rulesx/b_talk_tone.mjs).
mod common;

use std::cell::RefCell;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesx::talk_tone::{answer_legacy_row, legacy_ctx};

#[test]
fn talk_tone_matches_the_js() {
    check("b_talk_tone.json", 240, |name, a| match name {
        "legacyAnswer" => {
            let (hears, tone, target, deed_hears) =
                (a[0] == true, f(&a[1]) as i64, a[3] == true, a[4].as_u64().unwrap());
            let group = a[2].as_f64().map(|g| g as i64);
            let log = RefCell::new(Vec::<Value>::new());
            let mut living = |t: i32| log.borrow_mut().push(json!(["heard", t]));
            let got = answer_legacy_row(
                hears,
                tone,
                group,
                target.then_some(&mut living as &mut dyn FnMut(i32)),
                |to, taste, heard| {
                    log.borrow_mut().push(json!(["answer", taste]));
                    assert_eq!(to, tone);
                    if hears {
                        for _ in 0..deed_hears {
                            heard();
                        }
                        "deed"
                    } else {
                        "topic"
                    }
                },
            );
            json!({ "got": got, "log": log.into_inner(), "heardBy": true })
        }
        "legacyCtx" => {
            let towns: Vec<(u32, Option<String>)> =
                a[4].as_array().unwrap().iter().map(|t| (f(&t[0]) as u32, t[1].as_str().map(String::from))).collect();
            legacy_ctx(f(&a[0]), f(&a[1]), f(&a[2]), &a[3], |id| {
                towns.iter().find(|(k, _)| *k == id).and_then(|(_, n)| n.clone())
            })
        }
        _ => panic!("unknown case {name}"),
    });
}
