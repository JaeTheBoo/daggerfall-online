//! This device's Firmament (firmamentBook.js `createFirmamentBook`): the character's tree and purses as the account
//! service last said them, and the change on its way. Sans I/O: each call answers either a result or a request
//! (`BookAsk`) for the host to send; the host hands the reply back with `answer`, under the job id it came with.
//! Effects the JS made through its listeners, its timer and the quest acts are queued for `take_effects`.
//!
//! A change is the whole tree under its own request id. A change asked while another is on its way waits behind it
//! (the newest wins). A change whose answer did not come is kept in storage and asked again, same id, at the next
//! read, so the service answers it as a repeat and never charges twice.

use serde_json::{Map, Value};

use super::law::{pack_tree, points_left, unpack_tree, Left, FIRM_RESPEC_GOLD};
use super::Tree;
use crate::js::is_safe_integer;

/// Where this device keeps a change whose answer did not come: `{ [account|character]: { rid, tree } }`
/// (`FIRM_KEPT_KEY`).
pub const FIRM_KEPT_KEY: &str = "firm1.kept";
/// Where this device keeps every star it has seen each character's sky hold (`FIRM_TAKEN_KEY`).
pub const FIRM_TAKEN_KEY: &str = "firm1.taken";
/// The wait before the book reads again after an unanswered read or change (`FIRM_READ_RETRY_MS`).
pub const FIRM_READ_RETRY_MS: f64 = 15_000.0;
/// The longest wait between two of the book's own reads (`FIRM_READ_RETRY_MAX_MS`).
pub const FIRM_READ_RETRY_MAX_MS: f64 = 120_000.0;

/// The refusals that are no word on the change: kept and asked again (`UNHEARD`).
fn unheard(error: Option<&str>) -> bool {
    matches!(error, Some("offline" | "server" | "no-session" | "firm-rate" | "rate" | "maintenance"))
}

/// `mintFirmRid(rand)`: a change's id from 15 random bytes.
pub fn mint_firm_rid(bytes: &[u8; 15]) -> String {
    let digits = b"0123456789abcdefghijklmnopqrstuvwxyz";
    std::iter::once('f').chain(bytes.iter().map(|b| char::from(digits[usize::from(b % 36)]))).collect()
}

/// The device's key-value store (the page's `localStorage`). Storage is a convenience: a failed write is ignored.
pub trait BookStore {
    /// `getItem(key)`.
    fn get(&self, key: &str) -> Option<String>;
    /// `setItem(key, value)`.
    fn set(&mut self, key: &str, value: String);
}

/// A request the book asks the host to send. The account routes are `accountFirmament.state`, `.set` and `.respec`
/// (dfo-wire's route table; dfo-net's `account_firmament_*` builds them).
#[derive(Clone, Debug, PartialEq)]
pub enum BookAsk {
    /// `door.state(character)`.
    State { character: String },
    /// `door.set(character, tree, rid)`: the packed tree under its request id.
    Set { character: String, tree: String, rid: String },
    /// `realm.act({ reserve, call: at => door.respec(character, rid, at, region) })`: the respec, paid on the
    /// service from the realm record's purse; the host reserves `gold` from the wallet first and gives it back on a
    /// refusal (`walletReserve`).
    Respec { character: String, rid: String, region: Option<f64>, gold: f64 },
}

impl BookAsk {
    /// The account route's name, as dfo-wire's route table lists it.
    pub fn route(&self) -> &'static str {
        match self {
            BookAsk::State { .. } => "accountFirmament.state",
            BookAsk::Set { .. } => "accountFirmament.set",
            BookAsk::Respec { .. } => "accountFirmament.respec",
        }
    }
}

/// What the book's listeners, timer and quest acts were told, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// The state moved (`tell()`).
    Told,
    /// Stars the sky had never held were taken (`noteAct('star-taken', n)`).
    StarsTaken(usize),
    /// Call `retry_due` after this many milliseconds (`later(fn, ms)`).
    Later(f64),
}

/// A job's handle: the reply to its request goes back under it.
pub type JobId = u64;

/// A call's progress: done, or a request to send.
#[derive(Clone, Debug, PartialEq)]
pub enum Step<T> {
    Done(T),
    Ask(JobId, BookAsk),
}

/// What a change or a respec answers.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    pub ok: bool,
    /// The refusal's word.
    pub error: Option<String>,
    /// The change waits behind the one on its way.
    pub queued: bool,
    /// The silver a change cost (a change only).
    pub silver: Option<f64>,
}

