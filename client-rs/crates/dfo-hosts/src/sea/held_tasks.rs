//! Port of src/scenes/naval/heldTasks.js: the harbour board's bounties, hunts, salvage and surveys where the server's
//! record holds the fleet. Taking one is the `taskTake` act; a ship studied and a cask hauled are `taskStudy` and
//! `taskHaul`; a contract let go is `taskDrop`; the record's rows say each one's count and when it is paid.
//!
//! The acts go through the realm's act door (`doAct` in the sea's turn), which is the host's: this module answers
//! each act's name and body and what the ledger and the player are told. Contracts are the ledger's JSON rows.

use dfo_sea::captain::SHIP_CLASSES;
use dfo_sysb::naval::sea_tasks::{sea_task_of, TASK_KINDS, TASK_PAID};
use serde_json::{json, Value};
use std::collections::HashSet;

/// `MINUTES_PER_DAY` of harbourBoard.js: a contract's term runs in the clock's days.
const MINUTES_PER_DAY: f64 = 1440.0;

/// An act asked of the home: its name and body.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskAct {
    pub act: &'static str,
    pub body: Value,
}

/// Whether contract `c` is one the record holds.
pub fn held_one(c: &Value) -> bool {
    c.get("task") == Some(&Value::Bool(true))
}

/// `take(o)`'s act: the offer's kind and pay, its need, its target's pixel and class.
pub fn take_act(o: &Value) -> TaskAct {
    let kind = o.get("kind").and_then(Value::as_str).unwrap_or("");
    let k = TASK_KINDS.iter().position(|x| *x == kind).map_or(-1, |i| i as i64);
    let class = o.pointer("/target/classId").and_then(Value::as_str);
    let c = if kind == "bounty" {
        SHIP_CLASSES.iter().position(|x| Some(x.id) == class).map_or(-1, |i| i as i64)
    } else {
        -1
    };
    let or0 = |p: &str| o.pointer(p).cloned().filter(|v| !v.is_null()).unwrap_or(json!(0));
    TaskAct {
        act: "taskTake",
        body: json!({
            "o": o.get("id"),
            "k": k,
            "p": o.get("pay"),
            "d": o.get("need").cloned().filter(|v| !v.is_null()).unwrap_or(json!(1)),
            "x": or0("/target/px"),
            "y": or0("/target/py"),
            "c": c,
        }),
    }
}

/// `takeContract(offer, { now })`: the contract the ledger holds once the act took it, marked the record's.
pub fn take_contract(o: &Value, now: f64) -> Value {
    let mut held = o.clone();
    let now = now.floor();
    let days = o.get("days").and_then(Value::as_f64).unwrap_or(0.0);
    if let Some(m) = held.as_object_mut() {
        m.insert("taken".into(), json!(now));
        m.insert("until".into(), json!(now + days * MINUTES_PER_DAY));
        m.insert("done".into(), json!(0));
        // a boat is only a delivery's, and the board hands none here
        m.insert("boat".into(), Value::Null);
        m.insert("task".into(), json!(true));
    }
    held
}

/// The drop act for an offer (`taskDrop`).
pub fn drop_act(id: &Value) -> TaskAct {
    TaskAct { act: "taskDrop", body: json!({ "o": id }) }
}

