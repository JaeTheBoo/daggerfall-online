//! The Battle Pass as this page plays it (`src/systems/pass/passClient.js`): the account's season as the service last
//! said it, and the finds a kill and a deed ask for. The service decides; the page asks by source, one ask after
//! another, never dropped: a find the service could not be reached for is asked again with its own id, and kept on the
//! device until answered, so a page closed meanwhile asks it again at its next bind.
//!
//! The JS's queue is a promise chain; here each ask runs to its end in turn, and the host's [`PassDoors::wait`] is the
//! pause between retries.

use std::collections::HashSet;

use serde_json::{json, Map, Value};

use super::{is_pass_source, pass_challenge_of, PASS_CONSTRUCT_MOBILES, PASS_DAY_AURUM, PASS_FINDS_FROM_MS};
use crate::festival::rest::{utc_day, AskRest};
use crate::festival::{act_find_family, foe_find_source, never_pays};
use crate::lockpick::item::number;

/// A find the service could not be reached for is asked again this long after, doubling to the most (ms).
pub const PASS_FIND_RETRY_MS: f64 = 4000.0;
pub const PASS_FIND_RETRY_MAX_MS: f64 = 60_000.0;
/// Where the finds asked and not yet answered are kept on the device, by account, and for how long.
pub const PASS_FINDS_STORE: &str = "dagger:passFinds";
pub const PASS_FIND_KEEP_MS: f64 = 86_400_000.0;

/// What the host is told: a challenge paid, or the day's Aurum found.
#[derive(Clone, Debug, PartialEq)]
pub enum PassEvent {
    Challenge { key: String, aurum: f64 },
    Full,
}

/// The host's doors and the service's (`bindPass`'s `doors` and `api`).
pub trait PassDoors {
    fn online(&self) -> bool;
    /// The shared clock, ms.
    fn now_ms(&self) -> f64;
    /// The account the service's door asks for (`api.me()`).
    fn me(&self) -> Option<String>;
    /// A guest's session (`api.guest()`).
    fn guest(&self) -> bool;
    /// One ask: `mine`, or `find(source, rid)`. `None`: it threw.
    fn call(&mut self, method: &str, args: Vec<Value>) -> Option<Value>;
    fn on_event(&mut self, e: PassEvent);
    /// The pause before a find is asked again.
    fn wait(&mut self, ms: f64);
    /// A find's own id: sixteen hex.
    fn rid(&mut self) -> String;
    /// The device's store; `None` where there is none.
    fn storage_get(&self, key: &str) -> Option<String>;
    fn storage_set(&mut self, key: &str, value: String);
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0)
}
fn ok(r: Option<&Value>) -> bool {
    r.and_then(|r| r.get("ok")).is_some_and(|v| {
        !matches!(v, Value::Null | Value::Bool(false)) && v.as_f64() != Some(0.0) && v.as_str() != Some("")
    })
}
/// No answer from the service: asked again. Any other word is the service's.
fn unreached(r: Option<&Value>) -> bool {
    let Some(r) = r else { return false };
    let e = r.get("error").and_then(Value::as_str);
    e == Some("offline") || e == Some("server") || r.get("status").and_then(Value::as_f64).unwrap_or(0.0) >= 500.0
}
/// `x?.at >= since`, as JS compares.
fn kept_since(x: &Value, since: f64) -> bool {
    match x.as_object().and_then(|o| o.get("at")) {
        None => false,
        Some(at) => number(Some(at)) >= since,
    }
}
/// `passFoeSource(e)`: a construct of the season's, else the festival's own reading of a body.
pub fn pass_foe_source(e: &Value) -> Option<&'static str> {
    let construct = e.get("passConstruct") == Some(&Value::Bool(true))
        || e.get("mobileType").and_then(Value::as_f64).is_some_and(|m| PASS_CONSTRUCT_MOBILES.contains(&m));
    if construct {
        Some("construct")
    } else {
        foe_find_source(e)
    }
}

/// The pass's client over its doors, bound or not.
pub struct PassClient<D: PassDoors> {
    pub doors: D,
    bound: bool,
    state: Option<Value>,
    state_of: Option<String>,
    full_said: String,
    version: u64,
    rest: AskRest,
    resumed: HashSet<String>,
    asked: HashSet<u64>,
}

impl<D: PassDoors> PassClient<D> {
    pub fn new(doors: D) -> Self {
        PassClient {
            doors,
            bound: false,
            state: None,
            state_of: None,
            full_said: String::new(),
            version: 0,
            rest: AskRest::default(),
            resumed: HashSet::new(),
            asked: HashSet::new(),
        }
    }

