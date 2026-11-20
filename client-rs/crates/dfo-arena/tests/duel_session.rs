//! Replays `conformance/arena-duel.fixture.mjs`'s duel session files: the ring's geometry and words, and the state
//! machine driven over scripted and seeded scenarios - every frame sent, line said and hook called, and the state
//! after each step, as the JS had them.
#[path = "duel_util.rs"]
mod util;

use dfo_arena::duel::session::*;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use util::{denorm, fx, load, norm, num, ser};

fn pt(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}

#[test]
fn geometry_and_words() {
    let f = load("session-pure");
    let geo = f["geo"].as_array().unwrap();
    assert!(geo.len() > 300);
    for g in geo {
        let (a, b) = (pt(&g["a"]), pt(&g["b"]));
        assert_eq!(fx(ground_distance(&a, &b)), g["gd"], "{g}");
        assert_eq!(fx(world_ground_metres(&a, &b)), g["wm"], "{g}");
        let rc = ring_centre(&a, &b).map(|c| json!(c.iter().map(|x| fx(*x)).collect::<Vec<_>>()));
        assert_eq!(rc.unwrap_or(Value::Null), g["rc"], "{g}");
        let radius = if g["radius"].is_null() { DUEL_RADIUS_M } else { num(&g["radius"]) };
        let body = if g["bodyR"].is_null() { 0.0 } else { num(&g["bodyR"]) };
        let cl = clamp_to_ring(&a, &b, radius, body).map(|c| json!([fx(c[0]), fx(c[1])]));
        assert_eq!(cl.unwrap_or(Value::Null), g["cl"], "{g}");
    }
    for w in f["words"].as_array().unwrap() {
        let why = w["why"].as_str().unwrap();
        let name = w["name"].as_str().unwrap_or("They");
        assert_eq!(duel_lost_text(why, name), w["lost"]);
        assert_eq!(duel_won_text(why, name), w["won"]);
        assert_eq!(duel_why_text(why, name), w["text"]);
    }
    for r in f["rings"].as_array().unwrap() {
        let got = valid_ring_record(&denorm(&r["in"])).map(|x| ser(&x)).unwrap_or(Value::Null);
        assert_eq!(got, r["out"], "{}", r["in"]);
    }
}

/// The fixture's fake world, as the JS host read it.
struct World {
    t: f64,
    can: Option<String>,
    send_ok: bool,
    near: HashMap<String, bool>,
    reaches: HashMap<String, bool>,
    my_pos: Option<[f64; 3]>,
    peer_pos: HashMap<String, Option<[f64; 3]>>,
    ring: HashMap<String, Option<[f64; 3]>>,
    rng: u32,
    log: Vec<Value>,
    last_s: Option<String>,
}

fn p3(v: &Value) -> Option<[f64; 3]> {
    v.as_array().map(|a| [num(&a[0]), num(&a[1]), num(&a[2])])
}

