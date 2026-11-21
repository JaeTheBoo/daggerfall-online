//! What the Folios offer, against the JS (conformance/dfo-rulesn/i_pass_folio.mjs).
mod common;

use common::{check, f, num};
use dfo_rulesn::pass_folio::{pass_item_state, pass_items_in, pass_shown_season, pass_unlock_state, FolioState};
use serde_json::{json, Value};

fn state(s: FolioState) -> Value {
    let mut o = json!({"state": s.state, "price": num(s.price)});
    if let Some(n) = s.need {
        o["need"] = num(n);
    }
    o
}

#[test]
fn folio_states_match_js() {
    check("i_pass_folio.json", 642, |name, a| {
        let s = |v: &Value| v.as_str().unwrap().to_string();
        match name {
            "items" => Value::Array(
                pass_items_in(&s(&a[0]))
                    .into_iter()
                    .map(|i| json!({"grant": i.grant, "aurum": num(i.aurum), "track": i.track, "panel": i.panel}))
                    .collect(),
            ),
            "item" => state(pass_item_state(&a[0], &s(&a[1]), &s(&a[2]), f(&a[3]))),
            "unlock" => state(pass_unlock_state(&a[0], &s(&a[1]), f(&a[2]))),
            _ => pass_shown_season(&a[0], f(&a[1])).map_or(Value::Null, |x| json!(x.id)),
        }
    });
}
