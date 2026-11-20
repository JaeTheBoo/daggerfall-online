//! The market book's rules (`src/net/marketBook.js`) and the arrivals' sweep (`src/net/marketArrivals.js`), without
//! I/O. The book asks the account service (the routes are `dfo_net`'s) and keeps what the answers say; these are the
//! pieces of it that decide what the client shows and asks: how an answer is read, the read cache's keys and order,
//! the acts kept across a lost answer, the request ids, and when the sweep for arrived pieces runs next.

use std::collections::VecDeque;

use serde_json::{json, Map, Value};

use crate::js::{max as js_max, min as js_min, round, safe_int};

/// The storage key the kept acts live under.
pub const MARKET_KEPT_KEY: &str = "prof5.kept";
/// A read stands this long (ms).
pub const MARKET_CACHE_MS: f64 = 60_000.0;
/// How many reads the cache keeps.
pub const MARKET_CACHE_KEPT: usize = 256;
/// One ask's tries.
pub const MARKET_TRIES: u32 = 3;
/// The waits between tries (ms), before their jitter.
pub const MARKET_RETRY_MS: [f64; 2] = [400.0, 1500.0];
/// How long a press's request id is kept for the same press asked again (ms).
pub const MARKET_ID_MS: f64 = 10.0 * 60_000.0;
/// A shut market is asked again this often (ms).
pub const MARKET_CLOSED_RECHECK_MS: f64 = 300_000.0;
/// What the Market tab says while a kept act waits for its answer.
pub const MARKET_KEPT_TEXT: &str = "The counting-house has your order and will settle it when it answers.";
/// A piece another act of the counting-house holds.
pub const PIECE_KEPT_ERROR: &str = "piece-kept";

/// The answers an act is asked again after.
pub const RETRY: [&str; 3] = ["offline", "server", "rate"];
/// The answers that say nothing about the act's row: kept, and asked again once there is a session.
pub const WAIT: [&str; 2] = ["no-session", "auth"];
/// The answers that say the market is not this account's now.
pub const SHUT: [&str; 2] = ["market-closed", "prof-need-account"];
/// The answers that say the view a press was made from has moved: the cache is let go.
pub const MARKET_MOVED: [&str; 7] = [
    "market-gone",
    "market-short",
    "market-price-moved",
    "auction-low",
    "auction-leading",
    "auction-bid-standing",
    "auction-moved",
];
/// The answers that say a piece taken out of the save is elsewhere on the service: never put back.
pub const PIECE_GONE: [&str; 3] = ["market-listed", "market-uncollected", "market-standing"];

fn error_of(r: &Value) -> Option<&str> {
    r.get("error").and_then(Value::as_str)
}

/// `kept`: an answer the book keeps its act for and asks again.
pub fn is_kept(r: &Value) -> bool {
    error_of(r).is_some_and(|e| RETRY.contains(&e) || WAIT.contains(&e))
}

/// `src/net/backoff.js` ASK_AGAIN_NOW: the answers one ask tries again at once (after its short wait).
pub const ASK_AGAIN_NOW: [&str; 2] = ["offline", "server"];

/// `ask`'s rule: whether a try's answer is asked again (up to MARKET_TRIES).
pub fn ask_again(r: &Value) -> bool {
    !r.get("ok").is_some_and(|v| dfo_items::js::truthy(Some(v)))
        && error_of(r).is_some_and(|e| ASK_AGAIN_NOW.contains(&e))
}

/// `src/net/backoff.js` jittered: `ms` spread to anywhere in [ms/2, 3ms/2), `rand` in [0, 1).
pub fn jittered(ms: f64, rand: f64) -> f64 {
    js_max(0.0, round(ms * (0.5 + rand)))
}

/// `mintMarketRid`: `k` and fifteen of `[a-z0-9]`, from fifteen random bytes.
pub fn mint_market_rid(bytes: &[u8; 15]) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = String::from("k");
    for b in bytes {
        s.push(char::from(digits[usize::from(*b % 36)]));
    }
    s
}

