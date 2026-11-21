//! The band and raider chases against the JS (conformance/dfo-rulesac/b_band.mjs): world.js's own functions run over a
//! fake host whose answers are queued per kind; the Rust door pops them and logs what it was asked.
mod common;

use std::collections::{HashMap, VecDeque};

use common::{cases, f, same, untag};
use dfo_rulesac::band_chase::{
    ledger_heard_spent, said_spent_stale, BandBook, BandDoor, Chasee, Met, RaidBook, RaidDoor,
};
use indexmap::IndexSet;
use serde_json::{json, Map, Value};

/// The fake host: this op's state, the queued answers, what was asked.
struct Host {
    st: Value,
    q: HashMap<String, VecDeque<Value>>,
    c: Map<String, Value>,
    known: IndexSet<String>,
}

impl Host {
    fn ask(&mut self, kind: &str, args: Value) -> Value {
        self.c.entry(kind).or_insert_with(|| json!([])).as_array_mut().unwrap().push(args);
        self.q.get_mut(kind).and_then(VecDeque::pop_front).unwrap_or_else(|| panic!("no {kind} answer queued"))
    }
    fn b(&self, k: &str) -> bool {
        self.st[k].as_bool().unwrap_or(false)
    }
    fn n(&self, k: &str) -> f64 {
        f(&self.st[k])
    }
    fn pair(&self, k: &str) -> (f64, f64) {
        (f(&self.st[k][0]), f(&self.st[k][1]))
    }
}

impl BandDoor<Value, Value> for Host {
    fn move_busy(&self) -> bool {
        self.b("busy")
    }
    fn view_up(&self) -> bool {
        self.b("up")
    }
    fn holds(&self) -> bool {
        self.b("hold")
    }
    fn chase_off(&self) -> bool {
        self.b("off")
    }
    fn band_ms(&self) -> f64 {
        self.n("ms")
    }
    fn feet(&self) -> (f64, f64) {
        self.pair("feet")
    }
    fn scale(&self) -> f64 {
        self.n("scale")
    }
    fn pixel(&self) -> (f64, f64) {
        self.pair("pixel")
    }
    fn bands_near(&mut self, at: (f64, f64), ms: f64, night: bool) -> Vec<Value> {
        let list = self.ask("near", json!([at.0, at.1, ms, night])).as_array().cloned().unwrap_or_default();
        for b in &list {
            self.known.insert(b.chase_id().to_string());
        }
        list
    }
    fn night_at(&mut self, ms: f64) -> bool {
        self.ask("night", json!([ms])).as_bool().unwrap()
    }
    fn stealth(&self) -> f64 {
        self.n("stealth")
    }
    fn perf_now(&self) -> f64 {
        self.n("perf")
    }
    fn roll(&mut self) -> f64 {
        f(&self.ask("roll", json!([])))
    }
    fn roll_make(&mut self, b: &Value) -> Option<Value> {
        let mk = self.ask("make", json!([b.chase_id()]));
        (!mk.is_null()).then_some(mk)
    }
    fn wander(&mut self, b: &Value, ms: f64) -> (f64, f64) {
        let p = self.ask("wander", json!([b.chase_id(), ms]));
        (f(&p[0]), f(&p[1]))
    }
    fn room(&mut self, mk: Option<&Value>) -> bool {
        self.ask("room", json!([mk])).as_bool().unwrap()
    }
    fn journey_met(&mut self) -> Met {
        match self.ask("met", json!([])).as_str().unwrap() {
            "avoided" => Met::Avoided,
            "ignored" => Met::Ignored,
            _ => Met::Met,
        }
    }
    fn yaw(&mut self, pos: (f64, f64)) -> f64 {
        f(&self.ask("yaw", json!([pos.0, pos.1])))
    }
    fn stand(&mut self, mk: Option<&Value>, yaw: f64, dist: f64) -> bool {
        self.ask("stand", json!([mk, yaw, dist])).as_bool().unwrap()
    }
    fn say_spent(&mut self, id: &str) {
        self.ask("say", json!([id]));
    }
}

