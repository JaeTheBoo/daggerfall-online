//! The faithful's rite against createRiteHost: conformance/fixtures/scenerules/scenes_rite.json.

mod common;

use std::collections::VecDeque;

use common::{check, f, num, same};
use dfo_events::gate::rite::{rite_faithful_of, rite_local_of, rite_stands, rite_window};
use dfo_scenerules::scenes::top::rite_host::*;
use dfo_sysb::nr::rite_chest::RiteDay;
use serde_json::{json, Value};

struct Rite {
    c: Option<RiteCircle>,
    mem: RiteDay,
    words: RiteWords,
    pending: VecDeque<usize>,
    now: f64,
    day: f64,
    px: f64,
    py: f64,
    near: &'static str,
}

impl Rite {
    fn frame(&mut self, a: &Value, out: &mut Vec<Value>) {
        let (t, day, px, py) = (self.now, self.day, self.px, self.py);
        if a[5] != json!(true) || !rite_stands(day, t, None) {
            if self.c.take().is_some() {
                out.push(json!(["drop"]));
                out.push(json!(["unsprang"]));
            }
            return;
        }
        let c = self.c.get_or_insert_with(|| RiteCircle::new(day, px, py));
        let views: Vec<RiteFoe> = a[1]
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
        let [lx, lz] = rite_local_of(day);
        let d = a[2].as_array().map_or(f64::INFINITY, |p| (f(&p[0]) - lx).hypot(f(&p[2]) - lz));
        let (from, to) = rite_window(day);
        let holds = t >= from && t < to;
        let broken = self.words.broken(&c.key).cloned();
        let cleared = self.words.cleared(&c.key);
        let mem = self.mem.memory(day);
        if d <= 200.0 {
            c.tend(&views, holds, mem);
        }
        if c.own_live > 0 && cleared {
            out.push(json!(["drop"]));
            c.own_live = 0;
        }
        if holds && d <= RITE_SPRING_M {
            if let StandCall::Stand { todo, forget_peer } =
                c.maybe_stand(t, a[3] == json!(true), f(&a[4]), cleared, mem, broken.is_some())
            {
                if forget_peer {
                    out.push(json!(["forget"]));
                }
                if !todo.is_empty() {
                    out.push(json!(["sprang"]));
                }
                let roster = rite_faithful_of(day);
                for i in todo {
                    out.push(json!(["spawn", roster[i].career]));
                    self.pending.push_back(i);
                }
            }
        }
        if let Some(b) = broken.as_ref().filter(|_| holds && mem.said_broken == 0.0) {
            mem.said_broken = 1.0;
            out.push(json!(["say", rite_broken_line(self.near, &b.by, b.n)]));
        }
        if !holds && t >= to && !c.passed {
            let standing = views.iter().filter(|v| v.own_site && !v.dead).count() as u32;
            out.push(json!(["drop"]));
            if c.pass(standing, d, mem) {
                out.push(json!(["near", RITE_PASS]));
            }
        }
        if holds && d <= 55.0 {
            c.word(t, mem, broken.is_some(), |w| {
                out.push(json!(["send", w]));
                true
            });
        }
    }
}

fn scenario(ops: &[Value], day: f64, px: f64, py: f64, mem: &mut RiteDay) {
    let near = if day == 20.0 { "Daggerfall" } else { "Wayrest" };
    let words = RiteWords::default();
    let mut r = Rite { c: None, mem: mem.clone(), words, pending: VecDeque::new(), now: 0.0, day, px, py, near };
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
                r.words.on_broken(&a[1]);
                continue;
            }
            "frame" => r.frame(a, &mut out),
            "land" => {
                for ok in a[1].as_array().unwrap() {
                    let i = r.pending.pop_front().unwrap();
                    let open = r.now < rite_window(r.day).1;
                    if let Some(c) = r.c.as_mut() {
                        if c.landed(i, ok == &json!(true), open) {
                            out.push(json!(["unsprang"]));
                        }
                    }
                }
            }
            "ask" => {
                let (w, day, px, py) = (&r.words, r.day, r.px, r.py);
                let got = json!([
                    w.is_broken(day, px, py),
                    w.is_cleared(day, px, py, true, r.mem.seen(day)),
                    w.is_cleared(day, px, py, false, r.mem.seen(day)),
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
    *mem = r.mem;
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
