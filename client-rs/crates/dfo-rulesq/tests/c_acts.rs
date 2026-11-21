//! src/systems/questlines/qlActs.js noteAct against the JS (conformance/dfo-rulesq/c_acts.mjs).
mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{check, f, num};
use dfo_rulesq::acts::ActHub;
use serde_json::{json, Value};

#[test]
fn c_acts() {
    check("c_acts.json", 50, |name, args| {
        assert_eq!(name, "script");
        let heard: Rc<RefCell<Vec<Value>>> = Rc::default();
        let mut hub = ActHub::new();
        let mut out = Vec::new();
        for op in args[0].as_array().unwrap() {
            match op[0].as_str().unwrap() {
                "hear" => {
                    let name = op[1].as_str().unwrap().to_string();
                    let h = heard.clone();
                    let n2 = name.clone();
                    hub.hear(
                        &name,
                        (op[2] == true)
                            .then(|| Box::new(move |k: &str, c: f64| h.borrow_mut().push(json!([n2, k, num(c)]))) as _),
                    );
                    out.push(Value::Null);
                }
                "sink" => {
                    let h = heard.clone();
                    let ret = op[1].as_f64();
                    hub.set_sink(ret.map(|r| {
                        Box::new(move |k: &str, c: f64| {
                            h.borrow_mut().push(json!(["sink", k, num(c)]));
                            r
                        }) as _
                    }));
                    out.push(Value::Null);
                }
                _ => {
                    heard.borrow_mut().clear();
                    let r = hub.note_act(op[1].as_str().unwrap(), f(&op[2]));
                    out.push(json!([r, heard.borrow().clone()]));
                }
            }
        }
        Value::Array(out)
    });
}