/// The book's state as its answers keep it (`createMarketBook` `state`).
#[derive(Clone, Debug, PartialEq)]
pub struct BookState {
    /// `None` until the service has answered; `Some(false)` while the market is shut to this account.
    open: Option<bool>,
    shut_at: Option<f64>,
    pub balance: Option<f64>,
    pub road: Vec<Value>,
    pub counts: (f64, f64, f64),
    pub listings_max: Option<f64>,
    pub held: f64,
    pub gold_held: f64,
}

impl Default for BookState {
    fn default() -> Self {
        BookState {
            open: None,
            shut_at: None,
            balance: None,
            road: Vec::new(),
            counts: (0.0, 0.0, 0.0),
            listings_max: None,
            held: 0.0,
            gold_held: 0.0,
        }
    }
}

/// What reading an answer asks of the host: the cache let go, the Marks book told a balance, the Stores told their
/// counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Heard {
    pub forget: bool,
    pub marks: Option<f64>,
    pub stores: Vec<Value>,
}

fn js_int32(v: Option<&Value>) -> f64 {
    f64::from(dfo_items::js::to_int32(crate::js::number_of(v)))
}

impl BookState {
    /// `state.open`: a shut market reads as unknown again after MARKET_CLOSED_RECHECK_MS.
    pub fn open(&self, now_ms: f64) -> Option<bool> {
        match (self.open, self.shut_at) {
            (Some(false), Some(at)) if now_ms - at >= MARKET_CLOSED_RECHECK_MS => None,
            (o, _) => o,
        }
    }

    fn set_open(&mut self, v: bool, now_ms: f64) {
        self.open = Some(v);
        self.shut_at = (!v).then_some(now_ms);
    }

    /// `heard`: what every answer carries - the balance, the road, the counts, the board's listing cap, the bids'
    /// A fresh cache hit's board cap: the board read a minute ago keeps its own listing cap.
    pub fn heard_hit(&mut self, data: &Value) {
        if let Some(m) = data.get("listingsMax").and_then(Value::as_f64).filter(|m| safe_int(*m) && *m > 0.0) {
            self.listings_max = Some(m);
        }
    }

    /// Marks, the gold held, the Stores' counts it moved.
    pub fn heard(&mut self, r: &Value, now_ms: f64) -> Heard {
        let mut out = Heard::default();
        let e = error_of(r);
        if e.is_some_and(|e| SHUT.contains(&e)) {
            self.set_open(false, now_ms);
        }
        if e.is_some_and(|e| MARKET_MOVED.contains(&e)) {
            out.forget = true;
        }
        let ok = r.get("ok").is_some_and(|v| dfo_items::js::truthy(Some(v)));
        let Some(d) = r.get("data").filter(|d| ok && dfo_items::js::truthy(Some(d))) else { return out };
        self.set_open(true, now_ms);
        let int = |k: &str| d.get(k).and_then(Value::as_f64).filter(|n| safe_int(*n));
        if let Some(b) = int("balance") {
            self.balance = Some(b);
            out.marks = Some(b);
        }
        if let Some(Value::Array(road)) = d.get("road") {
            self.road = road.clone();
        }
        if let Some(c) = d.get("counts").filter(|c| dfo_items::js::truthy(Some(c))) {
            self.counts = (js_int32(c.get("listings")), js_int32(c.get("orders")), js_int32(c.get("bids")));
        }
        if let Some(m) = int("listingsMax").filter(|m| *m > 0.0) {
            self.listings_max = Some(m);
        }
        if let Some(h) = int("held") {
            self.held = h;
        }
        if let Some(g) = int("goldHeld") {
            self.gold_held = g;
        }
        let mut st: Vec<&Value> = d.get("store").into_iter().collect();
        if let Some(Value::Array(a)) = d.get("stores") {
            st.extend(a.iter());
        }
        out.stores = st.into_iter().filter(|s| s.get("material").is_some_and(Value::is_string)).cloned().collect();
        out
    }
}