impl RaidDoor<Value> for Host {
    fn holds(&self) -> bool {
        self.b("hold") || self.b("busy")
    }
    fn at_sea(&self) -> bool {
        self.b("at")
    }
    fn naval_on(&self) -> bool {
        self.b("naval")
    }
    fn raid_ships(&mut self, at_sea: bool) {
        self.ask("ships", json!([at_sea]));
    }
    fn naval_held(&self) -> Vec<(String, (f64, f64))> {
        let held = self.st["held"].as_array().cloned().unwrap_or_default();
        held.iter().map(|h| (h[0].as_str().unwrap().to_string(), (f(&h[1]), f(&h[2])))).collect()
    }
    fn scale(&self) -> f64 {
        self.n("scale")
    }
    fn view_up(&self) -> bool {
        self.b("up")
    }
    fn feet(&self) -> (f64, f64) {
        self.pair("feet")
    }
    fn night(&self) -> bool {
        self.b("night")
    }
    fn perf_now(&self) -> f64 {
        self.n("perf")
    }
    fn raid_ms(&self) -> f64 {
        self.n("ms")
    }
    fn pixel(&self) -> (f64, f64) {
        self.pair("pixel")
    }
    fn raiders_near(&mut self, at: (f64, f64), ms: f64) -> Vec<Value> {
        let list = self.ask("raiders", json!([at.0, at.1, ms])).as_array().cloned().unwrap_or_default();
        for r in &list {
            self.known.insert(r.chase_id().to_string());
        }
        list
    }
    fn sea(&mut self, x: f64, z: f64) -> bool {
        self.ask("sea", json!([x, z])).as_bool().unwrap()
    }
    fn contact(&mut self) {
        self.ask("contact", json!([]));
    }
    fn say_spent(&mut self, id: &str) {
        self.ask("say", json!([id]));
    }
}

fn peers(p: &indexmap::IndexMap<String, dfo_rulesac::band_chase::PeerWord>) -> Value {
    p.iter().map(|(id, w)| json!([id, w.x, w.z, w.at, w.from, w.hold])).collect()
}

fn band_snap(b: &BandBook<Value, Value>, known: &IndexSet<String>) -> Map<String, Value> {
    let o = json!({
        "seen": {
            "at": b.seen.at.map(|(x, y)| json!([x, y])),
            "life": b.seen.life,
            "night": b.seen.night,
            "list": b.seen.list.iter().map(|o| o.chase_id()).collect::<Vec<_>>(),
        },
        "chase": b.chase.iter().map(|(id, c)| json!([id, c.band.chase_id(), c.pos.0, c.pos.1, c.gain_at, c.best, c.dist, c.tries, c.retry_at, c.yaw])).collect::<Vec<_>>(),
        "wild": known.iter().filter(|id| b.wild.alerted(id) || b.wild.unaware(id)).map(|id| json!([id, b.wild.alerted(id), b.wild.alerted_at(id)])).collect::<Vec<_>>(),
        "spent": b.spent.iter().collect::<Vec<_>>(),
        "make": b.make.iter().map(|(id, m)| json!([id, m])).collect::<Vec<_>>(),
        "pos": b.pos.iter().map(|(id, p)| json!([id, p.0, p.1, p.2])).collect::<Vec<_>>(),
        "peer": peers(&b.peer),
        "spentAt": b.spent_at,
        "wordKey": b.word_key,
        "clock": b.clock,
    });
    o.as_object().unwrap().clone()
}

fn raid_snap(r: &RaidBook<Value>) -> Map<String, Value> {
    let mut o = Map::new();
    o.insert(
        "raid".into(),
        json!({
            "list": r.list.iter().map(|o| o.chase_id()).collect::<Vec<_>>(),
            "at": r.at,
            "chase": r.chase.iter().map(|(id, c)| json!([id, c.raider.chase_id(), c.pos.0, c.pos.1, c.best, c.best_at])).collect::<Vec<_>>(),
            "spent": r.spent.iter().collect::<Vec<_>>(),
            "clock": r.clock,
            "life": r.life,
            "peer": peers(&r.peer),
            "spentAt": r.spent_at,
            "wordKey": r.word_key,
        }),
    );
    o
}

