//! The hunt's book (`src/net/huntBook.js` `createHuntBook`): the character's hunt as the account service keeps it, and
//! every paid bounty reported kept until the service answers it, each account and character its own, kept across a
//! reload (the host stores [`HuntBook::stored`] under [`HUNT_KEPT_KEY`]), asked again on the pump's beat.
//!
//! A pure machine: every call takes the wall clock (ms), and what it wants asked comes back as [`HuntAsk`]s; the
//! service's answer to each is handed to [`HuntBook::answer`] in the order the asks were sent (dfo-net's
//! `account_hunt_clear` and `account_hunt_state` carry them).

use std::collections::VecDeque;

use serde_json::{json, Map, Value};

use super::law::hunt_clear_of;
use crate::bounty::js::{safe_int, truthy};

pub const HUNT_KEPT_KEY: &str = "hunt1.kept";
pub const HUNT_KEPT_MAX: usize = 32;
pub const HUNT_PUMP_MS: f64 = 20_000.0;
pub const HUNT_STATE_MS: f64 = 600_000.0;
pub const HUNT_CLOSED_MS: f64 = 300_000.0;
/// The answers a kept report waits through, asked again later.
pub const HUNT_KEEP: [&str; 13] = [
    "offline",
    "server",
    "rate",
    "maintenance",
    "busy",
    "hunt-rate",
    "progress-play",
    "progress-seat",
    "trade-held",
    "auth",
    "not-found",
    "frozen",
    "no-session",
];

/// What the book asks the service: `POST /v1/hunt/state { character }` or `POST /v1/hunt/clear { character, id, region? }`.
#[derive(Debug, Clone, PartialEq)]
pub enum HuntAsk {
    State { character: String },
    Clear { character: String, id: String, region: Option<i64> },
}

impl HuntAsk {
    /// The request's body, as src/net/accountClient.js `accountHunt` posts it.
    pub fn body(&self) -> Value {
        match self {
            HuntAsk::State { character } => json!({ "character": character }),
            HuntAsk::Clear { character, id, region } => {
                let mut m = Map::new();
                m.insert("character".into(), character.clone().into());
                m.insert("id".into(), id.clone().into());
                if let Some(r) = region {
                    m.insert("region".into(), (*r).into());
                }
                Value::Object(m)
            }
        }
    }
}

/// The service's word on the character's hunt.
#[derive(Debug, Clone, PartialEq)]
pub struct HuntState {
    pub clears: i64,
    pub marks: Value,
    pub mark_done: bool,
    pub regions: Value,
    pub account: Value,
}

impl HuntState {
    pub fn to_json(&self) -> Value {
        json!({ "clears": self.clears, "marks": self.marks, "markDone": self.mark_done, "regions": self.regions, "account": self.account })
    }
}

/// The hunt's book.
#[derive(Debug, Clone)]
pub struct HuntBook {
    state: Option<HuntState>,
    state_at: f64,
    closed: bool,
    asking: bool,
    pumping: bool,
    pump_at: f64,
    /// The kept reports by `account:character` (the storage's JSON object).
    table: Map<String, Value>,
    account: Option<String>,
    character: Option<String>,
    /// The pump's reports still to ask, the snapshot it started from.
    queue: VecDeque<Value>,
    /// The asks sent and not yet answered, in order.
    pending: VecDeque<HuntAsk>,
}

fn null_of(v: Option<&Value>) -> bool {
    matches!(v, None | Some(Value::Null))
}