impl Outcome {
    fn refused(error: &str) -> Self {
        Self { ok: false, error: Some(error.to_string()), queued: false, silver: None }
    }
}

/// A finished job's answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Done {
    Read(bool),
    Commit(Outcome),
    Respec(Outcome),
}

/// The refund terms the service said.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Refund {
    pub free_below: f64,
    pub per_star: f64,
}

/// The book's state as the window reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct BookState {
    /// Whether the Firmament is this account's: `Some(false)` shut (a guest, offline), `None` not yet asked.
    pub open: Option<bool>,
    /// The last refusal's word.
    pub error: Option<String>,
    pub tree: Tree,
    pub renown: f64,
    pub stars: f64,
    pub craft: f64,
    /// The profession ranks the service said, as it said them.
    pub ranks: Value,
    pub refund: Refund,
    /// The HTTP status of the last refused read.
    pub status: Option<f64>,
    /// A change on its way (its tree).
    pub sending: Option<Tree>,
    pub character: Option<String>,
}

impl Default for BookState {
    fn default() -> Self {
        Self {
            open: None,
            error: None,
            tree: Tree::default(),
            renown: 1.0,
            stars: 0.0,
            craft: 0.0,
            ranks: Value::Object(Map::new()),
            refund: Refund { free_below: 10.0, per_star: 10.0 },
            status: None,
            sending: None,
            character: None,
        }
    }
}

/// The host's wallet, as the respec reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wallet {
    pub gold: f64,
    /// The region the purse pays in, where the host has one.
    pub region: Option<f64>,
}

/// A read's progress.
#[derive(Clone, Debug)]
enum ReadJob {
    /// The kept change asked again.
    KeptSet { who: String, tree: String },
    /// The state asked; `refused` the kept change's refusal.
    State { refused: Option<String> },
}

#[derive(Clone, Debug)]
enum Job {
    Read(ReadJob),
    /// A change on its way; `read` the read a heard refusal waits on.
    Commit {
        error: Option<String>,
        read: Option<ReadJob>,
    },
    /// A respec on its way, or the read after it.
    Respec {
        read: Option<ReadJob>,
    },
}

/// `createFirmamentBook(...)`: the page's book.
pub struct FirmamentBook {
    pub state: BookState,
    /// The signed-in account (`door.account()`), for the storage slot.
    pub account: Option<String>,
    /// The character in play (`character()`).
    pub character: Option<String>,
    /// A realm is open (`realm`): the respec is paid on it.
    pub realm: bool,
    /// The door has a respec route (`door.respec`).
    pub door_respec: bool,
    store: Option<Box<dyn BookStore>>,
    rid: Box<dyn FnMut() -> String>,
    taken_memo: Vec<(String, Vec<String>)>,
    queued: Option<Tree>,
    respecking: bool,
    unanswered: bool,
    retry_waiting: bool,
    retry_wait_ms: f64,
    effects: Vec<Effect>,
    jobs: Vec<(JobId, Job)>,
    next_job: JobId,
}

/// `Number(v)` for a JSON value.
fn js_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => {
            let t = crate::js::trim(s);
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        Value::Array(a) if a.is_empty() => 0.0,
        Value::Array(a) if a.len() == 1 && !a[0].is_array() && !a[0].is_object() => js_number(&a[0]),
        _ => f64::NAN,
    }
}

fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// `String(v)` for the text fields a reply or a store may hold.
fn text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// `r?.error`, a word where the reply holds one.
fn error_of(r: &Value) -> Option<String> {
    match r.get("error") {
        None | Some(Value::Null) => None,
        Some(v) => Some(text(v)),
    }
}

fn safe_int(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| is_safe_integer(*x))
}

impl FirmamentBook {
    /// A book with no store, no realm and the door's respec route; `rid` mints request ids (`mint_firm_rid` over
    /// the platform's random bytes).
    pub fn new(rid: Box<dyn FnMut() -> String>) -> Self {
        Self {
            state: BookState::default(),
            account: None,
            character: None,
            realm: false,
            door_respec: true,
            store: None,
            rid,
            taken_memo: Vec::new(),
            queued: None,
            respecking: false,
            unanswered: false,
            retry_waiting: false,
            retry_wait_ms: FIRM_READ_RETRY_MS,
            effects: Vec::new(),
            jobs: Vec::new(),
            next_job: 1,
        }
    }

    /// The device's store for kept changes and taken stars.
    pub fn with_store(mut self, store: Box<dyn BookStore>) -> Self {
        self.store = Some(store);
        self
    }