    fn now(&self) -> f64 {
        self.doors.now_ms()
    }
    /// The account asking: the service door's.
    pub fn account(&self) -> Option<String> {
        if self.bound {
            self.doors.me()
        } else {
            None
        }
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    fn today(&self) -> f64 {
        utc_day((self.now() / 1000.0).floor())
    }

    /// `bindPass(doors)`: the season read, and the finds this device kept asked again.
    pub fn bind(&mut self) {
        self.bound = true;
        self.rest.reset();
        self.resumed.clear();
        self.refresh();
        self.resume_finds();
    }
    /// `bindPass(null)`.
    pub fn unbind(&mut self) {
        self.bound = false;
        self.rest.reset();
        self.resumed.clear();
    }

    /// `passState()`: as last heard, this account's alone.
    pub fn state(&self) -> Option<&Value> {
        match (&self.state_of, self.account()) {
            (Some(a), Some(b)) if *a == b => self.state.as_ref(),
            _ => None,
        }
    }
    fn resting(&self) -> bool {
        self.rest.resting(self.now(), self.account().as_deref())
    }
    /// `passLive()`: bound and online, a registered account, the finds begun, no refusal standing it back.
    pub fn live(&self) -> bool {
        if !self.bound || !self.doors.online() || self.account().is_none() || self.doors.guest() {
            return false;
        }
        self.now() >= PASS_FINDS_FROM_MS && !self.resting()
    }

    fn kept_finds(&self) -> Map<String, Value> {
        let raw = self.doors.storage_get(PASS_FINDS_STORE).unwrap_or_else(|| "{}".into());
        match serde_json::from_str::<Value>(&raw) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        }
    }
    /// One account's kept finds changed by `f`, every account's older than a day dropped.
    fn keep_finds(&mut self, who: &str, f: impl FnOnce(Vec<Value>) -> Vec<Value>) {
        let mut all = self.kept_finds();
        let since = self.now() - PASS_FIND_KEEP_MS;
        for v in all.values_mut() {
            let l: Vec<Value> =
                v.as_array().map_or_else(Vec::new, |l| l.iter().filter(|x| kept_since(x, since)).cloned().collect());
            *v = Value::Array(l);
        }
        let mine = all.get(who).and_then(Value::as_array).cloned().unwrap_or_default();
        let next = f(mine);
        if next.is_empty() {
            all.shift_remove(who);
        } else {
            all.insert(who.into(), Value::Array(next));
        }
        self.doors.storage_set(PASS_FINDS_STORE, Value::Object(all).to_string());
    }
    fn resume_finds(&mut self) {
        let Some(who) = self.account() else { return };
        if self.resumed.contains(&who) {
            return;
        }
        self.resumed.insert(who.clone());
        let since = self.now() - PASS_FIND_KEEP_MS;
        let list = self.kept_finds().get(&who).and_then(Value::as_array).cloned().unwrap_or_default();
        for x in list {
            let source = x.get("source").and_then(Value::as_str).filter(|s| is_pass_source(s));
            let rid = x.get("rid").and_then(Value::as_str);
            if let (true, Some(s), Some(r)) = (kept_since(&x, since), source, rid) {
                self.ask_find(s, r, &who);
            }
        }
    }

    /// The pass's answer taken in: a find's (`told`) keeps only its `today`, says its challenges paid and the day's
    /// bound once a day; a read's is the card.
    fn learn(&mut self, d: Option<&Value>, told: bool) {
        let Some(d) = d.filter(|d| d.is_object()) else { return };
        let today = self.today();
        let of_today = safe_int(d.get("day")).is_none_or(|x| x == today);
        self.state = Some(if told {
            let mut m = self.state().and_then(Value::as_object).cloned().unwrap_or_default();
            if of_today && safe_int(d.get("today")).is_some() {
                m.insert("today".into(), d["today"].clone());
            }
            Value::Object(m)
        } else {
            d.clone()
        });
        self.state_of = self.account();
        if told {
            if let Some(done) = d.get("done").and_then(Value::as_array) {
                for key in done {
                    if let Some(c) = key.as_str().and_then(pass_challenge_of) {
                        self.doors.on_event(PassEvent::Challenge { key: c.key.into(), aurum: c.aurum });
                    }
                }
            }
            if of_today && safe_int(d.get("today")).is_some_and(|t| t >= PASS_DAY_AURUM) {
                let who = self.account().unwrap_or_else(|| "null".into());
                let k = format!("{who}:{}", dfo_travel::js::num_str(today));
                if self.full_said != k {
                    self.full_said = k;
                    self.doors.on_event(PassEvent::Full);
                }
            }
        }
        self.version += 1;
    }

    fn read_pass(&mut self) -> bool {
        if !self.bound || self.account().is_none() || self.doors.guest() {
            return false;
        }
        let r = self.doors.call("mine", vec![]);
        if !ok(r.as_ref()) {
            return false;
        }
        let data = r.as_ref().and_then(|r| r.get("data"));
        self.learn(data, false);
        let (now, who) = (self.now(), self.account());
        self.rest.heard(now, who.as_deref(), data.and_then(|d| d.get("open")));
        true
    }
    /// `refreshPass()`: the account's season read. Answers whether it was heard.
    pub fn refresh(&mut self) -> bool {
        self.read_pass()
    }

