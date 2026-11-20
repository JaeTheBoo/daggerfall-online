//! src/systems/item/itemDiscard.js against the JS: conformance/fixtures/rulesc/a_item_discard.json.

mod common;

use dfo_items::templates::TemplateBook;
use dfo_rulesc::systems::item::discard as d;
use dfo_rulesc::systems::item::marks::Binds;
use serde_json::{json, Value};

fn keys(v: &Value) -> Vec<String> {
    v.as_array().unwrap().iter().map(|k| k.as_str().unwrap().to_string()).collect()
}

fn answer(got: d::Destroy) -> Value {
    match got {
        d::Destroy::Done { count } => json!({ "ok": true, "count": common::num(count) }),
        d::Destroy::Refused(why) => json!({ "ok": false, "reason": why }),
        // the fixture's run has no service door
        d::Destroy::AskService { .. } => json!({ "ok": false, "reason": "offline", "text": d::OFFLINE_TEXT }),
    }
}

#[test]
fn item_discard() {
    let book = TemplateBook::embedded(false);
    common::check("a_item_discard.json", 200, |name, a| match name {
        "refusal" => {
            let locked = keys(&a[0]);
            let b = Binds { book: &book, realm_locked: &locked };
            json!([d::discard_refusal(&b, &a[1]), d::discardable(&b, &a[1]), d::counted_kind(&a[1])])
        }
        "discardItem" | "destroyPiece" => {
            let locked = keys(&a[0]);
            let b = Binds { book: &book, realm_locked: &locked };
            let mut items = vec![json!({ "a": 1 }), a[1].clone(), json!({ "b": 2 })];
            // a piece not in the pack is a copy: an object is never the same, a primitive is (includes)
            let at = if a[2] == true {
                Some(1)
            } else if a[1].is_object() || a[1].is_array() {
                None
            } else {
                items.iter().position(|x| *x == a[1])
            };
            let got = if name == "discardItem" {
                d::discard_item(&b, &mut items, at)
            } else {
                d::destroy_piece(&b, &mut items, at)
            };
            json!([answer(got), items])
        }
        "words" => {
            let mut out = vec![json!(d::DESTROY_ACT)];
            for n in [0.0, 1.0, 2.0, 1000.0, 1234567.0, 1.5, -3.0] {
                out.push(json!([d::destroy_ask("Axe", n), d::destroy_instead(n)]));
            }
            out.push(json!(d::destroyed_text("Axe")));
            out.push(json!([Some("locked"), Some("worn"), Some("gone"), Some("quest"), None]
                .map(|w| d::destroy_refusal_text("Axe", w))));
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
