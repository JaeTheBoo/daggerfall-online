//! src/scenes/eventTheatres.js createEventTheatres and src/scenes/seasonHost.js laneSites against the JS
//! (conformance/dfo-ruleso/b_lanes.mjs).
mod common;

use std::collections::{HashMap, HashSet};

use common::{cases, check, f, num};
use serde_json::{json, Value};

use dfo_ruleso::event_theatres::{EventTheatres, Stamp, TheatreScans};
use dfo_ruleso::lane_sites::{LaneAsk, LaneSites, PastRoads};
use dfo_trades::pass::world::TheatreScan;

/// The fixture's scans objects: `s<id>:<t>` for a theatre it has, a throw for one it fails.
struct Fake<'a> {
    id: u64,
    has_whole: bool,
    whole: bool,
    have: &'a HashSet<i64>,
    fail: &'a HashSet<i64>,
}
impl TheatreScans for Fake<'_> {
    type Scan = String;
    fn id(&self) -> u64 {
        self.id
    }
    fn scan_of(&mut self, t: i64) -> Result<Option<String>, String> {
        if self.fail.contains(&t) {
            return Err("scan".into());
        }
        Ok(self.have.contains(&t).then(|| format!("s{}:{t}", self.id)))
    }
    fn whole_scan(&mut self, t: i64) -> Option<Result<Option<String>, String>> {
        if !self.has_whole {
            return None;
        }
        if self.fail.contains(&t) {
            return Some(Err("whole".into()));
        }
        Some(Ok((self.have.contains(&t) && self.whole).then(|| format!("s{}:{t}", self.id))))
    }
}

fn event_theatres(a: &[Value]) -> Value {
    let idle = a[0] == json!(true);
    let wholes: Vec<bool> = a[1].as_array().unwrap().iter().map(|v| *v == json!(true)).collect();
    let mut t = EventTheatres::new(idle);
    let (mut gen, mut land) = (f(&a[3]), f(&a[4]));
    let mut have: HashSet<i64> = [1, 3, 4, 8].into();
    let mut fail: HashSet<i64> = HashSet::new();
    let (mut cur, mut whole) = (0i64, true);
    let mut out = Vec::new();
    for op in a[2].as_array().unwrap() {
        let kind = op["op"].as_str().unwrap();
        if kind == "stamp" {
            gen = f(&op["gen"]);
            land = f(&op["land"]);
        }
        let st = Stamp { generation: gen, land };
        let mut fake = (cur >= 0).then(|| Fake {
            id: cur as u64,
            has_whole: wholes[cur as usize],
            whole,
            have: &have,
            fail: &fail,
        });
        let scans = fake.as_mut().map(|x| x as &mut dyn TheatreScans<Scan = String>);
        let lane = || op["t"].as_i64().unwrap();
        let got = match kind {
            "scanOf" => {
                t.scan_of(scans, st, lane()).map(|s| s.map_or(Value::Null, Value::from)).unwrap_or("threw".into())
            }
            "ready" => json!(t.ready((cur >= 0).then_some(cur as u64), st, lane())),
            "warmLanes" => t
                .warm_lanes(scans, st)
                .map(|l| Value::Array(l.into_iter().map(|(k, s)| json!([k, s])).collect()))
                .unwrap_or("threw".into()),
            "drain" => {
                let owed = t.busy();
                if owed {
                    t.drain(scans, st);
                }
                json!(owed)
            }
            _ => Value::Null,
        };
        match kind {
            "scans" => cur = op["cur"].as_i64().unwrap(),
            "have" if op["on"] == json!(true) => drop(have.insert(lane())),
            "have" => drop(have.remove(&lane())),
            "fail" if op["on"] == json!(true) => drop(fail.insert(lane())),
            "fail" => drop(fail.remove(&lane())),
            "whole" => whole = op["on"] == json!(true),
            _ => {}
        }
        out.push(json!({"got": got, "queued": u8::from(t.busy())}));
    }
    Value::Array(out)
}