fn run_case(raid: bool, args: &[Value]) -> (Vec<Value>, Map<String, Value>) {
    let ops = args[0].as_array().unwrap();
    let q = args[1].as_object().unwrap();
    let mut h = Host {
        st: Value::Null,
        q: q.iter().map(|(k, v)| (k.clone(), v.as_array().unwrap().iter().cloned().collect())).collect(),
        c: Map::new(),
        known: IndexSet::new(),
    };
    let mut bands: BandBook<Value, Value> = BandBook::default();
    let mut raids: RaidBook<Value> = RaidBook::default();
    let mut out = Vec::new();
    for op in ops {
        h.st = op["st"].clone();
        let mut frame = op["frame"].as_bool().unwrap_or(false).then(|| json!({}));
        let mut ret = Value::Null;
        let str_of = |k: &str| op[k].as_str().unwrap_or("").to_string();
        match op["op"].as_str().unwrap() {
            "frame" => bands.frame(&mut h, f(&op["now"]), f(&op["dt"])),
            "hear" => {
                let (perf, pixel, ms) = (h.n("perf"), h.pair("pixel"), h.n("ms"));
                bands.hear(&str_of("from"), &op["raw"], f(&op["hold"]), f(&op["aged"]), perf, pixel, ms, "mmm");
            }
            "word" => ret = json!(bands.word(frame.as_mut(), op["full"].as_bool().unwrap())),
            "view" => ret = BandBook::view(&mut bands, &mut h).iter().map(|b| json!(b.chase_id())).collect(),
            "heard" => {
                let ids: Vec<String> =
                    op["ids"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
                ledger_heard_spent(&ids, &mut bands, &mut raids);
            }
            "drop" => bands.drop_all(&mut |id| BandDoor::say_spent(&mut h, id)),
            "reset" => bands.reset(),
            "rframe" => raids.frame(&mut h, f(&op["dt"])),
            "rhear" => {
                let (perf, pixel, ms) = (h.n("perf"), h.pair("pixel"), h.n("ms"));
                raids.hear(&str_of("from"), &op["raw"], f(&op["hold"]), f(&op["aged"]), perf, pixel, ms, "mmm");
            }
            "rword" => ret = json!(raids.word(&h, frame.as_mut(), op["full"].as_bool().unwrap())),
            o => panic!("op {o}"),
        }
        let mut s = Map::new();
        s.insert("ret".into(), ret);
        s.insert("frame".into(), frame.unwrap_or(Value::Null));
        s.extend(if raid { raid_snap(&raids) } else { band_snap(&bands, &h.known) });
        out.push(Value::Object(s));
    }
    (out, h.c)
}

/// Non-finite numbers: the JS tags them; serde_json cannot hold them, so a Rust NaN or infinity becomes null. Untag
/// the JS side's to null as well (the one place they show is a raid chase's first best, Infinity).
fn nulled(v: &Value) -> Value {
    match untag(v) {
        Value::Array(a) => Value::Array(a.iter().map(nulled).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), nulled(v))).collect()),
        Value::String(s) if s.starts_with("#num:") => Value::Null,
        x => x,
    }
}

fn check_runs(file: &str, raid: bool, min: usize) {
    let all = cases(file);
    assert!(all.len() >= min, "{file} shrank: {} runs", all.len());
    for (k, c) in all.iter().enumerate() {
        let args = c[1].as_array().unwrap();
        let (want_out, want_c) = (c[2][0].as_array().unwrap(), &c[2][1]);
        let (got_out, got_c) = run_case(raid, args);
        let ops = args[0].as_array().unwrap();
        for (i, (w, g)) in want_out.iter().zip(&got_out).enumerate() {
            let w = nulled(w);
            assert!(same(&w, g), "{file} run {k} op {i} {}:\n  js:   {w}\n  rust: {g}", ops[i]);
        }
        assert_eq!(want_out.len(), got_out.len());
        let got_c = Value::Object(got_c);
        assert!(
            same(&nulled(want_c), &got_c),
            "{file} run {k}: the host was asked otherwise:\n  js:   {want_c}\n  rust: {got_c}"
        );
    }
}

#[test]
fn band_chase_matches_world_js() {
    check_runs("b_band.json", false, 18);
}

#[test]
fn raid_chase_matches_world_js() {
    check_runs("c_raid.json", true, 22);
}

#[test]
fn said_spent_stale_matches() {
    common::check("d_stale.json", 27, |_, a| json!(said_spent_stale(a[0].as_str().unwrap(), f(&a[1]), f(&a[2]))));
}
