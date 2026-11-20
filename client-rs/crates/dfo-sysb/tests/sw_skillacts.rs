//! The hall's training against the JS: conformance/fixtures/sysb/sw_skillacts.json.

mod common;

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_sysb::sw::skill_acts as sa;

#[test]
fn sw_skillacts_matches_js() {
    check("sw_skillacts.json", 2300, |name, a| match name {
        "hallKey" => json!(sa::hall_key(&a[0])),
        "hallKeyOf" => json!(sa::hall_key_of(&a[0])),
        "trainWhy" => {
            let last = (!a[4].is_null()).then(|| f(&a[4]));
            sa::train_why(&a[0], f(&a[1]), a[2] == json!(true), f(&a[3]), last, f(&a[5]))
                .map_or(Value::Null, |w| json!(w.word()))
        }
        "paidOf" => num(sa::paid_of(&a[0])),
        "lineBox" => sa::line_box(a[0].as_str().unwrap_or("")),
        _ => panic!("unknown case {name}"),
    });
}

#[test]
fn train_session_and_records() {
    let s = sa::train_session(9.0, true);
    assert_eq!(s["advanceMinutes"], json!(3 * 60 + 4 * 24 * 60));
    assert_eq!(sa::train_answer_record(true, true), Some(5221));
    assert_eq!(sa::train_answer_record(false, true), Some(4023));
    assert_eq!(sa::train_answer_record(false, false), None);
    assert_eq!(sa::train_refusal_record(Some(sa::TrainWhy::Skilled)), Some(4022));
}
