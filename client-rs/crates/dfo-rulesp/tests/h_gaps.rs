//! The audit's small rule gaps against the JS (conformance/dfo-rulesp/h_gaps.mjs): a translation's book laid
//! (src/ui/bookReader.js), the work tab's pay and walled-writ words (src/ui/workTab.js) and the Marks book's strike and
//! find lines (src/net/marksBook.js).
mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_rulesp::book_lines::layout_localized_book_lines;
use dfo_rulesp::marks_lines::MarksState;
use dfo_rulesp::work_words::{paid_text, writ_walled_text};

fn state_of(v: &Value) -> MarksState {
    MarksState { balance: v["balance"].clone(), open: v["open"].clone(), today: v["today"].clone() }
}

fn state_json(s: &MarksState) -> Value {
    json!({ "balance": s.balance, "today": s.today, "open": s.open })
}

#[test]
fn gaps() {
    check("h_gaps.json", 450, |name, a| {
        match name {
        "book" => Value::Array(
            layout_localized_book_lines(a[0].as_str().unwrap())
                .into_iter()
                .map(|l| json!({ "text": l.text, "center": l.center, "font": l.font, "color": l.color, "scale": l.scale }))
                .collect(),
        ),
        "paid" => json!(paid_text(f(&a[0]), f(&a[1]))),
        "walled" => json!(writ_walled_text(f(&a[0]), a[1].as_str().unwrap())),
        "strike" | "find" => {
            let mut s = state_of(&a[0]);
            let kind = a[2].as_str().unwrap();
            let line = if name == "strike" { s.strike_line(&a[1], kind) } else { s.find_line(&a[1], kind) };
            json!([line, state_json(&s)])
        }
        n => panic!("a case the fixture never writes: {n}"),
    }
    });
}