    /// The store, for the host to persist or inspect.
    pub fn store(&self) -> Option<&dyn BookStore> {
        self.store.as_deref()
    }

    /// The effects since the last call, in order.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    fn tell(&mut self) {
        self.effects.push(Effect::Told);
    }

    fn slot(&self) -> String {
        format!("{}|{}", self.account.as_deref().unwrap_or(""), self.character.as_deref().unwrap_or(""))
    }

    fn read_json(&self, key: &str) -> Option<Value> {
        let raw = self.store.as_ref().and_then(|s| s.get(key)).unwrap_or_else(|| "{}".into());
        serde_json::from_str::<Value>(&raw).ok()
    }

    fn kept_all(&self) -> Map<String, Value> {
        match self.read_json(FIRM_KEPT_KEY) {
            Some(Value::Object(m)) => m,
            _ => Map::new(),
        }
    }

    /// The change kept for this slot: `(rid, tree)` where its rid is truthy.
    fn kept(&self) -> Option<(String, Value)> {
        let all = self.kept_all();
        let left = all.get(&self.slot())?;
        let rid = left.get("rid").filter(|r| truthy(Some(r)))?;
        Some((text(rid), left.get("tree").cloned().unwrap_or(Value::Null)))
    }

    fn keep(&mut self, entry: Option<(String, String)>) {
        let mut all = self.kept_all();
        let slot = self.slot();
        match entry {
            Some((rid, tree)) => {
                let mut o = Map::new();
                o.insert("rid".into(), Value::String(rid));
                o.insert("tree".into(), Value::String(tree));
                all.insert(slot, Value::Object(o));
            }
            None => {
                all.shift_remove(&slot);
            }
        }
        if let Some(s) = self.store.as_mut() {
            s.set(FIRM_KEPT_KEY, Value::Object(all).to_string());
        }
    }

    fn taken_known(&self) -> Option<Vec<String>> {
        let slot = self.slot();
        if let Some((_, v)) = self.taken_memo.iter().find(|(k, _)| *k == slot) {
            return Some(v.clone());
        }
        let v = self.read_json(FIRM_TAKEN_KEY)?.get(&slot).cloned()?;
        let list = v.as_array()?;
        let mut out: Vec<String> = Vec::new();
        for k in list.iter().filter_map(Value::as_str) {
            if !out.iter().any(|o| o == k) {
                out.push(k.to_string());
            }
        }
        Some(out)
    }

    /// `held(keys, count)`: the sky holds `keys` now; each star it never held before is a star taken (said when
    /// `count`), all remembered. A book that knows nothing of the sky yet learns it uncounted.
    fn held(&mut self, keys: &[String], count: bool) {
        let known = self.taken_known();
        let fresh: Vec<&String> = match &known {
            Some(k) => keys.iter().filter(|x| !k.contains(x)).collect(),
            None => Vec::new(),
        };
        if known.is_some() && fresh.is_empty() {
            return;
        }
        let fresh_n = fresh.len();
        let mut all = known.unwrap_or_default();
        for k in keys {
            if !all.contains(k) {
                all.push(k.clone());
            }
        }
        let slot = self.slot();
        self.taken_memo.retain(|(k, _)| *k != slot);
        self.taken_memo.push((slot.clone(), all.clone()));
        // a store that will not parse is left as it is: the memo holds the stars for the session
        let parsed = match self.read_json(FIRM_TAKEN_KEY) {
            Some(Value::Null) => Some(Map::new()),
            Some(Value::Object(m)) => Some(m),
            _ => None,
        };
        if let (Some(mut o), Some(s)) = (parsed, self.store.as_mut()) {
            o.insert(slot, Value::Array(all.into_iter().map(Value::String).collect()));
            s.set(FIRM_TAKEN_KEY, Value::Object(o).to_string());
        }
        if count && fresh_n > 0 {
            self.effects.push(Effect::StarsTaken(fresh_n));
        }
    }

    fn apply(&mut self, data: &Value) {
        let tree = data.get("tree").and_then(Value::as_str).unwrap_or("");
        self.state.tree = unpack_tree(tree);
        if let Some(v) = safe_int(data.get("renown")) {
            self.state.renown = v;
        }
        if let Some(v) = safe_int(data.get("stars")) {
            self.state.stars = v;
        }
        if let Some(v) = safe_int(data.get("craft")) {
            self.state.craft = v;
        }
        if let Some(r) = data.get("ranks").filter(|r| r.is_object() || r.is_array()) {
            self.state.ranks = match r {
                // `{ ...array }` spreads an array's indices into an object
                Value::Array(a) => {
                    Value::Object(a.iter().enumerate().map(|(i, v)| (i.to_string(), v.clone())).collect())
                }
                o => o.clone(),
            };
        }
        if truthy(data.get("refund")) {
            let r = &data["refund"];
            let or10 = |v: Option<&Value>| {
                let n = v.map_or(f64::NAN, js_number);
                if n == 0.0 || n.is_nan() {
                    10.0
                } else {
                    n
                }
            };
            self.state.refund = Refund { free_below: or10(r.get("freeBelow")), per_star: or10(r.get("perStar")) };
        }
        self.state.open = Some(true);
        self.state.error = None;
        self.state.status = None;
    }

    fn retry_later(&mut self) {
        self.unanswered = true;
        if self.retry_waiting {
            return;
        }
        self.retry_waiting = true;
        let wait = self.retry_wait_ms;
        self.retry_wait_ms = (self.retry_wait_ms * 2.0).min(FIRM_READ_RETRY_MAX_MS);
        self.effects.push(Effect::Later(wait));
    }

    fn answered(&mut self) {
        self.unanswered = false;
        self.retry_wait_ms = FIRM_READ_RETRY_MS;
    }

    fn new_job(&mut self) -> JobId {
        let id = self.next_job;
        self.next_job += 1;
        id
    }

    fn park(&mut self, job: Job, ask: BookAsk) -> (JobId, BookAsk) {
        let id = self.new_job();
        self.jobs.push((id, job));
        (id, ask)
    }

    // ── the read ──

    /// The read's first step: `Err(done)` when it ends at once.
    fn read_start(&mut self) -> Result<(ReadJob, BookAsk), bool> {
        let Some(who) = self.character.clone() else { return Err(false) };
        if self.state.character.as_deref() != Some(who.as_str()) {
            self.state.character = Some(who.clone());
            self.state.tree = Tree::default();
        }
        if let Some((rid, tree)) = self.kept().filter(|_| self.state.sending.is_none()) {
            let tree = text(&tree);
            let ask = BookAsk::Set { character: who.clone(), tree: tree.clone(), rid };
            return Ok((ReadJob::KeptSet { who, tree }, ask));
        }
        Ok((ReadJob::State { refused: None }, BookAsk::State { character: who }))
    }

    /// One reply to a read: the next request, or the read's answer.
    fn read_step(&mut self, job: ReadJob, r: &Value) -> Result<(ReadJob, BookAsk), bool> {
        match job {
            ReadJob::KeptSet { who, tree } => {
                let ok = truthy(r.get("ok"));
                let err = error_of(r);
                if ok || !unheard(err.as_deref()) {
                    self.keep(None);
                }
                if ok {
                    let keys = unpack_tree(&tree).keys;
                    self.held(&keys, true);
                }
                let refused = (!ok && !unheard(err.as_deref())).then(|| err.unwrap_or_else(|| "server".into()));
                Ok((ReadJob::State { refused }, BookAsk::State { character: who }))
            }
            ReadJob::State { refused } => {
                let ok = truthy(r.get("ok"));
                let data = r.get("data").cloned().unwrap_or(Value::Null);
                if ok {
                    let keys = unpack_tree(data.get("tree").and_then(Value::as_str).unwrap_or("")).keys;
                    self.held(&keys, false);
                    self.answered();
                    self.apply(&data);
                    if refused.is_some() {
                        self.state.error = refused;
                    }
                    self.tell();
                    return Err(true);
                }
                let error = error_of(r).unwrap_or_else(|| "server".into());
                if unheard(Some(&error)) {
                    self.retry_later();
                } else {
                    self.answered();
                }
                self.state.status = safe_int(r.get("status"));
                if error == "firm-closed" || error == "no-session" {
                    self.state.open = Some(false);
                }
                if error == "firm-closed" {
                    self.state.tree = Tree::default();
                }
                self.state.error = Some(error);
                self.tell();
                Err(false)
            }
        }
    }

    /// `book.read()`: the character's tree and purses from the service, a change kept from before asked first with
    /// its own id.
    pub fn read(&mut self) -> Step<bool> {
        match self.read_start() {
            Ok((job, ask)) => {
                let (id, ask) = self.park(Job::Read(job), ask);
                Step::Ask(id, ask)
            }
            Err(done) => Step::Done(done),
        }
    }

    /// The retry timer came due (`Effect::Later`): a read where nothing was answered since.
    pub fn retry_due(&mut self) -> Option<Step<bool>> {
        self.retry_waiting = false;
        self.unanswered.then(|| self.read())
    }

    // ── the change ──

    /// `send(tree)`'s first step: the request, or its answer at once.
    fn send_start(&mut self, tree: Tree) -> Result<BookAsk, Outcome> {
        let Some(who) = self.character.clone() else { return Err(Outcome::refused("firm-character")) };
        let packed = pack_tree(&tree);
        // an id names one tree: the kept id goes again only with that same tree
        let id = match self.kept() {
            Some((rid, kept_tree)) if kept_tree.as_str() == Some(packed.as_str()) => rid,
            _ => (self.rid)(),
        };
        self.keep(Some((id.clone(), packed.clone())));
        self.state.sending = Some(tree);
        self.tell();
        Ok(BookAsk::Set { character: who, tree: packed, rid: id })
    }

    /// `book.commit(tree)`: the player confirmed `tree` — asked now, or after the change on its way.
    pub fn commit(&mut self, tree: &Tree) -> Step<Outcome> {
        let t = Tree { start: tree.start.clone(), keys: tree.keys.clone() };
        if self.respecking {
            return Step::Done(Outcome::refused("firm-busy"));
        }
        if self.state.sending.is_some() {
            self.queued = Some(t);
            return Step::Done(Outcome { ok: true, error: None, queued: true, silver: None });
        }
        self.commit_send(t, None)
    }

    /// Sends `t`, then every tree queued behind it, until one waits on the door; `job` keeps a commit's handle
    /// across the queue.
    fn commit_send(&mut self, t: Tree, job: Option<JobId>) -> Step<Outcome> {
        let mut next = Some(t);
        let mut last = None;
        while let Some(t) = next.take() {
            match self.send_start(t) {
                Ok(ask) => {
                    let id = job.unwrap_or_else(|| self.new_job());
                    self.jobs.push((id, Job::Commit { error: None, read: None }));
                    return Step::Ask(id, ask);
                }
                Err(out) => last = Some(out),
            }
            next = self.queued.take();
        }
        Step::Done(last.unwrap_or_else(|| Outcome::refused("firm-character")))
    }

    /// The change answered: its outcome, unless a tree queued behind it goes next under the same handle.
    fn commit_finish(&mut self, job: JobId, out: Outcome) -> Step<Done> {
        match self.queued.take() {
            Some(t) => lift(self.commit_send(t, Some(job))),
            None => Step::Done(Done::Commit(out)),
        }
    }

    // ── the respec ──

    /// `book.canRespec(wallet)`: a sky with a sign, nothing on its way, a realm, the gold, the door's route.
    pub fn can_respec(&self, wallet: Option<Wallet>) -> bool {
        self.state.tree.start.is_some()
            && self.state.sending.is_none()
            && self.realm
            && wallet.is_some_and(|w| w.gold >= FIRM_RESPEC_GOLD)
            && self.door_respec
    }

    /// `book.respec()`: every star and the birthsign back, for `FIRM_RESPEC_GOLD` gold.
    pub fn respec(&mut self, wallet: Option<Wallet>) -> Step<Outcome> {
        let Some(who) = self.character.clone() else { return Step::Done(Outcome::refused("firm-character")) };
        if self.state.sending.is_some() {
            return Step::Done(Outcome::refused("firm-busy"));
        }
        if self.state.tree.start.is_none() {
            return Step::Done(Outcome::refused("firm-respec-empty"));
        }
        let Some(w) = wallet.filter(|w| !(w.gold < FIRM_RESPEC_GOLD)) else {
            return Step::Done(Outcome::refused("firm-gold"));
        };
        if !self.door_respec {
            return Step::Done(Outcome::refused("server"));
        }
        if !self.realm {
            return Step::Done(Outcome::refused("realm-needed"));
        }
        let rid = (self.rid)();
        let region = w.region.filter(|r| is_safe_integer(*r));
        self.state.sending = Some(Tree::default());
        self.respecking = true;
        self.tell();
        let ask = BookAsk::Respec { character: who, rid, region, gold: FIRM_RESPEC_GOLD };
        let (id, ask) = self.park(Job::Respec { read: None }, ask);
        Step::Ask(id, ask)
    }

    // ── replies ──

    /// The reply `r` (the door's answer, JSON as the service sent it: `{ ok, data, error, status }`) to job `job`'s
    /// request: its next request, or its answer. `None` for a job the book does not know.
    pub fn answer(&mut self, job: JobId, r: &Value) -> Option<Step<Done>> {
        let at = self.jobs.iter().position(|(id, _)| *id == job)?;
        let (_, state) = self.jobs.remove(at);
        let step = match state {
            Job::Read(rj) => match self.read_step(rj, r) {
                Ok((rj, ask)) => {
                    self.jobs.push((job, Job::Read(rj)));
                    return Some(Step::Ask(job, ask));
                }
                Err(done) => Step::Done(Done::Read(done)),
            },
            Job::Commit { error: None, read: None } => {
                self.state.sending = None;
                if truthy(r.get("ok")) {
                    self.keep(None);
                    let data = r.get("data").cloned().unwrap_or(Value::Null);
                    self.apply(&data);
                    let keys = self.state.tree.keys.clone();
                    self.held(&keys, true);
                    self.tell();
                    let silver = data.get("silver").map_or(f64::NAN, js_number);
                    let silver = if silver.is_nan() { 0.0 } else { silver };
                    let out = Outcome { ok: true, error: None, queued: false, silver: Some(silver) };
                    self.commit_finish(job, out)
                } else {
                    let error = error_of(r).unwrap_or_else(|| "server".into());
                    self.state.error = Some(error.clone());
                    if !unheard(Some(&error)) {
                        self.keep(None);
                        match self.read_start() {
                            Ok((rj, ask)) => {
                                self.jobs.push((job, Job::Commit { error: Some(error), read: Some(rj) }));
                                return Some(Step::Ask(job, ask));
                            }
                            Err(_) => self.commit_refused(job, error),
                        }
                    } else {
                        self.retry_later();
                        self.tell();
                        self.commit_finish(job, Outcome::refused(&error))
                    }
                }
            }
            Job::Commit { error, read: Some(rj) } => match self.read_step(rj, r) {
                Ok((rj, ask)) => {
                    self.jobs.push((job, Job::Commit { error, read: Some(rj) }));
                    return Some(Step::Ask(job, ask));
                }
                Err(_) => self.commit_refused(job, error.unwrap_or_default()),
            },
            Job::Commit { error: Some(e), read: None } => self.commit_refused(job, e),
            Job::Respec { read: None } => {
                self.state.sending = None;
                self.respecking = false;
                if truthy(r.get("ok")) {
                    self.keep(None);
                    let data = r.get("data").cloned().unwrap_or(Value::Null);
                    if data.get("tree").is_some() {
                        self.apply(&data);
                    } else {
                        if let Ok((rj, ask)) = self.read_start() {
                            self.jobs.push((job, Job::Respec { read: Some(rj) }));
                            return Some(Step::Ask(job, ask));
                        }
                    }
                    self.tell();
                    Step::Done(Done::Respec(Outcome { ok: true, error: None, queued: false, silver: None }))
                } else {
                    let error = error_of(r).unwrap_or_else(|| "server".into());
                    self.state.error = Some(error.clone());
                    self.tell();
                    Step::Done(Done::Respec(Outcome::refused(&error)))
                }
            }
            Job::Respec { read: Some(rj) } => match self.read_step(rj, r) {
                Ok((rj, ask)) => {
                    self.jobs.push((job, Job::Respec { read: Some(rj) }));
                    return Some(Step::Ask(job, ask));
                }
                Err(_) => {
                    self.tell();
                    Step::Done(Done::Respec(Outcome { ok: true, error: None, queued: false, silver: None }))
                }
            },
        };
        Some(step)
    }

    /// A heard refusal, after the read it waited on: the refusal's word stands over the read's.
    fn commit_refused(&mut self, job: JobId, error: String) -> Step<Done> {
        self.state.error = Some(error.clone());
        self.tell();
        self.commit_finish(job, Outcome::refused(&error))
    }

    /// `book.left(tree)`: what is left in each purse under `tree` (the state's own with `None`).
    pub fn left(&self, tree: Option<&Tree>) -> Left {
        let t = tree.unwrap_or(&self.state.tree);
        points_left(&t.keys, self.state.stars, self.state.craft)
    }

    /// `book.current()`: the tree the window draws from — the one on its way, else the service's.
    pub fn current(&self) -> &Tree {
        self.state.sending.as_ref().unwrap_or(&self.state.tree)
    }
}

/// A commit step as a job step.
fn lift(s: Step<Outcome>) -> Step<Done> {
    match s {
        Step::Done(o) => Step::Done(Done::Commit(o)),
        Step::Ask(id, ask) => Step::Ask(id, ask),
    }
}
