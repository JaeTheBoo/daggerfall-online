//! Port of src/scenes/naval/heldDeliveries.js: the harbour office's deliveries where the server holds the fleet. A
//! cargo taken off the board is booked by its act (`jobTake`) at that port before the ledger holds it; the ledger's
//! contract names no boat of its own (`held:<id>`), so no berth or wreck of the page's ends it alone. A berth at its
//! port in the boat that took it hands it over by the act (`jobDone`), which pays it or keeps it until the seat is by
//! the port; the record's paid row ends it on the page with no coin of the page's. A wreck, a term run out or a
//! contract given up drops it (`jobDrop`).
//!
//! The record decides every outcome (its rows' state: 0 open, 1 kept, 2 paid). The acts go through the realm's act
//! door, which is the host's: an act's answer comes back by [`HeldDeliveries::taken`] or [`HeldDeliveries::handed`].
//! The board's other contracts (bounties, hunts, salvage, surveys) are dfo-hosts' `sea::held_tasks`.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

/// The first wait before a refused hand-over is asked again at the next berth (ms), doubling to the most.
const HAND_WAIT_MS: f64 = 2_000.0;
const HAND_WAIT_MOST_MS: f64 = 60_000.0;
/// harbourBoard.js MINUTES_PER_DAY.
const MINUTES_PER_DAY: f64 = 1440.0;

const REFUSED: &str = "The harbormaster will not give it to you.";

/// The world's doors (the JS `deps` and the realm's acts).
pub trait HeldWorld {
    /// The ledger's contracts.
    fn contracts(&self) -> Vec<Value>;
    /// The ledger holds a contract; false when it will not.
    fn hold_contract(&mut self, c: Value) -> bool;
    /// The record's state of delivery `id` (seaHeld.js jobState).
    fn job_state(&self, id: &str) -> Option<f64>;
    /// Ask the realm an act (`jobTake`, `jobDone`, `jobDrop`) with its body.
    fn act(&mut self, name: &str, body: Value);
    /// The clock (minutes) and the wall clock (ms).
    fn now(&self) -> f64;
    fn now_ms(&self) -> f64;
    /// The ledger's contract event's answer said, with no coin paid by the page (`berth` or `wrecked`).
    fn ended(&mut self, ev: Value);
    fn mid(&mut self, text: &str, s: f64);
    /// `n` days in words.
    fn days(&self, n: f64) -> String;
}

/// `heldOne`: a delivery the record holds.
pub fn held_one(c: &Value) -> bool {
    c.get("kind").and_then(Value::as_str) == Some("delivery")
        && c.get("held").is_some_and(|h| !h.is_null())
        && c.get("boat").is_some_and(Value::is_string)
}

fn id_of(c: &Value) -> String {
    c.get("id").and_then(Value::as_str).unwrap_or("").to_string()
}

/// harbourBoard.js `takeContract(offer, { now, boat })` for a delivery.
pub fn take_contract(o: &Value, now: f64, boat: &str) -> Value {
    let mut c = o.clone();
    let now = now.floor();
    let days = o.get("days").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if let Some(m) = c.as_object_mut() {
        m.insert("taken".into(), json!(now));
        m.insert("until".into(), json!(now + days * MINUTES_PER_DAY));
        m.insert("done".into(), json!(0));
        m.insert("boat".into(), json!(boat));
    }
    c
}

/// A take's answer to the player.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub ok: bool,
    pub text: String,
}

/// `createHeldDeliveries`'s answer.
#[derive(Default)]
pub struct HeldDeliveries {
    waits: HashMap<String, (f64, f64)>,
    asking: HashSet<String>,
    taking: HashMap<String, (Value, Value)>,
}

impl HeldDeliveries {
    pub fn new() -> HeldDeliveries {
        HeldDeliveries::default()
    }

