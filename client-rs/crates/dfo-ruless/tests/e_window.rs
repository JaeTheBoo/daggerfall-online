//! chargenSession.js createChargenWindow against conformance/fixtures/dfo-ruless/e_window.json: the questions after
//! the wizard, each answer folded onto the result, the fire-once door and dispose's defaults.

mod common;

use dfo_ruless::window::{asks, Ask, ChargenWindow, WindowEvent};
use serde_json::{json, Value};

/// The screens' defaultId as the fixture's pages answer it (the first open option).
fn default_of(a: Ask) -> Value {
    json!(match a {
        Ask::Leveling { .. } => "classic",
        Ask::Legacy => "enduring",
        Ask::Start => "IliacBay",
    })
}

fn event(e: Option<WindowEvent>) -> Vec<Value> {
    match e {
        Some(WindowEvent::Done(r)) => vec![json!(["done", r])],
        Some(WindowEvent::Cancelled) => vec![json!(["cancel"])],
        None => vec![],
    }
}

#[test]
fn window() {
    common::check("e_window.json", 40, |_, a| {
        let cfg = &a[0];
        let mut w = ChargenWindow::new(asks(cfg["orl"] == true, false, cfg["legacy"] == true, cfg["start"] == true));
        let (mut done, mut cancelled) = (false, false);
        let mut trace = vec![];
        for op in a[1].as_array().unwrap() {
            let before = w.stage();
            let ev = match op[0].as_str().unwrap() {
                // a key goes to the question on screen (Enter answers its cursor), else to the wizard
                "key" if w.prompt().is_some() => {
                    if op[1] == "Enter" {
                        w.answer(default_of(w.prompt().unwrap()))
                    } else {
                        None
                    }
                }
                "key" => {
                    match op[1].as_str().unwrap() {
                        "Enter" => done = true,
                        "Escape" => cancelled = true,
                        _ => {}
                    }
                    w.after_flow(cancelled, done.then(|| json!({"name": "Hero", "careerIndex": 3})))
                }
                "answer" => w.answer(op[1].clone()),
                "dispose" => w.dispose(default_of),
                other => panic!("unported op {other}"),
            };
            let asked = match (w.prompt(), w.stage()) {
                (None, _) => Value::Null,
                (Some(_), s) if s == before => json!("same"),
                _ => json!("next"),
            };
            trace.push(json!([event(ev), asked, w.done()]));
        }
        Value::Array(trace)
    });
}