/// `keyOf`: a read's cache key - the slot, the view and every filter of the query.
pub fn read_key(slot: &str, view: &str, q: &Value) -> String {
    let text = |k: &str, d: &str| match q.get(k) {
        None | Some(Value::Null) => d.to_string(),
        v => dfo_items::js::template_string(v),
    };
    let list = |k: &str| match q.get(k) {
        None | Some(Value::Null) => String::new(),
        Some(Value::Array(a)) => a.iter().map(js_join_item).collect::<Vec<_>>().join(","),
        v => dfo_items::js::template_string(v),
    };
    let recipes = match q.get("recipes") {
        Some(v) if dfo_items::js::truthy(Some(v)) => format!("r:{}", list("recipes")),
        _ => String::new(),
    };
    [
        slot.to_string(),
        view.to_string(),
        q.get("region").map_or(String::new(), js_join_item),
        text("family", ""),
        text("tier", ""),
        text("material", ""),
        list("materials"),
        text("currency", "marks"),
        list("pieces"),
        list("board"),
        text("page", "0"),
        text("sort", ""),
        recipes,
        text("quality", "0"),
    ]
    .join("|")
}

/// `Array.prototype.join`'s text of one element: null and undefined are empty.
fn js_join_item(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        v => dfo_items::js::value_to_string(v),
    }
}

/// A cached read: when, its data, its refusal, whether it is a failed read's stale copy.
#[derive(Clone, Debug, PartialEq)]
pub struct CachedRead {
    pub at: f64,
    pub data: Value,
    pub error: Option<String>,
    pub stale: bool,
}

/// The book's read cache: least recently asked first, at most MARKET_CACHE_KEPT.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadCache {
    entries: VecDeque<(String, CachedRead)>,
}

impl ReadCache {
    /// `touch`: the entry, now the newest.
    pub fn touch(&mut self, key: &str) -> Option<&CachedRead> {
        let at = self.entries.iter().position(|(k, _)| k == key)?;
        let e = self.entries.remove(at)?;
        self.entries.push_back(e);
        self.entries.back().map(|(_, e)| e)
    }

    /// The fresh hit a read answers without asking, unless `force`.
    pub fn fresh(&mut self, key: &str, now_ms: f64, force: bool) -> Option<CachedRead> {
        let hit = self.touch(key)?;
        (!force && now_ms - hit.at < MARKET_CACHE_MS).then(|| hit.clone())
    }

    /// A read's answer kept (after `heard`); `hit` the entry the read found as it began (`touch`'s, kept even where an
    /// answer let the cache go). A failed read keeps the hit's data, stale. Answers what the read returns.
    pub fn store(&mut self, key: &str, hit: Option<&CachedRead>, r: &Value, now_ms: f64) -> CachedRead {
        let hit = hit.map(|h| h.data.clone()).filter(|d| !d.is_null());
        let ok = r.get("ok").is_some_and(|v| dfo_items::js::truthy(Some(v)));
        let e = CachedRead {
            at: now_ms,
            data: if ok { r.get("data").cloned().unwrap_or(Value::Null) } else { hit.clone().unwrap_or(Value::Null) },
            error: if ok { None } else { Some(error_of(r).unwrap_or("server").to_string()) },
            stale: !ok && hit.is_some_and(|d| dfo_items::js::truthy(Some(&d))),
        };
        self.entries.retain(|(k, _)| k != key);
        self.entries.push_back((key.to_string(), e.clone()));
        if self.entries.len() > MARKET_CACHE_KEPT {
            self.entries.pop_front();
        }
        e
    }

    /// `forget`: every read let go.
    pub fn forget(&mut self) {
        self.entries.clear();
    }

    /// The keys, oldest first.
    pub fn keys(&self) -> Vec<&str> {
        self.entries.iter().map(|(k, _)| k.as_str()).collect()
    }
}

/// The four kinds of kept act.
pub const KEPT_KINDS: [&str; 4] = ["lists", "buys", "cancels", "collects"];

/// The kept acts' table as storage holds it (`prof5.kept`): by slot (`account|character`), each kind's entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeptTable(pub Map<String, Value>);

impl KeptTable {
    /// The table as storage's text reads it: `{}` for anything but an object.
    pub fn parse(text: Option<&str>) -> Self {
        match text.and_then(|t| serde_json::from_str::<Value>(t).ok()) {
            Some(Value::Object(m)) => KeptTable(m),
            _ => KeptTable::default(),
        }
    }