    /// `take(o, boat)` for a delivery offer into `boat`'s hold (its uid): the act asked. False for any other kind
    /// (the board's tasks take it).
    pub fn take(&mut self, w: &mut dyn HeldWorld, o: &Value, boat_uid: Value) -> bool {
        if o.get("kind").and_then(Value::as_str) != Some("delivery") {
            return false;
        }
        let id = id_of(o);
        w.act("jobTake", json!({ "o": o.get("id"), "t": o.pointer("/to/key"), "p": o.get("pay") }));
        self.taking.insert(id, (o.clone(), boat_uid));
        true
    }

    /// The `jobTake` act answered for offer `id`: the contract held, or the act let go.
    pub fn taken(&mut self, w: &mut dyn HeldWorld, id: &str, ok: bool, text: &str) -> Option<Reply> {
        let (o, boat) = self.taking.remove(id)?;
        if !ok {
            let text = if text.is_empty() { REFUSED } else { text };
            return Some(Reply { ok: false, text: text.to_string() });
        }
        let now = w.now();
        let mut c = take_contract(&o, if now.is_finite() { now.floor() } else { 0.0 }, &format!("held:{id}"));
        c["held"] = boat;
        if !w.hold_contract(c) {
            w.act("jobDrop", json!({ "o": id }));
            return Some(Reply { ok: false, text: REFUSED.to_string() });
        }
        let days = o.get("days").and_then(Value::as_f64).unwrap_or(0.0);
        let to = o.pointer("/to/name").and_then(Value::as_str).unwrap_or("");
        Some(Reply { ok: true, text: format!("The cargo is stowed in your hold. {} to {to}.", w.days(days)) })
    }

    fn ended(w: &mut dyn HeldWorld, c: &Value) {
        w.ended(json!({ "type": "berth", "port": c.pointer("/to/key"), "boat": c.get("boat") }));
    }

    /// What happened at sea: a berth at a cargo's port in its boat hands it over, a wreck of its boat drops it.
    pub fn event(&mut self, w: &mut dyn HeldWorld, ev: &Value) {
        for c in w.contracts() {
            if !held_one(&c) || c.get("held") != ev.get("boat") {
                continue;
            }
            let id = id_of(&c);
            let ty = ev.get("type").and_then(Value::as_str);
            if ty == Some("wrecked") {
                w.ended(json!({ "type": "wrecked", "boat": c.get("boat") }));
                w.act("jobDrop", json!({ "o": id }));
            }
            if ty != Some("berth") || ev.get("port") != c.pointer("/to/key") || self.asking.contains(&id) {
                continue;
            }
            if w.job_state(&id) == Some(1.0) || self.waits.get(&id).map_or(0.0, |x| x.0) > w.now_ms() {
                continue;
            }
            self.asking.insert(id.clone());
            w.act("jobDone", json!({ "o": id }));
        }
    }

    /// The `jobDone` act answered for contract `id`: ended when the record pays it, kept, or asked again later.
    pub fn handed(&mut self, w: &mut dyn HeldWorld, id: &str, ok: bool, text: &str) {
        self.asking.remove(id);
        let state = w.job_state(id);
        if ok && state == Some(2.0) {
            if let Some(c) = w.contracts().into_iter().find(|c| id_of(c) == id) {
                Self::ended(w, &c);
            }
            return;
        }
        if ok || (state.is_none() && !text.is_empty()) {
            w.mid(text, 5.0);
            return;
        }
        let wait = (self.waits.get(id).map_or(HAND_WAIT_MS / 2.0, |x| x.1) * 2.0).min(HAND_WAIT_MOST_MS);
        self.waits.insert(id.to_string(), (w.now_ms() + wait, wait));
    }

    /// The clock's step: each delivery the record has paid since ended here.
    pub fn tick(&mut self, w: &mut dyn HeldWorld) {
        for c in w.contracts() {
            let id = id_of(&c);
            if held_one(&c) && w.job_state(&id) == Some(2.0) && !self.asking.contains(&id) {
                Self::ended(w, &c);
            }
        }
    }

