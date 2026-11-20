//! The claimer's ledger against `src/systems/loot/claimLedger.js` (conformance/loot/gen-claims.mjs): each scripted
//! step replayed, its answer and the lines said compared.
mod common;

use dfo_items::Item;
use dfo_loot::claims::{Claim, ClaimHands, ClaimLedger, ClaimRef};
use serde_json::{json, Value};

struct Hands {
    next_give: f64,
    said: Vec<String>,
    ids: u32,
}

impl ClaimHands for Hands {
    fn lift(&mut self, _item: &Item, _n: f64) -> f64 {
        self.next_give
    }
    fn give(&mut self, _item: &Item, _n: f64, _from: Option<&str>) {}
    fn say(&mut self, line: &str) {
        self.said.push(line.into());
    }
    fn new_id(&mut self) -> String {
        let id = format!("me:st:{}", self.ids);
        self.ids += 1;
        id
    }
}

fn view(c: &Claim) -> Value {
    let (p, sp) = match &c.at_ref {
        ClaimRef::Place(p) => (json!(p), Value::Null),
        ClaimRef::Stored(s) => (Value::Null, json!(s)),
    };
    json!({ "id": c.id, "container": c.container, "p": p, "sp": sp, "n": c.n, "give": c.give, "at": c.at,
        "lapsed": c.lapsed, "done": c.done, "wait": c.wait, "nextAt": c.next_at, "by": c.by, "meta": c.meta })
}

fn views(l: &[Claim]) -> Value {
    Value::Array(l.iter().map(view).collect())
}

#[test]
fn steps_match_the_js() {
    let all = common::cases("gen-claims.json");
    assert!(all.len() >= 100);
    for case in &all {
        let steps = case[2].as_array().unwrap();
        let mut led = ClaimLedger::new(20000.0, 4000.0, 1000.0, 8000.0);
        let mut hands = Hands { next_give: 0.0, said: Vec::new(), ids: 0 };
        for (k, st) in steps.iter().enumerate() {
            let s = st.as_array().unwrap();
            let (want, got) = match s[0].as_str().unwrap() {
                "take" => {
                    hands.next_give = common::f(&s[7]["give"]);
                    let at_ref = match s[2].get("p") {
                        Some(p) => ClaimRef::Place(common::f(p)),
                        None => ClaimRef::Stored(s[2]["sp"].as_str().unwrap().into()),
                    };
                    let item = Item::from_value(&s[3]).unwrap();
                    let meta = s[5].as_object().unwrap().clone();
                    let c = led.take(
                        &mut hands,
                        s[1].as_str().unwrap(),
                        at_ref,
                        item,
                        common::f(&s[4]),
                        meta,
                        common::f(&s[6]),
                    );
                    (s[7].clone(), view(&c))
                }
                "resolve" => {
                    let opt = &s[3];
                    let c = led.resolve(
                        &mut hands,
                        s[1].as_str().unwrap(),
                        common::f(&s[2]),
                        opt.get("from").and_then(Value::as_str),
                        opt.get("withdrawn").and_then(Value::as_bool).unwrap_or(false),
                    );
                    (json!([s[4], s[5]]), json!([c.as_ref().map_or(Value::Null, view), hands.said]))
                }
                "due" => {
                    let d = led.due(common::f(&s[1]));
                    (
                        s[2].clone(),
                        json!({ "lapsed": views(&d.lapsed), "resay": views(&d.resay), "expired": views(&d.expired) }),
                    )
                }
                "keep" => {
                    let cont = s[1].as_str().map(str::to_string);
                    let which = move |c: &Claim| cont.as_deref().is_none_or(|k| c.container == k);
                    let kept = led.keep(&mut hands, &which, s[2].as_f64());
                    (s[3].clone(), views(&kept))
                }
                "ask" => {
                    led.ask(s[1].as_str().unwrap(), common::f(&s[2]));
                    (Value::Null, Value::Null)
                }
                "askedWithin" => {
                    (s[3].clone(), json!(led.asked_within(s[1].as_str().unwrap(), common::f(&s[2]), 3000.0)))
                }
                "landAsk" => (s[3].clone(), json!(led.land_ask(s[1].as_str().unwrap(), common::f(&s[2]), 9000.0))),
                "pending" => {
                    let cont = s[1].as_str().unwrap();
                    let p = led.pending(cont);
                    let open: Vec<&str> = led.open(Some(cont)).iter().map(|c| c.id.as_str()).collect();
                    let places: Vec<Value> = p.places.iter().map(|(a, b)| json!([a, b])).collect();
                    let stored: Vec<Value> = p.stored.iter().map(|(a, b)| json!([a, b])).collect();
                    (s[2].clone(), json!({ "places": places, "stored": stored, "open": open, "size": led.size() }))
                }
                other => panic!("no step {other}"),
            };
            assert!(common::same(&got, &want), "{} step {k} {}:\n  js:   {want}\n  rust: {got}", case[1][0], s[0]);
        }
    }
}
