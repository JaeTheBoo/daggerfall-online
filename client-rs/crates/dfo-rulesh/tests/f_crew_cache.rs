//! crewDeal.js crewDealOf and cacheHaul.js cacheHauled against the JS (conformance/dfo-rulesh/f_crew_cache.mjs).
mod common;

use common::{check, f, num};
use dfo_rulesh::cache_haul::{cache_hauled, promised_words, Raised};
use dfo_rulesh::crew_deal::{sign_off, sign_on, stands, CrewBoat};
use dfo_sea::crew::player_crew_count;
use dfo_sysb::naval::crew_trade::{Hand, SpareWhy};
use serde_json::{json, Value};

/// The fixture's made-up boat, the same fakes as the JS's.
struct Boat {
    hull: f64,
    max_crew: f64,
    crew: f64,
    hands: Vec<Hand>,
    away: Vec<String>,
    uid: bool,
    crewed: bool,
    charter: bool,
    fight: bool,
    last_crew: f64,
    seq: usize,
}

impl CrewBoat for Boat {
    fn crewed(&self) -> bool {
        self.crewed
    }
    fn hull(&self) -> f64 {
        self.hull
    }
    fn crossed(&self) -> bool {
        false
    }
    fn charter(&self) -> bool {
        self.charter
    }
    fn crew(&self) -> f64 {
        self.crew
    }
    fn max_crew(&self) -> f64 {
        self.max_crew
    }
    fn in_fight(&self) -> bool {
        self.fight
    }
    fn hands(&self) -> Vec<Hand> {
        self.hands.clone()
    }
    fn away(&self, name: &str) -> bool {
        self.uid && self.away.iter().any(|n| n == name)
    }
    fn sync(&mut self) -> Vec<Hand> {
        let want = player_crew_count(self.hull, self.crew) as usize;
        while self.hands.len() < want {
            self.hands.push(hand(&format!("N{}", self.seq), "Deckhand", false, [0.0; 3]));
            self.seq += 1;
        }
        self.hands.truncate(want);
        self.hands.clone()
    }
    fn muster(&mut self, crew: f64) {
        self.crew = self.max_crew.min(crew);
    }
    fn discharge(&mut self, crew: f64) {
        self.crew = crew.max(0.0);
    }
    fn release(&mut self, name: &str) {
        if let Some(i) = self.hands.iter().position(|h| h.name == name) {
            self.hands.remove(i);
        }
    }
    fn set_last_crew(&mut self, crew: f64) {
        self.last_crew = crew;
    }
}

fn hand(name: &str, role: &str, hall: bool, s: [f64; 3]) -> Hand {
    Hand { name: name.into(), role: role.into(), hall, fights: s[0], boardings: s[1], prior: s[2] }
}

fn hand_out(h: &Hand) -> Value {
    json!([h.name, h.role, h.hall, num(h.fights), num(h.boardings), num(h.prior)])
}

fn named(v: &[(String, String)]) -> Value {
    Value::Array(v.iter().map(|(n, r)| json!([n, r])).collect())
}

fn strs(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(f).collect()
}

#[test]
fn crew_and_cache() {
    check("f_crew_cache.json", 200, |name, a| match name {
        "crewDeal" => {
            let i = &a[0];
            let mut b = Boat {
                hull: f(&i["hull"]),
                max_crew: f(&i["maxCrew"]),
                crew: f(&i["crew"]),
                hands: i["hands"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|h| {
                        hand(
                            h[0].as_str().unwrap(),
                            h[1].as_str().unwrap(),
                            h[2].as_bool().unwrap(),
                            [f(&h[3]), f(&h[4]), f(&h[5])],
                        )
                    })
                    .collect(),
                away: i["away"].as_array().unwrap().iter().map(|n| n.as_str().unwrap().to_string()).collect(),
                uid: i["uid"].as_bool().unwrap(),
                crewed: i["crewed"].as_bool().unwrap(),
                charter: i["charter"].as_bool().unwrap(),
                fight: i["fight"].as_bool().unwrap(),
                last_crew: -1.0,
                seq: 0,
            };
            let out: Vec<Value> = a[1]
                .as_array()
                .unwrap()
                .iter()
                .map(|op| {
                    let k = f(&op[1]);
                    match op[0].as_str().unwrap() {
                        "stands" => {
                            let s = stands(&mut b);
                            let why = match s.why {
                                None => Value::Null,
                                Some(SpareWhy::LastMan) => json!(["lastMan"]),
                                Some(SpareWhy::Crossed) => json!(["crossed"]),
                                Some(SpareWhy::Ashore(h)) => json!(["ashore", s.hands[h].name]),
                            };
                            json!([
                                s.crewed,
                                s.charter,
                                num(s.crew),
                                num(s.max_crew),
                                s.fighting,
                                num(s.room),
                                num(s.spare),
                                why
                            ])
                        }
                        on_off => {
                            let (n, who) = if on_off == "on" { sign_on(&mut b, k) } else { sign_off(&mut b, k) };
                            json!([num(n), named(&who), num(b.crew), num(b.last_crew)])
                        }
                    }
                })
                .collect();
            json!([out, b.hands.iter().map(hand_out).collect::<Vec<_>>()])
        }
        "cache" => {
            let (kind, gold, swim) = (f(&a[0]), f(&a[1]), a[2].as_bool().unwrap());
            let lots = strs(&a[3]);
            let (overflow, give_nothing) = (a[4].as_bool().unwrap(), a[5].as_bool().unwrap());
            let raised = Raised::Paid(if kind == 1.0 { gold } else { 0.0 });
            let log = std::cell::RefCell::new(Vec::new());
            let (mut lot, mut item) = (0, 0);
            cache_hauled(
                raised,
                &mut |key, tier| {
                    log.borrow_mut().push(json!(["hold", key, num(tier)]));
                    let n = lots[lot] as usize;
                    lot += 1;
                    (0..n)
                        .map(|_| {
                            item += 1;
                            format!("i{}", item - 1)
                        })
                        .collect()
                },
                &mut |items| {
                    log.borrow_mut().push(json!(["give", items]));
                    !give_nothing && overflow
                },
                &mut |items| log.borrow_mut().push(json!(["note", items])),
                &mut |text, s| log.borrow_mut().push(json!(["say", text, num(s)])),
                swim,
            );
            Value::Array(log.into_inner())
        }
        "cachePromise" => {
            let mut said = Vec::new();
            let raised = Raised::Promise;
            cache_hauled::<String>(
                raised,
                &mut |_, _| unreachable!(),
                &mut |_| unreachable!(),
                &mut |_| {},
                &mut |_, _| {},
                false,
            );
            let r = &a[6];
            let things = r.get("things").map_or(0, |t| f(t) as usize);
            let text = promised_words(
                r["ok"].as_bool().unwrap(),
                r.get("gold").map_or(0.0, f),
                things,
                r.get("text").and_then(Value::as_str),
                a[2].as_bool().unwrap(),
            );
            said.push(json!(["say", text, 5]));
            Value::Array(said)
        }
        _ => panic!("unknown case {name}"),
    });
}
