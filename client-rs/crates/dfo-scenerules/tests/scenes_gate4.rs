//! The court's ledgers against createGateCourt: conformance/fixtures/scenerules/scenes_gate4.json.

mod common;

use common::{check, f, same};
use dfo_events::gate::brain::{in_court, nearest_court, COURT_CENTRE, POSE_SLACK};
use dfo_events::gate::receipt::read_receipt;
use dfo_scenerules::scenes::gate::court_ledger::*;
use serde_json::{json, Value};

#[derive(Default)]
struct Court {
    s: Option<Value>,
    day: Option<f64>,
    now: f64,
    feet: Option<[f64; 3]>,
    watching: bool,
    receipt: Option<String>,
    l: CourtLedger,
}

impl Court {
    fn live(&self) -> bool {
        self.s.as_ref().is_some_and(|s| !s["day"].is_null() && s["fell"].is_null() && s["wrath"].is_null())
    }
    fn in_his_court(&self) -> bool {
        // bossPlace: he stands at (0, 0) through the scenario
        self.feet.is_some_and(|p| {
            in_court(p[0] - COURT_CENTRE[0], p[2] - COURT_CENTRE[2], nearest_court(0.0, 0.0), POSE_SLACK)
        })
    }
    fn send_owed(&mut self, out: &mut Vec<Value>) {
        let (t, w) = (self.now, self.watching);
        self.l.send_owed(t, w, |h| {
            out.push(json!(["heal", h.iter().map(|(b, n)| json!([b, n])).collect::<Vec<_>>()]));
            true
        });
    }
    fn frame(&mut self, out: &mut Vec<Value>) {
        self.l.frame_start();
        let Some(s) = self.s.clone().filter(|s| !s["day"].is_null()) else {
            if self.day.is_some() {
                if self.l.heal_owed() {
                    self.send_owed(out);
                }
                self.l.reset(None);
                self.day = None;
            }
            return;
        };
        let day = f(&s["day"]);
        if self.day != Some(day) {
            self.l.reset(Some(day));
            self.day = Some(day);
        }
        let fell = s["fell"].as_f64();
        if let Some(chance) = self.l.judge_trap(day, fell) {
            out.push(json!(["trap", chance]));
        }
        let claims = self.receipt.as_deref().and_then(read_receipt).is_some();
        match self.l.burst(true, fell, self.now, claims) {
            Burst::NoSpoils => out.push(json!(["say", NO_SPOILS])),
            Burst::Roll => panic!("no receipt reads in this scenario"),
            Burst::Wait => {}
        }
        let tithe = s["tithe"].as_f64();
        if self.l.tithe_due(tithe, self.watching) {
            self.l.tithe_take(tithe.unwrap());
            out.push(json!(["take"]));
        }
        if self.l.heal_due(self.now) {
            self.send_owed(out);
        }
    }
}

fn scenario(ops: &[Value]) {
    let mut c = Court { now: 1000.0, ..Default::default() };
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        let mut out = Vec::new();
        let got = match a[0].as_str().unwrap() {
            "state" => {
                c.s = a[1].is_object().then(|| a[1].clone());
                continue;
            }
            "now" => {
                c.now = f(&a[1]);
                continue;
            }
            "feet" => {
                c.feet = a[1].as_array().map(|p| [f(&p[0]), f(&p[1]), f(&p[2])]);
                continue;
            }
            "watch" => {
                c.watching = a[1] == json!(true);
                continue;
            }
            "receipt" => {
                c.receipt = a[1].as_str().map(String::from);
                continue;
            }
            "frame" => {
                c.frame(&mut out);
                Value::Null
            }
            "healedBy" => {
                let live = c.live();
                json!(c.l.healed_by(live, a[1].as_str().unwrap_or(""), f(&a[2]), c.watching))
            }
            "hit" => {
                let s = c.s.clone().unwrap_or(Value::Null);
                let g = |k: &str| s[k].as_f64().unwrap_or(0.0);
                let dmg = court_hit(
                    c.live(),
                    f(&a[2]),
                    c.now,
                    g("shieldUntil"),
                    s["sd"] == json!(true),
                    g("stunUntil"),
                    c.in_his_court(),
                    f(&a[1]),
                );
                // unserved terms: a blow under one point is none
                match dmg.filter(|d| *d >= 1.0 && !c.watching) {
                    Some(d) => {
                        let q = c.l.blow_q("b");
                        out.push(json!(["send", { "q": q, "d": d, "r": f(&a[2]) }]));
                        json!(true)
                    }
                    None => json!(false),
                }
            }
            "trapped" => {
                let (live, day) = (c.live(), c.s.as_ref().map_or(f64::NAN, |s| f(&s["day"])));
                json!(c.l.trapped(live, day, c.now, f(&a[1]), f(&a[2])))
            }
            "trapNow" => json!(c.l.trap_now(c.now)),
            k => panic!("unknown op {k}"),
        };
        // the court's other words (its portal's) are the drawing thread's
        let theirs: Vec<Value> = want[1]
            .as_array()
            .unwrap()
            .iter()
            .filter(|w| w[0] != "say" || w[1] == NO_SPOILS || w[1] == SPILLED || w[1] == SPILLED_RITE)
            .cloned()
            .collect();
        let got = json!([got, out]);
        let want = json!([want[0], theirs]);
        assert!(same(&got, &want), "op {n} {a}: rust {got}, js {want}");
    }
}

#[test]
fn scenes_gate4_matches_js() {
    check("scenes_gate4.json", 1, |name, a| match name {
        "courtScenario" => {
            scenario(a[0].as_array().unwrap());
            Value::Null
        }
        k => panic!("unknown case {k}"),
    });
}
