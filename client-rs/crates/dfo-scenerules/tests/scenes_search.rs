//! A searched object's words by searcher against the JS: conformance/fixtures/scenerules/scenes_search.json.

mod common;

use std::cell::Cell;

use common::{check, f};
use dfo_scenerules::js::stringify;
use dfo_scenerules::scenes::top::search_room::*;
use serde_json::{json, Value};

/// The fixture's party lens and laws, read off its tables.
struct Host<'a> {
    finds: &'a [Value],
    told: &'a [Value],
    names: &'a [Value],
    now: Cell<Option<f64>>,
}

impl SearchHost for Host<'_> {
    fn acct_of_peer(&self, id: &str) -> Option<String> {
        let a = match id {
            "p1" => "pal",
            "p2" => "str",
            "p3" => "me1",
            "p4" => "",
            _ => return None,
        };
        Some(a.to_string())
    }
    fn kin_of(&self, acct: Option<&str>) -> Option<&'static str> {
        match acct.filter(|a| !a.is_empty() && a.len() <= SEARCH_ACCT_MAX)? {
            "me1" => Some("me"),
            "pal" | "pal2" => Some("party"),
            _ => None,
        }
    }
    fn told_by(&self, acct: Option<&str>, name: Option<&str>) -> Value {
        let k = format!("{}|{}", acct.unwrap_or("null"), name.unwrap_or("null"));
        self.told.iter().find(|e| e[0] == k.as_str()).map_or(Value::Null, |e| e[1].clone())
    }
    fn name_ok(&self, bn: &str) -> bool {
        self.names.iter().any(|e| e[0] == bn && e[1] == json!(true))
    }
    fn self_acct(&self) -> Option<String> {
        Some("me1".into())
    }
    fn self_name(&self) -> Option<String> {
        Some("Mine".into())
    }
    fn wall_now(&self) -> Option<f64> {
        self.now.get()
    }
    fn respawn_due(&self, t: Option<&Value>, now: Option<f64>) -> bool {
        let t = t.and_then(Value::as_f64).filter(|t| t.is_finite());
        // JS `now - t > 1000` with a null now reads now as 0
        t.is_some_and(|t| now.unwrap_or(0.0) - t > 1000.0)
    }
    fn word_find(&self, rec: &Value) -> WordFind {
        let k = stringify(rec);
        let e = self.finds.iter().find(|e| e[0] == k.as_str()).map(|e| e[1].clone()).unwrap_or(Value::Null);
        WordFind { room: Some(e["room"].clone()).filter(|v| !v.is_null()), items: e["items"].as_array().cloned() }
    }
}

fn opt(v: &Value) -> Option<&str> {
    v.as_str()
}

fn run(ops: &Value, recs: &Value, finds: &Value, told: &Value, names: &Value) -> Value {
    let h = Host {
        finds: finds.as_array().unwrap(),
        told: told.as_array().unwrap(),
        names: names.as_array().unwrap(),
        now: Cell::new(Some(0.0)),
    };
    let rec = |i: &Value| &recs[f(i) as usize];
    let at = |v: &Value| if v.is_null() { None } else { Some(f(v)) };
    let mut sr = SearchRoom::default();
    let mut out = Vec::new();
    for op in ops.as_array().unwrap() {
        out.push(match op[0].as_str().unwrap() {
            "whose" => sr.whose(&h, rec(&op[1]), opt(&op[2])).map_or(Value::Null, |w| w.to_value()),
            "ours" => {
                h.now.set(at(&op[4]));
                sr.ours(&h, op[1].as_str().unwrap(), rec(&op[2]), opt(&op[3])).map_or(Value::Null, |w| w.to_value())
            }
            "adopt" => {
                h.now.set(at(&op[2]));
                let mut landed = Vec::new();
                sr.adopt(&h, f(&op[1]), &mut |r, from| landed.push(json!([r, from])));
                Value::Array(landed)
            }
            "records" => {
                h.now.set(at(&op[2]));
                let judged = op[1].as_str().map(str::to_string);
                json!(sr.records(&h, &|k| judged.as_deref() == Some(k)))
            }
            "mine" => SearchRoom::mine(&h),
            "fields" => SearchRoom::fields(&h, &op[1]),
            "outcome" => sr.outcome_of(None, op[2] == json!(true)).unwrap_or(Value::Null),
            "find" => sr.find_of().unwrap_or(Value::Null),
            _ => json!(sr.own()),
        });
    }
    Value::Array(out)
}

#[test]
fn scenes_search_matches_js() {
    check("scenes_search.json", 38, |name, a| match name {
        "searchRoom" => run(&a[0], &a[1], &a[2], &a[3], &a[4]),
        _ => panic!("no case {name}"),
    });
}

#[test]
fn told_between_outcome_and_find() {
    let mut sr = SearchRoom::default();
    let told = json!({ "o": "gold", "items": [1] });
    assert_eq!(sr.outcome_of(Some(told.clone()), true), Some(json!({ "graveyard": true, "served": told })));
    assert_eq!(sr.find_of(), Some(json!([1])));
    assert_eq!(sr.find_of(), None);
    assert!(sr.own());
    assert!(!sr.own());
    assert!(search_waits(Some(&json!({ "lock": 0 })), "search", 0.0, false));
    assert!(!search_waits(Some(&json!({ "lock": 2 })), "search", 0.0, false));
    assert!(search_waits(Some(&json!({ "lock": 2 })), "search", 0.0, true));
    assert!(!search_waits(Some(&json!({})), "info", 0.0, false));
    assert!(!search_waits(Some(&json!({})), "search", 5.0, false));
    assert_eq!(
        search_source(3.0, &json!({ "kind": "coffin" }), true),
        json!({ "k": "search", "i": 3, "sk": "coffin", "gy": 1 })
    );
}
