//! This device's half of the players' share of the towns: `src/net/townEconBook.js` `createTownEconBook`. The shares
//! read and held, the Watch's ticks kept and claimed, a captain's dealing vouched by a tick, and the towns walked into
//! reported once a day. The book's fixed words and clocks are dfo-netrest `laws::books`; the law it asks
//! (townEconLaw.js: TOWN_WATCH_CLAIM_MAX, the sea's reach, townReportOf) is dfo-netrest `laws::town_econ`; the reading
//! of the shares (townEcon.js) is dfo-rulesm `town_econ`. `parseTownCommand` and `townAuditLines` are dfo-netrest
//! `laws::commands`.
//!
//! The JS asks its door (`econ`, `witness`, `watch`) and goes on when the promise answers. Here every ask is queued
//! ([`TownBook::take_asks`]) and the host hands each answer back ([`TownBook::econ_answered`],
//! [`TownBook::witness_answered`], [`TownBook::watch_answered`]), in the order the door answers them. A read of the
//! shares is asked after the step that wanted it, as the JS asks it a microtask on.

use serde_json::{json, Map, Value};

use dfo_items::js::{to_number, truthy};
use dfo_netrest::laws::books::{
    TOWN_ECON_CLAIM_EVERY_MS, TOWN_ECON_DONE, TOWN_ECON_DUE_LOOK_MS, TOWN_ECON_REPORTED_KEY, TOWN_ECON_REPORTED_MAX,
    TOWN_ECON_RETRY_MS, TOWN_ECON_STOPS, TOWN_ECON_WATCH_HELD_MAX, TOWN_ECON_WATCH_KEY, TOWN_SEA_SEEN_MAX,
};
use dfo_netrest::laws::region_clock::region_clock_ok;
use dfo_netrest::laws::town_econ::{
    town_report_of, TownReport, TOWN_ECON_KEPT_S, TOWN_SEA_REACH_PX, TOWN_SEA_TICK_S, TOWN_WATCH_CLAIM_MAX,
};
use dfo_travel::clock::turned_day_of;
use dfo_wire::relay::law::hub::read_watch_receipt;

/// `WATCH_SETTLED`: a claim answered with these lets its ticks go.
pub const WATCH_SETTLED: [&str; 2] = ["bad-watch", "towns-need-account"];

/// What the book reads of the page: the clocks, the signed-in account, the map, the die and the device's storage.
pub trait TownBookHost {
    fn now_ms(&self) -> f64;
    /// The signed-in account, or none.
    fn me(&self) -> Option<String>;
    /// Whether a town with an economy stands at a map pixel.
    fn is_town_pixel(&self, x: f64, y: f64) -> bool;
    /// The relay's clock, seconds, or none.
    fn relay_now_s(&self) -> Option<f64>;
    /// The die a failed claim's wait is jittered with.
    fn rand(&mut self) -> f64;
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: String);
}

/// A door's ask, in the order the JS makes them.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    /// `door.econ()`: the shares read.
    Econ,
    /// `door.witness(town, receipt)`.
    Witness { town: TownReport, receipt: String },
    /// `door.watch(receipts, sea)`: the ticks claimed, `sea` the indexes that vouch a dealing.
    Watch { receipts: Vec<String>, sea: Vec<usize> },
}

/// A tick the device holds.
#[derive(Clone, Debug, PartialEq)]
struct Held {
    r: String,
    s: String,
    i: f64,
    e: f64,
    sea: bool,
}

/// A tick this page has seen.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    r: String,
    s: String,
    x: f64,
    y: f64,
    i: f64,
    e: f64,
}

/// `createTownEconBook`'s state.
#[derive(Clone, Debug)]
pub struct TownBook {
    turn_ms: f64,
    shares: Vec<(u32, f64)>,
    regions: Vec<(f64, f64)>,
    read_at: f64,
    busy: bool,
    stopped: bool,
    heard: bool,
    econ_asked: bool,
    watch_list: Option<Vec<Held>>,
    watch_busy: bool,
    watch_fails: f64,
    watch_retry_at: f64,
    watch_stopped: bool,
    watch_batch: Vec<String>,
    full_at: Vec<(String, f64)>,
    due_look_at: f64,
    seen: Vec<Seen>,
    sea_spent: Vec<String>,
    reported: Option<Vec<(String, Value)>>,
    witness_stopped: bool,
    witness_out: std::collections::VecDeque<TownReport>,
    waiting: Vec<(f64, TownReport)>,
    asks: Vec<Ask>,
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}