impl HuntBook {
    /// A book over what the device kept (`stored` the text under [`HUNT_KEPT_KEY`]), for `account` and `character`.
    pub fn new(stored: Option<&str>, account: Option<String>, character: Option<String>) -> Self {
        let table = stored
            .and_then(|t| serde_json::from_str::<Value>(t).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        HuntBook {
            state: None,
            state_at: f64::NEG_INFINITY,
            closed: false,
            asking: false,
            pumping: false,
            pump_at: f64::NEG_INFINITY,
            table,
            account,
            character,
            queue: VecDeque::new(),
            pending: VecDeque::new(),
        }
    }

    /// Who is playing now (the door's account, the character): the slot the kept reports are read under.
    pub fn set_who(&mut self, account: Option<String>, character: Option<String>) {
        self.account = account;
        self.character = character;
    }

    pub fn state(&self) -> Option<&HuntState> {
        self.state.as_ref()
    }
    /// Whether the service said this account keeps no hunter's rank (a guest's).
    pub fn closed(&self) -> bool {
        self.closed
    }
    /// The text the device keeps under [`HUNT_KEPT_KEY`].
    pub fn stored(&self) -> String {
        Value::Object(self.table.clone()).to_string()
    }
    /// The kept table itself.
    pub fn table(&self) -> &Map<String, Value> {
        &self.table
    }

    fn slot(&self) -> String {
        format!("{}:{}", self.account.as_deref().unwrap_or(""), self.character.as_deref().unwrap_or(""))
    }
    fn character(&self) -> Option<&str> {
        self.character.as_deref().filter(|c| !c.is_empty())
    }
    fn valid(k: &Value) -> bool {
        truthy(Some(k))
            && k.get("id").is_some_and(Value::is_string)
            && (null_of(k.get("region")) || safe_int(k.get("region")).is_some())
    }
    fn kept_of(&self, now: f64) -> Vec<Value> {
        self.table
            .get(&self.slot())
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter(|k| {
                        Self::valid(k) && matches!(hunt_clear_of(&k["id"], now), super::law::HuntClear::Clear { .. })
                    })
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }
    fn today(now: f64) -> i64 {
        ((now / 1000.0).floor() / 86400.0).floor() as i64
    }
    fn waits_day(k: &Value, now: f64) -> bool {
        safe_int(k.get("full")).is_some_and(|f| f >= Self::today(now))
    }
    fn set_kept(&mut self, list: Vec<Value>) {
        let slot = self.slot();
        if list.is_empty() {
            self.table.shift_remove(&slot);
        } else {
            let skip = list.len().saturating_sub(HUNT_KEPT_MAX);
            self.table.insert(slot, Value::Array(list.into_iter().skip(skip).collect()));
        }
    }
    fn adopt(&mut self, data: Option<&Value>, now: f64) {
        let Some(d) = data.filter(|d| d.is_object()) else { return };
        let Some(clears) = safe_int(d.get("clears")) else { return };
        let or = |k: &str, dflt: Value| d.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(dflt);
        self.state = Some(HuntState {
            clears,
            marks: or("marks", 0.into()),
            mark_done: d.get("markDone") == Some(&Value::Bool(true)),
            regions: or("regions", json!({})),
            account: or("account", Value::Null),
        });
        self.state_at = now;
    }

    fn send(&mut self, ask: HuntAsk) -> HuntAsk {
        self.pending.push_back(ask.clone());
        ask
    }

    /// `report(id, region)`: a paid bounty reported, kept first; `None` where it is not kept (a guest's, a stale
    /// one, no character), else the asks the pump sends.
    pub fn report(&mut self, id: &str, region: Option<i64>, now: f64) -> Option<Vec<HuntAsk>> {
        if self.closed
            || self.character().is_none()
            || !matches!(hunt_clear_of(&Value::from(id), now), super::law::HuntClear::Clear { .. })
        {
            return None;
        }
        let mut list: Vec<Value> = self.kept_of(now).into_iter().filter(|k| k["id"] != id).collect();
        let full = list.iter().find(|k| Self::waits_day(k, now)).and_then(|k| k.get("full").cloned());
        let mut row = Map::new();
        row.insert("id".into(), id.into());
        if let Some(r) = region {
            row.insert("region".into(), r.into());
        }
        if let Some(f) = full {
            row.insert("full".into(), f);
        }
        list.push(Value::Object(row));
        self.set_kept(list);
        Some(self.pump(now).into_iter().collect())
    }

    /// The kept reports' ids.
    pub fn kept(&self, now: f64) -> Vec<String> {
        self.kept_of(now).iter().filter_map(|k| k["id"].as_str().map(String::from)).collect()
    }

    /// The kept reports waiting for the account's next UTC day.
    pub fn waiting_day(&self, now: f64) -> usize {
        self.kept_of(now).iter().filter(|k| Self::waits_day(k, now)).count()
    }

    /// `pump()`: the kept reports asked one at a time; the first ask, or `None`.
    pub fn pump(&mut self, now: f64) -> Option<HuntAsk> {
        if self.pumping || self.character().is_none() {
            return None;
        }
        self.pumping = true;
        self.pump_at = now;
        self.queue = self.kept_of(now).into_iter().filter(|k| !Self::waits_day(k, now)).collect();
        self.next_clear()
    }

    fn next_clear(&mut self) -> Option<HuntAsk> {
        let Some(k) = self.queue.pop_front() else {
            self.pumping = false;
            return None;
        };
        let character = self.character.clone().unwrap_or_default();
        let id = k["id"].as_str().unwrap_or("").to_string();
        Some(self.send(HuntAsk::Clear { character, id, region: safe_int(k.get("region")) }))
    }

    /// `refresh()`: the service's word on the hunt asked again; the ask, or `None` while one is out.
    pub fn refresh(&mut self) -> Option<HuntAsk> {
        if self.asking {
            return None;
        }
        let character = self.character()?.to_string();
        self.asking = true;
        Some(self.send(HuntAsk::State { character }))
    }

    /// `tick()`: the pump's beat - the kept reports asked again, the state read again when stale.
    pub fn tick(&mut self, now: f64) -> Vec<HuntAsk> {
        let mut out = Vec::new();
        if !self.pumping
            && now - self.pump_at >= HUNT_PUMP_MS
            && self.kept_of(now).iter().any(|k| !Self::waits_day(k, now))
        {
            out.extend(self.pump(now));
        }
        if !self.asking && now - self.state_at >= if self.closed { HUNT_CLOSED_MS } else { HUNT_STATE_MS } {
            out.extend(self.refresh());
        }
        out
    }

    /// The asks sent and not yet answered, oldest first.
    pub fn pending(&self) -> impl Iterator<Item = &HuntAsk> {
        self.pending.iter()
    }

    /// The service's answer (`{ ok, data, error }`) to `ask`, one of the asks out; the next ask it leads to, if any.
    /// Each answer names its ask: a state and a clear may be out together and answered in either order.
    pub fn answer(&mut self, ask: &HuntAsk, r: &Value, now: f64) -> Option<HuntAsk> {
        let at = self.pending.iter().position(|p| p == ask)?;
        let ask = self.pending.remove(at)?;
        let ok = r.get("ok") == Some(&Value::Bool(true));
        let error = r.get("error").and_then(Value::as_str);
        match ask {
            HuntAsk::State { .. } => {
                if ok {
                    self.adopt(r.get("data"), now);
                    self.closed = false;
                }
                if error == Some("hunt-need-account") {
                    self.closed = true;
                    self.state = None;
                }
                self.state_at = now;
                self.asking = false;
                None
            }
            HuntAsk::Clear { id, .. } => {
                if !ok && error.is_some_and(|e| HUNT_KEEP.contains(&e)) {
                    self.queue.clear();
                    self.pumping = false;
                    return None;
                }
                if error == Some("hunt-need-account") {
                    self.closed = true;
                }
                let data = r.get("data");
                if ok && data.and_then(|d| d.get("why")).and_then(Value::as_str) == Some("day-full") {
                    let full = safe_int(data.and_then(|d| d.get("account")).and_then(|a| a.get("day")))
                        .unwrap_or(Self::today(now));
                    let list = self
                        .kept_of(now)
                        .into_iter()
                        .map(|mut x| {
                            if let Some(o) = x.as_object_mut() {
                                o.insert("full".into(), full.into());
                            }
                            x
                        })
                        .collect();
                    self.set_kept(list);
                    self.adopt(data, now);
                    self.queue.clear();
                    self.pumping = false;
                    return None;
                }
                let list = self.kept_of(now).into_iter().filter(|x| x["id"] != id.as_str()).collect();
                self.set_kept(list);
                if ok {
                    self.adopt(data, now);
                }
                self.next_clear()
            }
        }
    }
}
