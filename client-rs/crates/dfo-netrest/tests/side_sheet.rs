//! The Chapters' sheet held to the JS: every case of `conformance/fixtures/netrest/side_sheet.json`.

mod common;
use common::{check, f};

use dfo_netrest::side::chapter_sheet::{self as cs, ChapterSheet};
use serde_json::{json, Value};

const MIN_CASES: usize = 30;

#[test]
fn side_sheet() {
    check("side_sheet.json", MIN_CASES, |name, args| match name {
        "sheet.consts" => json!([cs::SHEET_KEPT_MS, cs::SHEET_STOPS]),
        "sheet.seats" => Value::Array(
            cs::chapter_roll_seats_of(Some(&args[0]))
                .into_iter()
                .map(|(seat, name)| json!({"seat": seat, "name": name}))
                .collect(),
        ),
        "sheet.patron" => cs::chapter_patron_of(Some(&args[0])).unwrap_or(Value::Null),
        "sheet.run" => {
            let mut s = ChapterSheet::new();
            let mut pending = false;
            let mut out = Vec::new();
            for op in args[0].as_array().unwrap() {
                let (a, t) = (&op[1], f(&op[2]));
                let (ret, ask) = match op[0].as_str().unwrap() {
                    "answer" => {
                        s.answer(Some(a));
                        pending = false;
                        (Value::Null, false)
                    }
                    "fail" => {
                        s.failed();
                        pending = false;
                        (Value::Null, false)
                    }
                    "refresh" => {
                        let ask = s.refresh(t);
                        (json!(ask), ask)
                    }
                    "strength" => {
                        let (v, ask) = s.strength_of(f(&a[0]), f(&a[1]), t);
                        (json!(v), ask)
                    }
                    "chapter" => {
                        let (v, ask) = s.chapter_of(f(&a[0]), f(&a[1]), t);
                        (v.unwrap_or(Value::Null), ask)
                    }
                    _ => {
                        let (v, ask) = s.patrons_in(f(a), t);
                        (json!(v), ask)
                    }
                };
                pending |= ask;
                out.push(json!([ret, s.stopped(), pending]));
            }
            Value::Array(out)
        }
        _ => panic!("unknown case {name}"),
    });
}
