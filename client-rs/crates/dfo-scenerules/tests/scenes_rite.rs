//! The faithful's rite against createRiteHost: conformance/fixtures/scenerules/scenes_rite.json.

mod common;

use std::collections::VecDeque;

use common::{check, f, num, same};
use dfo_events::gate::rite::rite_window;
use dfo_scenerules::scenes::top::rite_host::*;
use dfo_sysb::nr::rite_chest::RiteDay;
use serde_json::{json, Value};

struct Rite {
    host: RiteHost,
    pending: VecDeque<usize>,
    now: f64,
}

impl Rite {
    fn frame(&mut self, a: &Value, out: &mut Vec<Value>) {
        let foes: Vec<RiteFoe> = a[1]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| RiteFoe {
                key: v[0].as_str().unwrap().into(),
                career: f(&v[1]),
                role: v[2].as_bool(),
                own_site: v[3] == json!(true),
                dead: v[4] == json!(true),
                corpse: v[5] == json!(true),
                puppet: v[6] == json!(true),
                struck: v[7] == json!(true),
            })
            .collect();
        let feet = a[2].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
        let frame = RiteFrame {
            on: a[5] == json!(true),
            foes: &foes,
            feet,
            peer_sprang: a[3] == json!(true),
            peer_held_ago: f(&a[4]),
        };
        for d in self.host.frame(self.now, &frame) {
            out.push(match d {
                RiteDo::Drop => json!(["drop"]),
                RiteDo::Unsprang => json!(["unsprang"]),
                RiteDo::Forget => json!(["forget"]),
                RiteDo::Sprang => json!(["sprang"]),
                RiteDo::Spawn { index, career } => {
                    self.pending.push_back(index);
                    json!(["spawn", career])
                }
                RiteDo::Say(line) => json!(["say", line]),
                RiteDo::Near(line) => json!(["near", line]),
                RiteDo::Send(w) => json!(["send", w]),
            });
        }
    }
}

fn scenario(ops: &[Value], day: f64, px: f64, py: f64, mem: &mut RiteDay) {
    let near = if day == 20.0 { "Daggerfall" } else { "Wayrest" };
    let words = RiteWords::default();
    let host = RiteHost { c: None, mem: mem.clone(), words, day, px, py, near: near.into() };
    let mut r = Rite { host, pending: VecDeque::new(), now: 0.0 };
    r.now = rite_window(day).0 + if day == 20.0 { 1000.0 } else { 500.0 };
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let mut out = Vec::new();
        match a[0].as_str().unwrap() {
            "now" => {
                r.now = f(&a[1]);
                continue;
            }
            "onBroken" => {
                r.host.words.on_broken(&a[1]);
                continue;
            }
            "frame" => r.frame(a, &mut out),
            "land" => {
                for ok in a[1].as_array().unwrap() {
                    let i = r.pending.pop_front().unwrap();
                    let open = r.now < rite_window(r.host.day).1;
                    if let Some(c) = r.host.c.as_mut() {
                        if c.landed(i, ok == &json!(true), open) {
                            out.push(json!(["unsprang"]));
                        }
                    }
                }
            }
            "ask" => {
                let (w, day, px, py) = (&r.host.words, r.host.day, r.host.px, r.host.py);
                let got = json!([
                    w.is_broken(day, px, py),
                    w.is_cleared(day, px, py, true, r.host.mem.seen(day)),
                    w.is_cleared(day, px, py, false, r.host.mem.seen(day)),
                    num(w.cleared_at(day, px, py)),
                ]);
                assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
                continue;
            }
            k => panic!("unknown op {k}"),
        }
        let got = json!(out);
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
    *mem = r.host.mem;
}

#[test]
fn scenes_rite_matches_js() {
    // the rite's memory is the page's, one across both scenarios
    let mut mem = RiteDay::blank(-1.0);
    check("scenes_rite.json", 10, |name, a| match name {
        "riteScenario" => {
            scenario(a[0].as_array().unwrap(), f(&a[1]), f(&a[2]), f(&a[3]), &mut mem);
            Value::Null
        }
        "brokenLine" => {
            let by: Vec<String> = a[1].as_array().unwrap().iter().map(|s| s.as_str().unwrap().to_string()).collect();
            json!(rite_broken_line(a[0].as_str().unwrap(), &by, f(&a[2])))
        }
        k => panic!("unknown case {k}"),
    });
}
