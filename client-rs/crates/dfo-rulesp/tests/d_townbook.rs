//! src/net/townEconBook.js createTownEconBook against the JS (conformance/dfo-rulesp/d_townbook.mjs).
mod common;

use std::collections::{HashMap, VecDeque};

use common::{check, f, num};
use serde_json::{json, Value};

use dfo_rulesp::town_book::{Ask, TownBook, TownBookHost};

struct Host {
    now: f64,
    relay: Option<f64>,
    me: Option<String>,
    store: HashMap<String, String>,
    rolls: VecDeque<f64>,
}

const TOWN_PIXELS: [(f64, f64); 4] = [(100.0, 200.0), (101.0, 200.0), (300.0, 50.0), (1500.0, -20.0)];

impl TownBookHost for Host {
    fn now_ms(&self) -> f64 {
        self.now
    }
    fn me(&self) -> Option<String> {
        self.me.clone()
    }
    fn is_town_pixel(&self, x: f64, y: f64) -> bool {
        TOWN_PIXELS.contains(&(x, y))
    }
    fn relay_now_s(&self) -> Option<f64> {
        self.relay
    }
    fn rand(&mut self) -> f64 {
        self.rolls.pop_front().expect("a roll the JS made")
    }
    fn get_item(&self, key: &str) -> Option<String> {
        self.store.get(key).cloned()
    }
    fn set_item(&mut self, key: &str, value: String) {
        self.store.insert(key.into(), value);
    }
}

fn ask(a: &Ask) -> Value {
    match a {
        Ask::Econ => json!(["econ"]),
        Ask::Witness { town, receipt } => json!(["witness", {
            "map": num(town.map), "px": num(town.px), "py": num(town.py), "region": num(town.region), "location": num(town.location)
        }, receipt]),
        Ask::Watch { receipts, sea } => json!(["watch", receipts, sea]),
    }
}

#[test]
fn d_townbook() {
    check("d_townbook.json", 45, |_name, a| {
        let mut h = Host {
            now: f(&a[0]),
            relay: a[1].as_f64(),
            me: a[2].as_str().map(String::from),
            store: a[4].as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.as_str().unwrap().into())).collect(),
            rolls: VecDeque::new(),
        };
        let mut book = TownBook::new(f(&a[3]));
        let answers = check_steps(&mut book, &mut h, a[5].as_array().unwrap());
        Value::Array(answers)
    });
}

/// Each step: what it answered, the door's calls, the rolls, the storage, the ticks held, stopped and heard. The rolls
/// a step made are the JS's: the Rust reads them back in turn.
fn check_steps(book: &mut TownBook, h: &mut Host, ops: &[Value]) -> Vec<Value> {
    let want = common::cases("d_townbook.json");
    let rolls_of: Vec<Vec<f64>> = want.iter().find(|c| c[1][5].as_array().unwrap() == ops).unwrap()[2]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s[2].as_array().unwrap().iter().map(f).collect())
        .collect();
    let mut out = Vec::new();
    for (op, rolls) in ops.iter().zip(rolls_of) {
        h.rolls = rolls.iter().copied().collect();
        let o = op.as_array().unwrap();
        let mut answer = Value::Null;
        match o[0].as_str().unwrap() {
            "share" => answer = num(book.share_of(h, &o[1])),
            "regional" => answer = num(book.regional_of(h, &o[1])),
            "keep" => answer = json!(book.keep_watch(h, &o[1])),
            "sea" => answer = json!(book.sea_deal(h, f(&o[1]), f(&o[2]))),
            "claim" => {
                book.claim(h, o[1] == json!(true));
            }
            "witness" => {
                book.witness(h, &o[1]);
            }
            "answer" => {
                let r = match &o[2] {
                    Value::String(s) if s == "none" => None,
                    Value::String(s) if s == "throw" => Some(None),
                    v => Some(Some(v)),
                };
                if let Some(r) = r {
                    match o[1].as_str().unwrap() {
                        "econ" => book.econ_answered(r),
                        "witness" => book.witness_answered(h, r),
                        _ => {
                            book.watch_answered(h, r);
                        }
                    }
                }
            }
            "clock" => {
                h.now += f(&o[1]);
                if let Some(r) = h.relay.as_mut() {
                    *r += (f(&o[1]) / 1000.0).floor();
                }
            }
            "relay" => h.relay = (!o[1].is_null()).then(|| (h.now / 1000.0).floor()),
            "me" => h.me = o[1].as_str().map(String::from),
            x => panic!("{x}"),
        }
        let calls: Vec<Value> = book.take_asks().iter().map(ask).collect();
        let held = book.watch_held_count(h);
        out.push(json!([
            answer,
            calls,
            rolls,
            h.store.get("townecon.watch"),
            h.store.get("townecon.towns"),
            held,
            book.stopped(),
            book.heard()
        ]));
    }
    out
}