/// What happened at sea (`event(ev)`): the act it asks, if any. A ship studied in a survey's crown's waters is
/// noted in the contract's `seen` (the host asks her meet first, then this act); a cask of a wreck for its salvage.
pub fn event_act(contracts: &mut [Value], ev: &Value) -> Option<(usize, TaskAct)> {
    let mut mine: Vec<usize> = (0..contracts.len()).filter(|&i| held_one(&contracts[i])).collect();
    let until = |c: &Value| c.get("until").and_then(Value::as_f64).unwrap_or(f64::NAN);
    mine.sort_by(|&a, &b| {
        let d = until(&contracts[a]) - until(&contracts[b]);
        d.partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal)
    });
    let kind = ev.get("type").and_then(Value::as_str);
    if kind == Some("study") {
        let seed = ev.get("seed").and_then(Value::as_f64).filter(|s| s.is_finite())?;
        let seed = dfo_js::to_uint32(seed);
        let crown = ev.get("crown");
        let i = *mine.iter().find(|&&i| {
            let c = &contracts[i];
            c.get("kind").and_then(Value::as_str) == Some("survey")
                && c.get("crown") == crown
                && !c
                    .get("seen")
                    .and_then(Value::as_array)
                    .is_some_and(|s| s.iter().any(|x| x.as_u64() == Some(u64::from(seed))))
        })?;
        let c = contracts[i].as_object_mut()?;
        let seen = c.entry("seen").or_insert_with(|| json!([]));
        if let Some(a) = seen.as_array_mut() {
            a.push(json!(seed));
        }
        let id = c.get("id").cloned().unwrap_or(Value::Null);
        return Some((i, TaskAct { act: "taskStudy", body: json!({ "o": id, "s": seed }) }));
    }
    if kind == Some("haul") {
        let site = ev.get("site");
        let i = *mine.iter().find(|&&i| {
            contracts[i].get("kind").and_then(Value::as_str) == Some("salvage") && contracts[i].get("id") == site
        })?;
        let id = contracts[i].get("id").cloned().unwrap_or(Value::Null);
        return Some((i, TaskAct { act: "taskHaul", body: json!({ "o": id }) }));
    }
    None
}

/// `tick()`: each contract the record holds takes its count from the record's row (`done`); answers the ids the
/// record has paid (the host hands each the ledger's `settled` contract event).
pub fn tick(contracts: &mut [Value], entity: &Value) -> Vec<String> {
    let mut paid = Vec::new();
    for c in contracts.iter_mut() {
        if !held_one(c) {
            continue;
        }
        let Some(id) = c.get("id").and_then(Value::as_str).map(str::to_string) else { continue };
        let Some(row) = sea_task_of(entity, &id) else { continue };
        if let Some(m) = c.as_object_mut() {
            m.insert("done".into(), row.get(4).cloned().unwrap_or(Value::Null));
        }
        if row.get(5).and_then(Value::as_f64) == Some(TASK_PAID) {
            paid.push(id);
        }
    }
    paid
}

/// The refusals said, once a contract (`told`).
#[derive(Default)]
pub struct HeldTasks {
    told: HashSet<String>,
}

impl HeldTasks {
    /// `said(c, r)`: the act's refusal text to say mid-screen for 4 s, once a contract.
    pub fn said(&mut self, id: &str, ok: bool, text: &str) -> Option<String> {
        if ok || text.is_empty() || !self.told.insert(id.to_string()) {
            return None;
        }
        Some(text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_asks_the_offer_and_holds_its_term() {
        let o = json!({ "id": "of1", "kind": "bounty", "pay": 300, "days": 2, "title": "T", "target": { "classId": "pirateBrig", "px": 5, "py": 6 } });
        let a = take_act(&o);
        assert_eq!(a.body, json!({ "o": "of1", "k": 0, "p": 300, "d": 1, "x": 5, "y": 6, "c": 1 }));
        let c = take_contract(&o, 100.7);
        assert_eq!(c["until"], json!(100.0 + 2.0 * 1440.0));
        assert!(held_one(&c));
    }

    #[test]
    fn a_survey_is_asked_once_a_seed() {
        let mut cs = vec![
            json!({ "id": "s2", "kind": "survey", "crown": 3, "until": 50, "task": true }),
            json!({ "id": "s1", "kind": "survey", "crown": 3, "until": 10, "task": true }),
            json!({ "id": "w1", "kind": "salvage", "until": 10, "task": true }),
        ];
        let ev = json!({ "type": "study", "crown": 3, "seed": -1 });
        let (i, a) = event_act(&mut cs, &ev).unwrap();
        assert_eq!((i, a.act), (1, "taskStudy"));
        assert_eq!(a.body["s"], json!(4294967295u32));
        let (i, _) = event_act(&mut cs, &ev).unwrap();
        assert_eq!(i, 0);
        assert!(event_act(&mut cs, &ev).is_none());
        assert_eq!(event_act(&mut cs, &json!({ "type": "haul", "site": "w1" })).unwrap().1.act, "taskHaul");
        let mut t = HeldTasks::default();
        assert!(t.said("s1", false, "No.").is_some());
        assert!(t.said("s1", false, "No.").is_none());
    }
}