impl DuelHost for World {
    fn send(&mut self, f: &DuelFrame) -> bool {
        let ok = self.send_ok;
        self.log.push(json!(["send", ser(f), ok]));
        if ok {
            self.last_s = Some(f.s.clone());
        }
        ok
    }
    fn now(&self) -> f64 {
        self.t
    }
    fn rand(&mut self) -> f64 {
        // mulberry32, the fixture's die
        self.rng = self.rng.wrapping_add(0x6d2b_79f5);
        let mut t = self.rng;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
    fn say(&mut self, text: &str) {
        self.log.push(json!(["say", text]));
    }
    fn peer_name(&self, id: &str) -> Option<String> {
        match id {
            "peerAA" => Some("Ana".into()),
            "peerZZ" => Some("Zed".into()),
            _ => None,
        }
    }
    fn self_id(&self) -> String {
        "peerMM".into()
    }
    fn near(&self, p: &str) -> bool {
        *self.near.get(p).unwrap_or(&true)
    }
    fn can(&self) -> Option<String> {
        self.can.clone()
    }
    fn ring_for(&self, p: &str) -> Option<[f64; 3]> {
        match self.ring.get(p) {
            Some(r) => *r,
            None => Some([4000.0, 2.0, 8000.0]),
        }
    }
    fn reaches(&self, p: &str) -> bool {
        *self.reaches.get(p).unwrap_or(&true)
    }
    fn my_pos(&self) -> Option<[f64; 3]> {
        self.my_pos
    }
    fn peer_pos(&self, p: &str) -> Option<[f64; 3]> {
        self.peer_pos.get(p).copied().flatten()
    }
    fn on_prompt(&mut self, p: &str) {
        self.log.push(json!(["prompt", p]));
    }
    fn on_start(&mut self, d: &Duel) {
        self.log.push(json!(["start", d.s]));
    }
    fn on_hp(&mut self, g: &DuelRefIn, _d: &Duel) {
        self.log.push(json!(["hp", g.s]));
    }
    fn on_bout(&mut self, d: &Duel) {
        self.log.push(json!(["bout", d.s]));
    }
    fn on_end(&mut self, _d: &Duel, e: &DuelEnd) {
        self.log.push(json!(["end", ser(e)]));
    }
    fn on_receipt(&mut self, rc: &str) {
        self.log.push(json!(["rc", rc]));
    }
    fn on_heal(&mut self, d: &Duel) {
        self.log.push(json!(["heal", d.s]));
    }
    fn on_change(&mut self) {
        self.log.push(json!(["change"]));
    }
}

fn snapshot(d: &Duel) -> Value {
    let v = ser(d);
    let mut o = v.as_object().unwrap().clone();
    o.retain(|k, _| {
        ["peer", "s", "c", "sub", "startedAt", "n", "phase", "overAt", "end", "goneSince", "outSince", "fightSaid", "h"]
            .contains(&k.as_str())
    });
    Value::Object(o)
}

#[test]
fn scenarios() {
    let all = load("session-scenarios");
    let peers = ["peerAA", "peerBB", "peerZZ"];
    let mut steps_run = 0;
    for sc in all.as_array().unwrap() {
        let seed = sc["seed"].as_u64().unwrap() as u32;
        let mut w = World {
            t: 1000.0,
            can: None,
            send_ok: true,
            near: HashMap::new(),
            reaches: HashMap::new(),
            my_pos: None,
            peer_pos: HashMap::new(),
            ring: HashMap::new(),
            rng: seed,
            log: Vec::new(),
            last_s: None,
        };
        let mut m = DuelManager::new();
        let ops = sc["ops"].as_array().unwrap();
        let steps = sc["steps"].as_array().unwrap();
        for (i, (op, want)) in ops.iter().zip(steps).enumerate() {
            w.log.clear();
            let sid = |s: &Value, w: &World| -> String {
                match s.as_str().unwrap() {
                    "@last" => w.last_s.clone().unwrap_or_else(|| "nolast0000".into()),
                    s => s.to_string(),
                }
            };
            let ret = match op["op"].as_str().unwrap() {
                "set" => {
                    for (k, v) in op["w"].as_object().unwrap() {
                        match k.as_str() {
                            "t" => w.t = num(v),
                            "can" => w.can = v.as_str().map(str::to_string),
                            "sendOk" => w.send_ok = v.as_bool().unwrap(),
                            "myPos" => w.my_pos = p3(v),
                            "near" | "reaches" | "peerPos" | "ring" => {
                                for (p, x) in v.as_object().unwrap() {
                                    match k.as_str() {
                                        "near" => _ = w.near.insert(p.clone(), x.as_bool().unwrap()),
                                        "reaches" => _ = w.reaches.insert(p.clone(), x.as_bool().unwrap()),
                                        "peerPos" => _ = w.peer_pos.insert(p.clone(), p3(x)),
                                        _ => _ = w.ring.insert(p.clone(), p3(x)),
                                    }
                                }
                            }
                            k => panic!("set {k}"),
                        }
                    }
                    Value::Null
                }
                "request" => ser(&m.request(&mut w, op["peer"].as_str().unwrap())),
                "accept" => ser(&m.accept(&mut w, op["peer"].as_str().unwrap())),
                "decline" => ser(&m.decline(&mut w, op["peer"].as_str().unwrap())),
                "yield" => ser(&m.yield_duel(&mut w)),
                "blow" => {
                    let body: Map<String, Value> = denorm(&op["body"]).as_object().unwrap().clone();
                    json!(m.blow(&mut w, op["kind"].as_str().unwrap(), &body))
                }
                "frame" => {
                    let d = &op["d"];
                    let din = DuelIn {
                        k: d["k"].as_str().unwrap().into(),
                        s: sid(&d["s"], &w),
                        why: d["why"].as_str().map(str::to_string),
                        c: p3(&d["c"]),
                    };
                    m.on_frame(&mut w, op["from"].as_str().unwrap(), &din, op["sub"].as_str());
                    Value::Null
                }
                "ref" => {
                    let mut g: DuelRefIn = serde_json::from_value(denorm(&op["g"])).unwrap();
                    g.s = sid(&op["g"]["s"], &w);
                    m.on_ref(&mut w, &g);
                    Value::Null
                }
                "tick" => {
                    m.tick(&mut w);
                    Value::Null
                }
                "gone" => {
                    m.peer_gone(&mut w, op["peer"].as_str().unwrap());
                    Value::Null
                }
                "reset" => {
                    m.reset(&mut w);
                    Value::Null
                }
                o => panic!("op {o}"),
            };
            let got = json!({
                "ret": ret,
                "log": norm(Value::Array(w.log.clone())),
                "duel": m.duel().map(snapshot).unwrap_or(Value::Null),
                "live": m.live().is_some(),
                "fighting": m.fighting(&w),
                "opponent": m.opponent(),
                "states": peers.iter().map(|p| m.state_for(p)).collect::<Vec<_>>(),
                "asks": ser(&m.asks()),
            });
            assert_eq!(got, *want, "seed {seed} step {i}: {op}");
            steps_run += 1;
        }
    }
    assert!(steps_run > 2000, "{steps_run}");
}