/// Whether a property key is an array index, which a JS object orders first, ascending.
fn is_index(k: &str) -> Option<u64> {
    let n: u64 = k.parse().ok()?;
    (n < 4_294_967_295 && n.to_string() == k).then_some(n)
}

/// A JS object's own-key order: the array indexes ascending, then the other keys as they were set.
fn js_order(rows: Vec<(String, Value)>) -> Vec<(String, Value)> {
    let (mut ints, strs): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(k, _)| is_index(k).is_some());
    ints.sort_by_key(|(k, _)| is_index(k));
    ints.extend(strs);
    ints
}

/// `obj[key] = v` on an object kept in JS order.
fn js_set(rows: &mut Vec<(String, Value)>, key: &str, v: Value) {
    if let Some(r) = rows.iter_mut().find(|(k, _)| k == key) {
        r.1 = v;
    } else {
        rows.push((key.to_string(), v));
        *rows = js_order(std::mem::take(rows));
    }
}

fn number(x: f64) -> Value {
    dfo_items::js::number(x)
}

fn alive(e: f64, t: Option<f64>) -> bool {
    t.is_none_or(|t| e > t)
}

impl TownBook {
    /// `createTownEconBook({ turnMs })`: a fresh book; `turn_ms` this page's moment past midnight.
    pub fn new(turn_ms: f64) -> Self {
        TownBook {
            turn_ms,
            shares: Vec::new(),
            regions: Vec::new(),
            read_at: f64::NEG_INFINITY,
            busy: false,
            stopped: false,
            heard: false,
            econ_asked: false,
            watch_list: None,
            watch_busy: false,
            watch_fails: 0.0,
            watch_retry_at: f64::NEG_INFINITY,
            watch_stopped: false,
            watch_batch: Vec::new(),
            full_at: Vec::new(),
            due_look_at: f64::NEG_INFINITY,
            seen: Vec::new(),
            sea_spent: Vec::new(),
            reported: None,
            witness_stopped: false,
            witness_out: Default::default(),
            waiting: Vec::new(),
            asks: Vec::new(),
        }
    }

    /// The door's asks made since the last take: the step's own, then the shares' read.
    pub fn take_asks(&mut self) -> Vec<Ask> {
        let mut out = std::mem::take(&mut self.asks);
        if std::mem::take(&mut self.econ_asked) {
            out.push(Ask::Econ);
        }
        out
    }

    /// `stopped`: the towns are not this account's to read.
    pub fn stopped(&self) -> bool {
        self.stopped
    }

    /// `heard`: the shares have been answered (read, or refused for good).
    pub fn heard(&self) -> bool {
        self.heard
    }

    fn day_now(&self, h: &dyn TownBookHost) -> f64 {
        turned_day_of(h.now_ms(), self.turn_ms)
    }

    /// `refresh()`: the shares read again once their keeping has passed. Answers whether it was asked.
    pub fn refresh(&mut self, h: &dyn TownBookHost) -> bool {
        if self.stopped || self.busy || h.now_ms() - self.read_at < TOWN_ECON_KEPT_S * 1000.0 {
            return false;
        }
        self.busy = true;
        self.read_at = h.now_ms();
        self.econ_asked = true;
        true
    }

    /// The shares' read answered: `None` where the door failed (asked again at the next keeping).
    pub fn econ_answered(&mut self, r: Option<&Value>) {
        self.busy = false;
        let Some(r) = r else { return };
        let towns = r.get("data").and_then(|d| d.get("towns")).and_then(Value::as_array);
        if let (true, Some(towns)) = (truthy(r.get("ok")), towns) {
            let mut next: Vec<(u32, f64)> = Vec::new();
            for t in towns {
                let Some(t) = t.as_array() else { continue };
                let (Some(id), Some(n)) = (safe_int(t.first()), t.get(1).and_then(Value::as_f64)) else { continue };
                if n.is_finite() && n > 0.0 {
                    let id = dfo_js::to_uint32(id);
                    match next.iter_mut().find(|(k, _)| *k == id) {
                        Some(row) => row.1 = n,
                        None => next.push((id, n)),
                    }
                }
            }
            self.shares = next;
            let mut by_region: Vec<(f64, f64)> = Vec::new();
            for g in r["data"].get("regions").and_then(Value::as_array).into_iter().flatten() {
                let Some(g) = g.as_array() else { continue };
                if let (Some(reg), Some(n)) = (safe_int(g.first()), safe_int(g.get(1))) {
                    if region_clock_ok(reg) && n > 0.0 {
                        match by_region.iter_mut().find(|(k, _)| *k == reg) {
                            Some(row) => row.1 = n,
                            None => by_region.push((reg, n)),
                        }
                    }
                }
            }
            self.regions = by_region;
            self.heard = true;
        } else if r.get("error").and_then(Value::as_str).is_some_and(|e| TOWN_ECON_STOPS.contains(&e)) {
            self.stopped = true;
            self.heard = true;
            self.shares.clear();
            self.regions.clear();
        }
    }

