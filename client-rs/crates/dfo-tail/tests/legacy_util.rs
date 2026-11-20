//! What the legacy tests share: comparing a record as the JS's JSON writes it, the name banks and the look law
//! replayed from the JS's own answers, and a storage held in memory.
#![allow(dead_code)]

#[path = "common/mod.rs"]
mod common;
pub use common::{dec, load, same_bits};

use dfo_tail::legacy::family::NameBanks;
use dfo_tail::legacy::jsv::{self, Value};
use dfo_tail::legacy::store::Storage;
use std::collections::VecDeque;
use std::sync::OnceLock;

/// The legacy fixture, read once.
pub fn fx() -> &'static Value {
    static FX: OnceLock<Value> = OnceLock::new();
    FX.get_or_init(|| load("legacy.json"))
}

/// A section's cases.
pub fn cases(k: &str) -> &'static [Value] {
    fx()[k].as_array().unwrap_or_else(|| panic!("no section {k}"))
}

fn norm(v: &Value) -> Value {
    match v {
        Value::Number(n) => n.as_f64().map_or(v.clone(), jsv::num),
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        _ => v.clone(),
    }
}

/// A value as `JSON.stringify` writes it: keys in the JS's order, whole numbers whole.
pub fn canon(v: &Value) -> String {
    let mut c = norm(v);
    jsv::js_order(&mut c);
    serde_json::to_string(&c).expect("json")
}

/// The Rust's answer is the JS's, key order and all.
#[track_caller]
pub fn same(got: &Value, want: &Value, what: &str) {
    assert_eq!(canon(got), canon(want), "{what}");
}

/// A fixture input `enc` wrote, as the value the JS held: "undefined" is none, and the non-finite numbers are strings
/// `Number()` reads back the same.
pub fn arg(v: &Value) -> Option<&Value> {
    (v.as_str() != Some("undefined")).then_some(v)
}

/// The name banks as the JS drew them: each draw answered from the case's log, in order.
pub struct Replay {
    log: VecDeque<Value>,
    seed: Option<f64>,
}

impl Replay {
    pub fn new(log: &Value) -> Self {
        Replay { log: jsv::arr(Some(log)).iter().cloned().collect(), seed: None }
    }
    #[track_caller]
    pub fn done(&self) {
        assert!(self.log.is_empty(), "names the JS drew that the Rust did not: {:?}", self.log);
    }
    fn next(&mut self, f: &str, race: &str) -> Value {
        let e = self.log.pop_front().unwrap_or_else(|| panic!("the Rust drew a {f} name the JS did not"));
        assert_eq!(e["fn"], f, "name draw kind");
        assert_eq!(e["race"].as_str(), Some(race), "name bank race");
        e
    }
}

impl NameBanks for Replay {
    fn begin(&mut self, seed: f64) {
        self.seed = Some(seed);
    }
    fn first_name(&mut self, race: &str, female: bool) -> String {
        let e = self.next("first", race);
        assert_eq!(e["female"].as_bool(), Some(female), "name gender");
        if let Some(s) = self.seed.take() {
            assert!(same_bits(e["seed"].as_f64().unwrap_or(f64::NAN), s), "name seed {} vs {s}", e["seed"]);
        }
        e["out"].as_str().unwrap_or_default().to_string()
    }
    fn surname(&mut self, race: &str) -> String {
        let e = self.next("sur", race);
        self.seed = None;
        e["out"].as_str().unwrap_or_default().to_string()
    }
    fn end(&mut self) {
        self.seed = None;
    }
}

/// The wire's look law as the JS answered it for this case's looks.
pub fn look_law(pairs: &Value) -> impl Fn(&Value) -> Value + '_ {
    move |look: &Value| {
        let c = canon(look);
        jsv::arr(Some(pairs))
            .iter()
            .find(|p| canon(&p[0]) == c)
            .map(|p| p[1].clone())
            .unwrap_or_else(|| panic!("a look the JS never read: {c}"))
    }
}

/// A look law for a case with no looks.
pub fn no_looks(look: &Value) -> Value {
    panic!("a look the JS never read: {look}")
}

/// `localStorage` in memory, in the order the JS's Map held it.
#[derive(Default)]
pub struct Mem(pub Vec<(String, String)>);

impl Mem {
    pub fn of(entries: &Value) -> Self {
        Mem(jsv::arr(Some(entries))
            .iter()
            .map(|e| (e[0].as_str().unwrap().into(), e[1].as_str().unwrap().into()))
            .collect())
    }
    pub fn json(&self) -> Value {
        Value::Array(self.0.iter().map(|(k, v)| serde_json::json!([k, v])).collect())
    }
}

impl Storage for Mem {
    fn get_item(&self, key: &str) -> Result<Option<String>, ()> {
        Ok(self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()))
    }
    fn set_item(&mut self, key: &str, value: &str) -> Result<(), ()> {
        match self.0.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = value.into(),
            None => self.0.push((key.into(), value.into())),
        }
        Ok(())
    }
    fn remove_item(&mut self, key: &str) -> Result<(), ()> {
        self.0.retain(|(k, _)| k != key);
        Ok(())
    }
    fn keys(&self) -> Result<Vec<String>, ()> {
        Ok(self.0.iter().map(|(k, _)| k.clone()).collect())
    }
}

/// A stored string compared as the record it holds (the JS's and the Rust's JSON may order a number differently).
#[track_caller]
pub fn same_storage(got: &Mem, want: &Value, what: &str) {
    let w = jsv::arr(Some(want));
    assert_eq!(got.0.len(), w.len(), "{what}: entries");
    for ((k, v), e) in got.0.iter().zip(w) {
        assert_eq!(Some(k.as_str()), e[0].as_str(), "{what}: key");
        let a: Result<Value, _> = serde_json::from_str(v);
        let b: Result<Value, _> = serde_json::from_str(e[1].as_str().unwrap_or(""));
        match (a, b) {
            (Ok(a), Ok(b)) => same(&a, &b, what),
            _ => assert_eq!(Some(v.as_str()), e[1].as_str(), "{what}"),
        }
    }
}