    /// Contract `c` off the ledger unpaid (given up, out of its term): the record lets it go.
    pub fn dropped(&mut self, w: &mut dyn HeldWorld, c: &Value) {
        if held_one(c) {
            w.act("jobDrop", json!({ "o": id_of(c) }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct W {
        ledger: Vec<Value>,
        states: HashMap<String, f64>,
        acts: Vec<(String, Value)>,
        ended: Vec<Value>,
        said: Vec<String>,
        ms: f64,
    }

    impl HeldWorld for W {
        fn contracts(&self) -> Vec<Value> {
            self.ledger.clone()
        }
        fn hold_contract(&mut self, c: Value) -> bool {
            self.ledger.push(c);
            true
        }
        fn job_state(&self, id: &str) -> Option<f64> {
            self.states.get(id).copied()
        }
        fn act(&mut self, name: &str, body: Value) {
            self.acts.push((name.to_string(), body));
        }
        fn now(&self) -> f64 {
            100.7
        }
        fn now_ms(&self) -> f64 {
            self.ms
        }
        fn ended(&mut self, ev: Value) {
            self.ended.push(ev);
        }
        fn mid(&mut self, text: &str, _s: f64) {
            self.said.push(text.to_string());
        }
        fn days(&self, n: f64) -> String {
            format!("{n} days")
        }
    }

    #[test]
    fn a_delivery_is_booked_handed_over_and_paid_by_the_record() {
        let mut w = W::default();
        let mut d = HeldDeliveries::new();
        let o =
            json!({ "id": "d1", "kind": "delivery", "pay": 90, "days": 2, "to": { "key": "p9", "name": "Sentinel" } });
        assert!(!d.take(&mut w, &json!({ "id": "b1", "kind": "bounty" }), json!(5)), "the board's tasks take a bounty");
        assert!(d.take(&mut w, &o, json!(5)));
        assert_eq!(w.acts[0], ("jobTake".to_string(), json!({ "o": "d1", "t": "p9", "p": 90 })));
        let r = d.taken(&mut w, "d1", true, "").unwrap();
        assert_eq!(r.text, "The cargo is stowed in your hold. 2 days to Sentinel.");
        let c = &w.ledger[0];
        assert_eq!(
            (c["boat"].clone(), c["held"].clone(), c["until"].clone()),
            (json!("held:d1"), json!(5), json!(100.0 + 2880.0))
        );
        // a berth elsewhere does nothing; at its port in its boat the act is asked, once while it is asked
        d.event(&mut w, &json!({ "type": "berth", "port": "p1", "boat": 5 }));
        d.event(&mut w, &json!({ "type": "berth", "port": "p9", "boat": 5 }));
        d.event(&mut w, &json!({ "type": "berth", "port": "p9", "boat": 5 }));
        assert_eq!(w.acts.iter().filter(|a| a.0 == "jobDone").count(), 1);
        // refused: asked again only after the wait
        d.handed(&mut w, "d1", false, "");
        d.event(&mut w, &json!({ "type": "berth", "port": "p9", "boat": 5 }));
        assert_eq!(w.acts.iter().filter(|a| a.0 == "jobDone").count(), 1);
        w.ms = 2_500.0;
        d.event(&mut w, &json!({ "type": "berth", "port": "p9", "boat": 5 }));
        assert_eq!(w.acts.iter().filter(|a| a.0 == "jobDone").count(), 2);
        w.states.insert("d1".into(), 2.0);
        d.handed(&mut w, "d1", true, "Paid.");
        assert_eq!(w.ended, vec![json!({ "type": "berth", "port": "p9", "boat": "held:d1" })]);
        let c = w.ledger[0].clone();
        d.dropped(&mut w, &c);
        assert_eq!(w.acts.last().unwrap(), &("jobDrop".to_string(), json!({ "o": "d1" })));
    }
}