    fn watch_held(&mut self, h: &dyn TownBookHost) -> &mut Vec<Held> {
        if self.watch_list.is_none() {
            let v: Value =
                h.get_item(TOWN_ECON_WATCH_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
            let mut list: Vec<Held> = Vec::new();
            for w in v.as_array().into_iter().flatten() {
                let (Some(r), Some(s), Some(i), Some(e)) = (
                    w.get("r").and_then(Value::as_str),
                    w.get("s").and_then(Value::as_str),
                    safe_int(w.get("i")),
                    safe_int(w.get("e")),
                ) else {
                    continue;
                };
                list.push(Held { r: r.into(), s: s.into(), i, e, sea: w.get("sea") == Some(&Value::Bool(true)) });
            }
            let cut = list.len().saturating_sub(TOWN_ECON_WATCH_HELD_MAX);
            list.drain(..cut);
            self.watch_list = Some(list);
        }
        self.watch_list.as_mut().unwrap()
    }

    fn write_watch(&mut self, h: &mut dyn TownBookHost, mut list: Vec<Held>) {
        let cut = list.len().saturating_sub(TOWN_ECON_WATCH_HELD_MAX);
        list.drain(..cut);
        let rows: Vec<Value> = list
            .iter()
            .map(|w| {
                let mut o = Map::new();
                o.insert("r".into(), json!(w.r));
                o.insert("s".into(), json!(w.s));
                o.insert("i".into(), number(w.i));
                o.insert("e".into(), number(w.e));
                if w.sea {
                    o.insert("sea".into(), json!(true));
                }
                Value::Object(o)
            })
            .collect();
        self.watch_list = Some(list);
        h.set_item(TOWN_ECON_WATCH_KEY, serde_json::to_string(&rows).unwrap());
    }

    fn mine(&mut self, h: &dyn TownBookHost) -> Vec<Held> {
        let (who, t) = (h.me(), h.relay_now_s());
        self.watch_held(h).iter().filter(|w| who.as_deref() == Some(w.s.as_str()) && alive(w.e, t)).cloned().collect()
    }

    fn due(&mut self, h: &dyn TownBookHost) -> bool {
        if self.watch_busy || self.watch_stopped || h.now_ms() < self.watch_retry_at {
            return false;
        }
        let held = self.mine(h);
        if held.is_empty() {
            return false;
        }
        let oldest = held.iter().fold(f64::INFINITY, |m, w| dfo_js::min(m, w.i)) * 1000.0;
        let now = h.relay_now_s().map_or(h.now_ms(), |t| t * 1000.0);
        held.len() as f64 >= TOWN_WATCH_CLAIM_MAX || now - oldest >= TOWN_ECON_CLAIM_EVERY_MS
    }

    fn table(&mut self, h: &dyn TownBookHost) -> &mut Vec<(String, Value)> {
        if self.reported.is_none() {
            let v: Value =
                h.get_item(TOWN_ECON_REPORTED_KEY).and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
            self.reported = Some(match v {
                Value::Object(o) => js_order(o.into_iter().collect()),
                _ => Vec::new(),
            });
        }
        self.reported.as_mut().unwrap()
    }

    fn write_table(&mut self, h: &mut dyn TownBookHost, mut t: Vec<(String, Value)>) {
        let day = |v: &Value| to_number(Some(v)) % TOWN_ECON_DONE;
        dfo_js::sort_by(&mut t, |a, b| day(&b.1) - day(&a.1));
        t.truncate(TOWN_ECON_REPORTED_MAX);
        let t = js_order(t);
        let o: Map<String, Value> = t.iter().cloned().collect();
        self.reported = Some(t);
        h.set_item(TOWN_ECON_REPORTED_KEY, serde_json::to_string(&o).unwrap());
    }

    /// The newest live tick of the signed-in account's at a pixel, held or seen.
    fn tick_at(&mut self, h: &dyn TownBookHost, x: f64, y: f64) -> Option<String> {
        let (who, t) = (h.me(), h.relay_now_s());
        let held: Vec<(String, String, f64, f64)> =
            self.watch_held(h).iter().map(|w| (w.r.clone(), w.s.clone(), w.i, w.e)).collect();
        let all = held.into_iter().chain(self.seen.iter().map(|w| (w.r.clone(), w.s.clone(), w.i, w.e)));
        let mut at: Vec<(String, f64)> = all
            .filter(|w| who.as_deref() == Some(w.1.as_str()) && alive(w.3, t))
            .filter(|w| {
                let c = read_watch_receipt(&json!(w.0));
                !c.is_null() && c["x"].as_f64() == Some(x) && c["y"].as_f64() == Some(y)
            })
            .map(|w| (w.0, w.2))
            .collect();
        dfo_js::sort_by(&mut at, |a, b| b.1 - a.1);
        at.into_iter().next().map(|w| w.0)
    }

    /// `sendWitness(t, receipt)`'s ask: the day marked before it is asked.
    fn send_witness(&mut self, h: &mut dyn TownBookHost, t: TownReport, receipt: String) {
        let day = self.day_now(h);
        let mut tab = self.table(h).clone();
        js_set(&mut tab, &dfo_js::num_str(t.map), number(day));
        self.write_table(h, tab);
        self.witness_out.push_back(t.clone());
        self.asks.push(Ask::Witness { town: t, receipt });
    }

    /// The oldest witness ask answered: `None` where the door failed (the next day asks again).
    pub fn witness_answered(&mut self, h: &mut dyn TownBookHost, r: Option<&Value>) {
        let Some(t) = self.witness_out.pop_front() else { return };
        let r = r.unwrap_or(&Value::Null);
        let ok = truthy(r.get("ok"));
        let data = r.get("data");
        let why = data.and_then(|d| d.get("why")).and_then(Value::as_str);
        let error = r.get("error").and_then(Value::as_str);
        if error.is_some_and(|e| TOWN_ECON_STOPS.contains(&e)) || (ok && why == Some("young")) {
            self.witness_stopped = true;
        }
        let flag = |k: &str| data.and_then(|d| d.get(k)) == Some(&Value::Bool(true));
        let done = ok
            && (flag("confirmed")
                || why == Some("known")
                || why == Some("struck")
                || (flag("counted") && why != Some("taken")));
        if done {
            let day = self.day_now(h);
            let mut now = self.table(h).clone();
            js_set(&mut now, &dfo_js::num_str(t.map), number(TOWN_ECON_DONE + day));
            self.write_table(h, now);
        }
    }

    /// `shareOf(mapId)`: a town's players' share as last read (0 for none), the next read asked once the keeping has
    /// passed, and now and then a claim looked at.
    pub fn share_of(&mut self, h: &mut dyn TownBookHost, map_id: &Value) -> f64 {
        self.refresh(h);
        if h.now_ms() - self.due_look_at >= TOWN_ECON_DUE_LOOK_MS {
            self.due_look_at = h.now_ms();
            if self.due(h) {
                self.claim(h, false);
            }
        }
        let n = to_number(Some(map_id));
        if map_id.is_null() || !n.is_finite() {
            return 0.0;
        }
        let id = dfo_js::to_uint32(n);
        self.shares.iter().find(|(k, _)| *k == id).map_or(0.0, |r| r.1)
    }

    /// `regionalOf(region)`: a region's prosperity as last read (0 for none).
    pub fn regional_of(&mut self, h: &dyn TownBookHost, region: &Value) -> f64 {
        self.refresh(h);
        match safe_int(Some(region)).filter(|r| region_clock_ok(*r)) {
            Some(r) => self.regions.iter().find(|(k, _)| *k == r).map_or(0.0, |x| x.1),
            None => 0.0,
        }
    }

    /// `keepWatch(r)`: the Watch's signed tick kept where it stands in a town, and a claim's worth claimed. Answers
    /// whether it was kept.
    pub fn keep_watch(&mut self, h: &mut dyn TownBookHost, r: &Value) -> bool {
        let c = read_watch_receipt(r);
        let t = h.relay_now_s();
        let me = h.me();
        if self.watch_stopped
            || c.is_null()
            || c["signed"] != Value::Bool(true)
            || c["s"].as_str() != me.as_deref()
            || me.is_none()
            || t.is_some_and(|t| c["e"].as_f64().unwrap_or(f64::NAN) <= t)
        {
            return false;
        }
        let rs = r.as_str().unwrap_or_default().to_string();
        let n = |k: &str| c[k].as_f64().unwrap_or(f64::NAN);
        let (s, x, y, i, e) = (c["s"].as_str().unwrap().to_string(), n("x"), n("y"), n("i"), n("e"));
        if !self.seen.iter().any(|w| w.r == rs) {
            self.seen.push(Seen { r: rs.clone(), s: s.clone(), x, y, i, e });
        }
        let cut = self.seen.len().saturating_sub(TOWN_SEA_SEEN_MAX);
        self.seen.drain(..cut);
        let mut k = 0;
        while k < self.waiting.len() {
            if self.waiting[k].1.px == x && self.waiting[k].1.py == y {
                let (_, town) = self.waiting.remove(k);
                if !self.witness_stopped {
                    self.send_witness(h, town, rs.clone());
                }
            } else {
                k += 1;
            }
        }
        if !h.is_town_pixel(x, y) {
            return false;
        }
        let key = format!("{},{}", dfo_js::num_str(x), dfo_js::num_str(y));
        let day = self.day_now(h);
        if self.full_at.iter().any(|(k, d)| *k == key && *d == day) {
            return false;
        }
        let mut list: Vec<Held> = self.watch_held(h).iter().filter(|w| alive(w.e, t)).cloned().collect();
        if list.iter().any(|w| w.r == rs) {
            return false;
        }
        list.push(Held { r: rs, s, i, e, sea: false });
        self.write_watch(h, list);
        if self.due(h) {
            self.claim(h, false);
        }
        true
    }

    /// `watchHeldCount()`: the ticks this device holds for the signed-in account.
    pub fn watch_held_count(&mut self, h: &dyn TownBookHost) -> usize {
        self.mine(h).len()
    }

    /// `seaDeal(px, py)`: a captain's dealing at the port at map pixel (px, py), vouched by the newest unspent tick of
    /// the account's near it, and a claim's worth claimed. Answers whether a tick vouched it.
    pub fn sea_deal(&mut self, h: &mut dyn TownBookHost, px: f64, py: f64) -> bool {
        let safe = |v: f64| v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_991.0;
        if self.watch_stopped || !safe(px) || !safe(py) {
            return false;
        }
        let who = h.me();
        let t = h.relay_now_s().unwrap_or_else(|| (h.now_ms() / 1000.0).floor());
        let mut list: Vec<Held> = self.watch_held(h).iter().filter(|w| alive(w.e, Some(t))).cloned().collect();
        let near = |r: &str, s: &str, i: f64, e: f64| {
            if who.as_deref() != Some(s)
                || !alive(e, Some(t))
                || t - i > TOWN_SEA_TICK_S
                || self.sea_spent.iter().any(|x| x == r)
                || list.iter().any(|h| h.r == r && h.sea)
            {
                return false;
            }
            let c = read_watch_receipt(&json!(r));
            let d = |k: &str, p: f64| (c[k].as_f64().unwrap_or(f64::NAN) - p).abs() <= TOWN_SEA_REACH_PX;
            !c.is_null() && d("x", px) && d("y", py)
        };
        let mut picks: Vec<Held> = list
            .iter()
            .filter(|w| !w.sea)
            .cloned()
            .chain(self.seen.iter().map(|w| Held { r: w.r.clone(), s: w.s.clone(), i: w.i, e: w.e, sea: false }))
            .filter(|w| near(&w.r, &w.s, w.i, w.e))
            .collect();
        dfo_js::sort_by(&mut picks, |a, b| b.i - a.i);
        let Some(pick) = picks.into_iter().next() else { return false };
        self.sea_spent.push(pick.r.clone());
        match list.iter_mut().find(|w| w.r == pick.r) {
            Some(held) => held.sea = true,
            None => list.push(Held { sea: true, ..pick }),
        }
        self.write_watch(h, list);
        if self.due(h) {
            self.claim(h, false);
        }
        true
    }

    /// `claim({ force })`: the account's kept ticks claimed, TOWN_WATCH_CLAIM_MAX at a time, once due (`force` now).
    /// Answers whether the door was asked; its answer comes back through [`TownBook::watch_answered`].
    pub fn claim(&mut self, h: &mut dyn TownBookHost, force: bool) -> bool {
        if self.watch_busy || self.watch_stopped || (!force && !self.due(h)) {
            return false;
        }
        let batch: Vec<Held> = self.mine(h).into_iter().take(TOWN_WATCH_CLAIM_MAX as usize).collect();
        if batch.is_empty() {
            return false;
        }
        self.watch_busy = true;
        let sea = batch.iter().enumerate().filter(|(_, w)| w.sea).map(|(k, _)| k).collect();
        self.watch_batch = batch.iter().map(|w| w.r.clone()).collect();
        self.asks.push(Ask::Watch { receipts: self.watch_batch.clone(), sea });
        true
    }

    /// The claim answered (`None` where the door failed: the ticks are kept and the next claim waits the longer).
    /// Answers the service's `data`, or none.
    pub fn watch_answered(&mut self, h: &mut dyn TownBookHost, r: Option<&Value>) -> Option<Value> {
        let offline = json!({ "ok": false, "error": "offline" });
        let r = r.unwrap_or(&offline);
        self.watch_busy = false;
        let ok = truthy(r.get("ok"));
        let error = r.get("error").and_then(Value::as_str);
        if ok || error.is_some_and(|e| WATCH_SETTLED.contains(&e)) {
            let gone = std::mem::take(&mut self.watch_batch);
            let left: Vec<Held> = self.watch_held(h).iter().filter(|w| !gone.contains(&w.r)).cloned().collect();
            self.write_watch(h, left);
            self.watch_fails = 0.0;
            self.watch_retry_at = f64::NEG_INFINITY;
            let young = r.get("data").and_then(|d| d.get("why")).and_then(|w| w.get("young"));
            if (ok && truthy(young)) || error == Some("towns-need-account") {
                self.watch_stopped = true;
            }
            if let (true, Some(full)) = (ok, r.get("data").and_then(|d| d.get("full")).and_then(Value::as_array)) {
                let day = self.day_now(h);
                for k in full.iter().filter_map(Value::as_str).filter(|k| full_key_ok(k)) {
                    match self.full_at.iter_mut().find(|(x, _)| x == k) {
                        Some(row) => row.1 = day,
                        None => self.full_at.push((k.to_string(), day)),
                    }
                }
            }
        } else if error.is_some_and(|e| TOWN_ECON_STOPS.contains(&e)) {
            self.watch_stopped = true;
        } else {
            self.watch_fails += 1.0;
            let wait = dfo_js::min(TOWN_ECON_CLAIM_EVERY_MS, TOWN_ECON_RETRY_MS * 2f64.powf(self.watch_fails - 1.0));
            // src/net/backoff.js jittered
            let jittered = dfo_js::max(0.0, dfo_js::round(wait * (0.5 + h.rand())));
            self.watch_retry_at = h.now_ms() + jittered;
        }
        if ok {
            r.get("data").cloned()
        } else {
            None
        }
    }

    /// `witness(town)`: the town walked into reported once a day with the account's newest tick at its pixel; with none
    /// yet it waits for one ([`TownBook::keep_watch`]). Answers whether a report was asked.
    pub fn witness(&mut self, h: &mut dyn TownBookHost, town: &Value) -> bool {
        let Some(t) = town_report_of(town) else { return false };
        if self.witness_stopped {
            return false;
        }
        let day = self.day_now(h);
        let key = dfo_js::num_str(t.map);
        let at = self.table(h).iter().find(|(k, _)| *k == key).map(|r| r.1.clone());
        if let Some(at) = at {
            if at.as_f64() == Some(day) || to_number(Some(&at)) >= TOWN_ECON_DONE {
                return false;
            }
        }
        let Some(receipt) = self.tick_at(h, t.px, t.py) else {
            match self.waiting.iter_mut().find(|(m, _)| *m == t.map) {
                Some(row) => row.1 = t,
                None => self.waiting.push((t.map, t)),
            }
            if self.waiting.len() > 8 {
                self.waiting.remove(0);
            }
            return false;
        };
        self.waiting.retain(|(m, _)| *m != t.map);
        self.send_witness(h, t, receipt);
        true
    }
}

/// `/^-?\d{1,4},-?\d{1,4}$/`: a pixel's key, past the Bay too.
fn full_key_ok(k: &str) -> bool {
    let part = |p: &str| {
        let d = p.strip_prefix('-').unwrap_or(p);
        (1..=4).contains(&d.len()) && d.bytes().all(|b| b.is_ascii_digit())
    };
    k.split_once(',').is_some_and(|(a, b)| part(a) && part(b))
}