    /// `askPassFind(source)`: a find with its own id, kept on the device until answered. Answers the Aurum gained.
    pub fn ask_pass_find(&mut self, source: &str) -> f64 {
        match self.queue_find(source) {
            Some((rid, who)) => self.ask_find(source, &rid, &who),
            None => 0.0,
        }
    }
    /// `askPassFind`'s part before its queue: the find given its id and kept, if it may be asked now.
    fn queue_find(&mut self, source: &str) -> Option<(String, String)> {
        if !is_pass_source(source) || !self.live() {
            return None;
        }
        let who = self.account()?;
        self.resume_finds();
        let rid = self.doors.rid();
        let at = self.now();
        let entry = json!({"rid": rid, "source": source, "at": at});
        self.keep_finds(&who, |mut l| {
            l.push(entry);
            l
        });
        Some((rid, who))
    }

    fn settle(&mut self, who: &str, rid: &str, n: f64) -> f64 {
        self.keep_finds(who, |l| l.into_iter().filter(|x| x.get("rid").and_then(Value::as_str) != Some(rid)).collect());
        n
    }
    fn held(&mut self, who: &str, rid: &str) -> f64 {
        if self.account().as_deref() == Some(who) && self.resting() {
            self.settle(who, rid, 0.0)
        } else {
            0.0
        }
    }
    fn mine(&self, who: &str) -> bool {
        self.live() && self.account().as_deref() == Some(who)
    }
    fn open_of(&self) -> Option<Value> {
        self.state().and_then(|s| s.get("open")).cloned()
    }

    /// A find asked for `who`, the account whose deed it was, never paid to another signed in meanwhile.
    fn ask_find(&mut self, source: &str, rid: &str, who: &str) -> f64 {
        if !self.mine(who) {
            return self.held(who, rid);
        }
        let due = self.rest.due(self.open_of().as_ref());
        if (due || self.state().is_none()) && !self.read_pass() && due {
            let (now, a) = (self.now(), self.account());
            self.rest.unheard(now, a.as_deref());
            return 0.0;
        }
        if self.open_of() == Some(Value::Bool(false)) {
            return self.settle(who, rid, 0.0);
        }
        let mut i = 0;
        loop {
            let r = self.doors.call("find", vec![json!(source), json!(rid)]);
            if ok(r.as_ref()) {
                let data = r.as_ref().and_then(|r| r.get("data")).cloned();
                self.learn(data.as_ref(), true);
                let d = data.as_ref();
                let repeat =
                    d.and_then(|d| d.get("repeat")).is_some_and(|v| !matches!(v, Value::Null | Value::Bool(false)));
                let today_told = safe_int(d.and_then(|d| d.get("today"))).is_some()
                    && d.and_then(|d| d.get("day")).and_then(Value::as_f64) == Some(self.today());
                if repeat && !today_told {
                    self.read_pass();
                }
                let gained = safe_int(d.and_then(|d| d.get("gained"))).unwrap_or(0.0);
                return self.settle(who, rid, gained);
            }
            if !unreached(r.as_ref()) {
                let (now, a) = (self.now(), self.account());
                self.rest.refused(now, a.as_deref(), r.as_ref().and_then(|r| r.get("error")));
                return self.settle(who, rid, 0.0);
            }
            self.doors.wait(PASS_FIND_RETRY_MAX_MS.min(PASS_FIND_RETRY_MS * 2f64.powi(i)));
            i += 1;
            if !self.mine(who) {
                return self.held(who, rid);
            }
        }
    }

    /// A quest of mine done.
    pub fn quest_ended(&mut self, success: bool) {
        if success {
            self.ask_pass_find("quest");
        }
    }
    /// A bounty of mine paid.
    pub fn bounty_paid(&mut self) -> f64 {
        self.ask_pass_find("bounty")
    }
    /// A kill my blow made (`id` the body's identity): one find by the foe's source, once a body.
    pub fn player_kill(&mut self, id: u64, entity: &Value) {
        if !entity.is_object() || never_pays(entity) || self.asked.contains(&id) {
            return;
        }
        let Some(source) = pass_foe_source(entity) else { return };
        self.asked.insert(id);
        self.ask_pass_find(source);
    }
    /// The acts one turn says: one deed, one find a family. The JS queues every find of the turn before the first is
    /// asked, so each is given its id while the pass is still live.
    pub fn hear_acts(&mut self, kinds: &[&str]) {
        let mut turn: Vec<&str> = Vec::new();
        let mut queued = Vec::new();
        for k in kinds {
            let Some(g) = act_find_family(k) else { continue };
            if turn.contains(&g) {
                continue;
            }
            turn.push(g);
            queued.extend(self.queue_find(g).map(|q| (g, q)));
        }
        for (g, (rid, who)) in queued {
            self.ask_find(g, &rid, &who);
        }
    }
}