fn theatre_scan(v: &Value) -> TheatreScan {
    let pairs = |k: &str| v[k].as_array().cloned().unwrap_or_default();
    TheatreScan {
        theatre: v["theatre"].as_i64().unwrap(),
        by_area: pairs("byArea")
            .iter()
            .map(|r| (r[0].as_i64().unwrap(), r[1].as_array().unwrap().iter().filter_map(Value::as_i64).collect()))
            .collect(),
        towns: v["towns"].as_array().cloned().unwrap_or_default(),
        town_of: pairs("townOf").iter().map(|r| (r[0].as_i64().unwrap(), r[1].as_u64().unwrap() as usize)).collect(),
    }
}

/// The season host's theatre scans: lane -> one of the fixture's scans (its index), one scans object.
struct Lanes<'a> {
    lanes: &'a HashMap<i64, usize>,
}
impl TheatreScans for Lanes<'_> {
    type Scan = usize;
    fn id(&self) -> u64 {
        1
    }
    fn scan_of(&mut self, t: i64) -> Result<Option<usize>, String> {
        Ok(self.lanes.get(&t).copied())
    }
}
struct Roads {
    from: f64,
    build: f64,
}
impl PastRoads for Roads {
    fn build(&self) -> f64 {
        self.build
    }
    fn landed_in(&self, x0: i64, _: i64, _: i64, _: i64) -> bool {
        x0 as f64 >= self.from
    }
}

fn lane_sites(scans: &[TheatreScan], steps: &[Value]) -> Value {
    let mut theatres = EventTheatres::new(false);
    let mut sites = LaneSites::default();
    let mut lanes: HashMap<i64, usize> = [(3, 0), (4, 1)].into();
    let mut roads = Roads { from: f64::INFINITY, build: 1.0 };
    let mut gen = 1.0;
    let mut last = String::new();
    let mut out = Vec::new();
    for s in steps {
        if let Some(l) = s["laidFrom"].as_str() {
            roads.from = l.parse().unwrap();
        }
        if !s["build"].is_null() {
            roads.build = f(&s["build"]);
        }
        if let Some(o) = s["lanes"].as_object() {
            lanes = o.iter().map(|(k, v)| (k.parse().unwrap(), v.as_u64().unwrap() as usize)).collect();
        }
        if !s["gen"].is_null() {
            gen = f(&s["gen"]);
        }
        let mut list = Vec::new();
        if let (Some(n), Some(stage)) = (s["n"].as_i64(), s["stage"].as_i64()) {
            let warm =
                theatres.warm_lanes(Some(&mut Lanes { lanes: &lanes }), Stamp { generation: gen, land: 1.0 }).unwrap();
            for (lane, i) in warm {
                let ask = LaneAsk {
                    n,
                    stage,
                    scan: &scans[i],
                    scan_id: i as u64,
                    roads: None,
                    roads_id: 0,
                    past: Some(&roads),
                    roads_version: f(&s["version"]),
                    now: f(&s["now"]),
                };
                for x in sites.sites(lane, &ask) {
                    list.push(json!([x.key, x.px, x.py, num(x.spot[0]), num(x.spot[1])]));
                }
            }
        }
        let text = Value::Array(list.clone()).to_string();
        out.push(if text == last { json!("same") } else { Value::Array(list) });
        last = text;
    }
    Value::Array(out)
}

#[test]
fn lanes() {
    let all = cases("b_lanes.json");
    let scans: Vec<TheatreScan> =
        all.iter().find(|c| c[0] == "laneScans").unwrap()[1][0].as_array().unwrap().iter().map(theatre_scan).collect();
    check("b_lanes.json", 70, |name, a| match name {
        "eventTheatres" => event_theatres(a),
        "laneScans" => Value::Null,
        "laneSites" => lane_sites(&scans, a[0].as_array().unwrap()),
        other => panic!("no case {other}"),
    });
}