    /// `keptOf`: a slot's kept acts, every kind a list.
    pub fn kept_of(&self, slot: &str) -> Map<String, Value> {
        let k = self.0.get(slot);
        KEPT_KINDS
            .iter()
            .map(|n| {
                let list = k.and_then(|k| k.get(*n)).filter(|v| v.is_array()).cloned().unwrap_or_else(|| json!([]));
                (n.to_string(), list)
            })
            .collect()
    }

    fn write(&mut self, slot: &str, kept: Map<String, Value>) {
        if KEPT_KINDS.iter().any(|n| kept.get(*n).and_then(Value::as_array).is_some_and(|a| !a.is_empty())) {
            self.0.insert(slot.to_string(), Value::Object(kept));
        } else {
            self.0.remove(slot);
        }
    }

    /// `keep`: an act kept under its slot, replacing one of the same request id.
    pub fn keep(&mut self, slot: &str, kind: &str, entry: Value) {
        let mut k = self.kept_of(slot);
        let rid = entry.get("rid").cloned();
        let mut list: Vec<Value> = k
            .get(kind)
            .and_then(Value::as_array)
            .map(|a| a.iter().filter(|x| x.get("rid") != rid.as_ref()).cloned().collect())
            .unwrap_or_default();
        list.push(entry);
        k.insert(kind.to_string(), Value::Array(list));
        self.write(slot, k);
    }

    /// `letGo`: a kept act let go; whether it was kept.
    pub fn let_go(&mut self, slot: &str, kind: &str, rid: &str) -> bool {
        let mut k = self.kept_of(slot);
        let list = k.get(kind).and_then(Value::as_array).cloned().unwrap_or_default();
        let had = list.iter().any(|x| x.get("rid").and_then(Value::as_str) == Some(rid));
        let rest: Vec<Value> = list.into_iter().filter(|x| x.get("rid").and_then(Value::as_str) != Some(rid)).collect();
        k.insert(kind.to_string(), Value::Array(rest));
        self.write(slot, k);
        had
    }

    /// `keptPieces`: the pieces a slot's kept listings hold.
    pub fn kept_pieces(&self, slot: &str) -> Vec<Value> {
        let k = self.kept_of(slot);
        k["lists"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|l| l.get("body").and_then(|b| b.get("provenance")))
                    .filter(|p| dfo_items::js::truthy(Some(p)))
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The table's text as storage keeps it.
    pub fn text(&self) -> String {
        dfo_items::js::stringify(&Value::Object(self.0.clone()))
    }
}

/// The arrivals' first sweep after the host is made (ms), and how often a sweep not yet ready looks again.
pub const ARRIVALS_FIRST_MS: f64 = 15_000.0;
/// How long after a "not yet" a sweep asks again (ms).
pub const ARRIVALS_AGAIN_MS: f64 = 60_000.0;
/// How soon a press whose own collect did not land is swept for (ms).
pub const ARRIVALS_SOON_MS: f64 = 10_000.0;
/// The slack after a courier's arrival (ms).
pub const ARRIVALS_LATE_MS: f64 = 5_000.0;
/// The longest one wait for a courier (ms).
pub const ARRIVALS_WAIT_MAX_MS: f64 = 30.0 * 60_000.0;
/// Sweeps in a row that may meet "not yet" before the sweep waits to be poked.
pub const ARRIVALS_TRIES: u32 = 5;
/// The answers a sweep asks again after.
pub const NOT_YET: [&str; 9] =
    ["offline", "server", "rate", "no-session", "auth", "busy", "market-busy", "held", "market-rate"];

/// `marketArrivedText`.
pub fn market_arrived_text(name: &str) -> String {
    format!("A purchase has arrived: {name} is in your pack.")
}

/// `marketBackText`.
pub fn market_back_text(name: &str) -> String {
    format!("{name} has come back from the market and is in your pack.")
}

/// The arrivals' sweep's clock (`createMarketArrivals`): the host runs a timer of `timer` ms whenever this sets one,
/// calls [`Arrivals::tick`] when it fires, and hands each sweep's road read and settle to [`Arrivals::swept`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arrivals {
    /// The timer set, in ms from when it was set; `None` for none.
    pub timer: Option<f64>,
    /// A sweep is under way.
    pub sweeping: bool,
    tries: u32,
    shut: bool,
    poked: bool,
}

/// What a tick asks: nothing, or a sweep now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    Idle,
    Sweep,
}

