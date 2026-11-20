//! src/net/realm/spoilBook.js against the JS: conformance/fixtures/rulese/files_spoil_book.json.

mod common;

use dfo_items::ItemRules;
use dfo_rulese::files::spoil_book as s;
use serde_json::{json, Value};

fn opt(v: &Value) -> Option<&Value> {
    (!v.is_null()).then_some(v)
}

#[test]
fn spoil_book() {
    let rules = ItemRules::default();
    common::check("files_spoil_book.json", 800, |name, a| match name {
        "spoilIdOf" => json!(s::spoil_id_of(a[0].as_str().unwrap(), a[1].as_str().unwrap())),
        "spoilFrameOk" => json!(s::spoil_frame_ok(&a[0])),
        "spoilTermsOf" => s::spoil_terms_of(a[0].as_str().unwrap(), &a[1], a[2].get("hd")).unwrap_or(Value::Null),
        "spoilLevelOf" => {
            let cap = if a[1].is_null() { None } else { Some(common::f(&a[1])) };
            common::num(s::spoil_level_of(common::f(&a[0]), cap))
        }
        "spoilSlotsOf" => json!(s::spoil_slots_of(&rules, a[0].as_array().unwrap())),
        "spoilsTidied" => s::spoils_tidied(opt(&a[0]), common::f(&a[1])).unwrap_or(Value::Null),
        "spoilOpenDone" => {
            let id = a[1].as_str().unwrap();
            json!([s::spoil_open(opt(&a[0]), id), s::spoil_done(opt(&a[0]), id)])
        }
        "spoilKillsHeard" => {
            s::spoil_kills_heard(opt(&a[0]), a[1].as_array().unwrap(), common::f(&a[2]), a[3] == json!(true))
                .unwrap_or(Value::Null)
        }
        "spoilTributeAsked" => {
            let (book, left) = s::spoil_tribute_asked(opt(&a[0]), common::f(&a[1]));
            json!({ "book": book, "left": common::num(left) })
        }
        "spoilKillsSpent" => s::spoil_kills_spent(opt(&a[0]), Some(&a[1])).unwrap_or(Value::Null),
        "spoilTaken" => {
            let r = &a[1];
            let slots = r["slots"].as_array().unwrap();
            let id = r["id"].as_str().unwrap();
            let (until, level) = (common::f(&r["until"]), common::f(&r["level"]));
            s::spoil_taken(opt(&a[0]), id, until, level, slots, common::f(&a[2])).unwrap_or(Value::Null)
        }
        "spoilTakenMany" => {
            let now = common::f(&a[1]);
            let mut big = None;
            for i in 0..40 {
                let slots = [json!(["g", i + 1])];
                let fi = f64::from(i);
                big = s::spoil_taken(big.as_ref(), &format!("r{i}"), now + 1000.0 + fi, 1.0 + fi, &slots, now);
            }
            big.unwrap_or(Value::Null)
        }
        "spoilShown" => json!(s::spoil_shown(a[0].as_array().unwrap(), &a[1])),
        "consts" => json!([s::SPOIL_TOLD, s::spoil_gold_key("ab1", 3)]),
        "spoilGoldAsked" => {
            let (book, left) = s::spoil_gold_asked(opt(&a[0]), &a[1]);
            json!({ "book": book, "left": common::num(left) })
        }
        "spoilPieceAsked" => {
            let need = if a[2].is_null() { 1.0 } else { common::f(&a[2]) };
            let (book, n) = s::spoil_piece_asked(&rules, opt(&a[0]), &a[1], need, a[3].as_str());
            json!({ "book": book, "n": common::num(n) })
        }
        _ => Value::String(format!("unported {name}")),
    });
}
