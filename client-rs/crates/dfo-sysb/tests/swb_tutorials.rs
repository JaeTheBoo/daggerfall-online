//! The tutorials' law and words against the JS: conformance/fixtures/sysb/swb_tutorials.json.

mod common;

use common::{check, f};
use serde_json::{json, Value};

use dfo_sysb::js::mulberry32;
use dfo_sysb::swb::tutorials::{self as t, TutorialRow, TutorialShelf, TutorialTrigger};

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

type KeyBox = Box<dyn Fn(&str) -> Option<String>>;

fn key_fn(v: &Value) -> Option<KeyBox> {
    let m = v.as_object()?.clone();
    Some(Box::new(move |a: &str| m.get(a).and_then(Value::as_str).map(str::to_string)))
}

fn rows(r: &[TutorialRow]) -> Value {
    r.iter()
        .map(|r| match r {
            TutorialRow::Title(x) => json!({ "text": x, "center": true, "cls": "tut-title" }),
            TutorialRow::Line(x) => json!(x),
        })
        .collect()
}

/// The fixture's seeded script, step for step (swb_tutorials.mjs).
fn shelf(seed: u32) -> Value {
    let all: Vec<String> = t::tutorials(true).iter().map(|p| p.id.clone()).collect();
    let mut ids: Vec<&str> = all.iter().take(12).map(String::as_str).collect();
    ids.extend(["nope", "old-page"]);
    let mut r = mulberry32(seed);
    let mut shelf = TutorialShelf { popups: Value::Bool(true), seen: Value::Null };
    let mut trig = TutorialTrigger::default();
    let mut handler_on = false;
    let mut steps = Vec::new();
    for st in 0..40 {
        let op = (r() * 9.0).floor() as u8;
        let id = ids[(r() * ids.len() as f64).floor() as usize];
        let mut queued: Vec<Value> = Vec::new();
        let mut h = |i: &str, after: Option<f64>| {
            queued.push(json!([i, after]));
            true
        };
        let ans = match op {
            0 => {
                let other = ids[(r() * ids.len() as f64).floor() as usize];
                json!(shelf.mark_seen([id, other]))
            }
            1 => json!(shelf.mark_seen([id])),
            2 => {
                shelf.forget_seen();
                Value::Null
            }
            3 => {
                let on = r() < 0.6;
                json!(shelf.set_popups(on))
            }
            4 => json!(trig.note_first_use(&shelf, id, st as f64, if handler_on { Some(&mut h) } else { None })),
            5 => {
                handler_on = r() < 0.7;
                if handler_on {
                    trig.set_handler(&mut h);
                }
                Value::Null
            }
            6 => {
                shelf.seen = json!(["welcome", "old", 7, "movement"]);
                Value::Null
            }
            7 => json!(shelf.due(id)),
            _ => json!(shelf.is_seen(id)),
        };
        steps.push(json!([op, id, ans, shelf.seen_tutorials(), shelf.popups_on(), shelf.seen, queued]));
    }
    Value::Array(steps)
}

#[test]
fn swb_tutorials_match_js() {
    check("swb_tutorials.json", 300, |name, a| match name {
        "fillKeys" => {
            let k = key_fn(&a[1]);
            json!(t::fill_keys(&s(&a[0]), k.as_deref()))
        }
        "wrapTutorialText" => json!(t::wrap_tutorial_text(&s(&a[0]), f(&a[1]) as usize)),
        "tutorialRows" => {
            let p = t::tutorial_by_id(&s(&a[0]), a[1] == Value::Bool(true)).unwrap();
            let k = key_fn(&a[2]);
            rows(&t::tutorial_rows(p, k.as_deref(), f(&a[3]), f(&a[4]), f(&a[5]) as usize))
        }
        "tutorialsIn" => json!(t::tutorials_in(&s(&a[0]), true).iter().map(|p| &p.id).collect::<Vec<_>>()),
        "tutorialById" => json!(t::tutorial_by_id(&s(&a[0]), true).map(|p| &p.title)),
        "shelf" => shelf(f(&a[0]) as u32),
        _ => panic!("unknown case {name}"),
    });
    assert_eq!(t::tutorial_groups().len(), 13);
    assert_eq!(t::tutorial_tour()[0], "welcome");
}