impl Arrivals {
    fn schedule(&mut self, ms: f64) {
        self.timer = Some(js_max(0.0, round(ms)));
    }

    /// `start`: the first sweep's clock.
    pub fn start(&mut self) {
        if self.timer.is_none() && !self.shut {
            self.schedule(ARRIVALS_FIRST_MS);
        }
    }

    /// `soon`: a sweep shortly, its tries counted afresh.
    pub fn soon(&mut self) {
        self.tries = 0;
        if self.sweeping {
            self.poked = true;
        }
        if !self.shut {
            self.schedule(ARRIVALS_SOON_MS);
        }
    }

    /// The timer fired: a sweep when `ready`, else looked at again later. A sweep under way is joined.
    pub fn tick(&mut self, ready: bool) -> Tick {
        self.timer = None;
        if self.shut {
            return Tick::Idle;
        }
        if !ready {
            self.schedule(ARRIVALS_FIRST_MS);
            return Tick::Idle;
        }
        self.begin()
    }

    /// `sweep`: one sweep now (a sweep under way is joined: no second).
    pub fn begin(&mut self) -> Tick {
        if self.sweeping {
            return Tick::Idle;
        }
        self.sweeping = true;
        Tick::Sweep
    }

    /// A sweep's end: `road` the road read's answer, `settle` the settle's, `mine` this character's pieces on the road
    /// (the book's road after the sweep, `kind` item or piece, `character` this one's), `now_ms` the clock.
    pub fn swept(&mut self, road: &Value, settle: &Value, mine: &[Value], now_ms: f64) {
        self.sweeping = false;
        self.after(road, settle, mine, now_ms);
        if self.poked && !self.shut {
            self.schedule(ARRIVALS_SOON_MS);
        }
        self.poked = false;
    }

    fn after(&mut self, road: &Value, s: &Value, mine: &[Value], now_ms: f64) {
        self.timer = None;
        let road_ok = road.get("ok").is_some_and(|v| dfo_items::js::truthy(Some(v)));
        let mut words: Vec<Option<&str>> = vec![if road_ok { None } else { error_of(road) }];
        if let Some(Value::Array(r)) = s.get("refused") {
            words.extend(r.iter().map(Value::as_str));
        }
        if words.iter().flatten().any(|w| SHUT.contains(w)) {
            self.shut = true;
            return;
        }
        let ready = |x: &Value| x.get("ready").is_some_and(|v| dfo_items::js::truthy(Some(v)));
        let waiting = mine.iter().any(ready);
        let not_yet = words.iter().flatten().any(|w| NOT_YET.contains(w))
            || (s.get("ok") == Some(&Value::Bool(false)) && error_of(s).is_some_and(|e| NOT_YET.contains(&e)))
            || (waiting && road_ok);
        if not_yet {
            self.tries += 1;
            if self.tries <= ARRIVALS_TRIES {
                self.schedule(ARRIVALS_AGAIN_MS);
                return;
            }
        } else {
            self.tries = 0;
        }
        let now_s = now_ms / 1000.0;
        let due: Vec<f64> = mine
            .iter()
            .filter(|x| !ready(x))
            .map(|x| crate::js::number_of(x.get("arrivesAt")))
            .filter(|a| a.is_finite())
            .map(|a| (a - now_s) * 1000.0 + ARRIVALS_LATE_MS)
            .map(|ms| if ms > 0.0 { ms } else { ARRIVALS_AGAIN_MS })
            .collect();
        if !due.is_empty() && self.tries <= ARRIVALS_TRIES {
            let soonest = due.iter().copied().fold(f64::INFINITY, js_min);
            self.schedule(js_min(ARRIVALS_WAIT_MAX_MS, js_max(ARRIVALS_LATE_MS, soonest)));
        }
    }
}

/// `mine`: this character's pieces on the book's road.
pub fn mine_on_road(road: &[Value], me: Option<&Value>) -> Vec<Value> {
    road.iter()
        .filter(|x| matches!(x.get("kind").and_then(Value::as_str), Some("item" | "piece")))
        .filter(|x| x.get("character").is_some_and(|c| !c.is_null() && Some(c) == me))
        .cloned()
        .collect()
}
