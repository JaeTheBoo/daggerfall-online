//! The gate lanes against the JS: conformance/fixtures/scenerules/scenes_gateLanes.json.

mod common;

use std::cell::{Cell, RefCell};

use common::{check, f, same};
use dfo_scenerules::scenes::gate::gate_lanes::*;
use serde_json::{json, Value};

/// The fixture's stand-in scanner: theatre t costs (t % 3) + 1 units, `more` asked after each but the last.
#[derive(Default)]
struct Stub {
    gen: Cell<f64>,
    land: Cell<f64>,
    theatres: RefCell<Vec<i64>>,
    log: RefCell<Vec<Value>>,
}

impl ScanHost for Stub {
    type Scan = (i64, Vec<i64>);
    type Site = Value;
    type Scanner = (i64, i64);
    fn generation(&self) -> f64 {
        self.gen.get()
    }
    fn land(&self) -> f64 {
        self.land.get()
    }
    fn theatres(&self) -> Vec<i64> {
        self.theatres.borrow().clone()
    }
    fn open(&self, t: i64) -> bool {
        t != 9
    }
    fn scanner(&self, t: i64) -> (i64, i64) {
        (t, 0)
    }
    fn step(&self, s: &mut (i64, i64), mut more: Option<&mut dyn FnMut() -> bool>) -> Option<(i64, Vec<i64>)> {
        let t = s.0;
        loop {
            s.1 += 1;
            self.log.borrow_mut().push(json!(["unit", t]));
            if s.1 > t % 3 {
                return Some((t, if t % 4 == 0 { vec![] } else { vec![t * 10] }));
            }
            if let Some(m) = more.as_mut() {
                if !m() {
                    return None;
                }
            }
        }
    }
    fn has_ground(&self, s: &(i64, Vec<i64>)) -> bool {
        !s.1.is_empty()
    }
    fn site(&self, n: f64, s: &(i64, Vec<i64>)) -> Option<Value> {
        Some(json!({ "n": n, "t": s.0 }))
    }
}

fn scan_json(s: Option<(i64, Vec<i64>)>) -> Value {
    s.map_or(Value::Null, |(t, a)| json!({ "theatre": t, "areas": a }))
}

fn scenario(ops: &[Value], idle: bool) {
    let h = Stub::default();
    h.gen.set(1.0);
    h.land.set(1.0);
    *h.theatres.borrow_mut() = vec![0, 3, 1, 4, 7, 12, 9];
    let mut s: TheatreGateScans<Stub> = TheatreGateScans::new(idle);
    for (n, o) in ops.iter().enumerate() {
        let (a, want) = (&o[0], &o[1]);
        h.log.borrow_mut().clear();
        let got = match a[0].as_str().unwrap() {
            "env" => {
                h.gen.set(f(&a[1]));
                h.land.set(f(&a[2]));
                *h.theatres.borrow_mut() = a[3].as_array().unwrap().iter().map(|t| t.as_i64().unwrap()).collect();
                continue;
            }
            "theatres" => json!(s.theatres(&h)),
            "siteOf" => s.site_of(&h, f(&a[1])).unwrap_or(Value::Null),
            "wholeScan" => scan_json(s.whole_scan(&h, a[1].as_i64().unwrap())),
            "scanOf" => scan_json(Some(s.scan_of(&h, a[1].as_i64().unwrap()))),
            "idle" => {
                let mut budget = f(&a[1]);
                if s.warming {
                    let mut more = || {
                        let r = budget > 2.0;
                        budget -= 1.0;
                        r
                    };
                    s.warm_slice(&h, &mut more);
                }
                Value::Null
            }
            k => panic!("unknown op {k}"),
        };
        let got = json!([got, h.log.borrow().clone(), if s.warming { 1 } else { 0 }]);
        assert!(same(&got, want), "op {n} {a}: rust {got}, js {want}");
    }
}

#[test]
fn scenes_gate_lanes_matches_js() {
    check("scenes_gateLanes.json", 11, |name, a| match name {
        "scansScenario" => {
            scenario(a[0].as_array().unwrap(), a[1] == json!(true));
            Value::Null
        }
        "lanes" => {
            let ts = a[0].as_array().map(|t| t.iter().map(|x| x.as_i64().unwrap()).collect());
            let here = a[2].is_object().then(|| (f(&a[2]["x"]), f(&a[2]["y"])));
            // the scans are asked only while the lanes stand
            let asked = std::cell::Cell::new(false);
            let lanes_ok = a[1] == json!(true);
            let lanes = gate_lanes(
                || {
                    asked.set(true);
                    ts
                },
                lanes_ok,
                |t| t != 6,
            );
            assert!(lanes_ok || !asked.get(), "theatres asked with the lanes down");
            let picks: Vec<Option<(f64, f64)>> = a[3]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| p.as_array().map(|p| (p[0].as_f64().unwrap_or(f64::NAN), p[1].as_f64().unwrap_or(f64::NAN))))
                .collect();
            let near = nearest_lane(&lanes, &picks, here).map(|i| lanes[i]);
            json!([lanes, near])
        }
        k => panic!("unknown case {k}"),
    });
}
