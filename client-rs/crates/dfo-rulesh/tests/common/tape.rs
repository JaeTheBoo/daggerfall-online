//! A taped world: every call the JS host made, in order, with its arguments and its answer. The Rust side pops the
//! next call, checks its name and arguments (numbers bit for bit), and answers as the JS did.
#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::VecDeque;

use serde_json::Value;

use super::{f, same};

pub struct Tape {
    calls: RefCell<VecDeque<Value>>,
}

impl Tape {
    pub fn new(v: &Value) -> Self {
        Self { calls: RefCell::new(v.as_array().unwrap().iter().cloned().collect()) }
    }

    /// The next call, which must be `name` with `args`; its answer.
    pub fn call(&self, name: &str, args: Value) -> Value {
        let c = self.calls.borrow_mut().pop_front().unwrap_or_else(|| panic!("tape ran out at {name}({args})"));
        assert_eq!(c[0].as_str().unwrap(), name, "the JS called {} {} next, the Rust {name} {args}", c[0], c[1]);
        assert!(same(&c[1], &args), "{name}: the JS asked {} and the Rust {args}", c[1]);
        c[2].clone()
    }

    pub fn left(&self) -> usize {
        self.calls.borrow().len()
    }
}

/// A recorded roll stream, replayed in order.
pub fn rolls(v: &Value) -> impl FnMut() -> f64 {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let mut i = 0;
    move || {
        let x = *list.get(i).expect("the Rust drew more rolls than the JS");
        i += 1;
        x
    }
}

pub fn v3(v: &Value) -> [f64; 3] {
    [f(&v[0]), f(&v[1]), f(&v[2])]
}

pub fn opt_v3(v: &Value) -> Option<[f64; 3]> {
    (!v.is_null()).then(|| v3(v))
}

impl Tape {
    /// The next call whatever it is: its name and arguments (a frame's own step).
    pub fn call_any(&self) -> (String, Value) {
        let c = self.calls.borrow_mut().pop_front().expect("tape ran out");
        (c[0].as_str().unwrap().to_string(), c[1].clone())
    }
}

/// A recorded roll stream and a counter of the rolls drawn, to check the Rust drew them all.
pub fn rolls_counted(v: &Value) -> (impl FnMut() -> f64, std::rc::Rc<std::cell::Cell<usize>>, usize) {
    let list: Vec<f64> = v.as_array().unwrap().iter().map(f).collect();
    let n = list.len();
    let used = std::rc::Rc::new(std::cell::Cell::new(0));
    let u = used.clone();
    let roll = move || {
        let i = u.get();
        let x = *list.get(i).expect("the Rust drew more rolls than the JS");
        u.set(i + 1);
        x
    };
    (roll, used, n)
}
