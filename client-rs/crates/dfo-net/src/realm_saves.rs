//! The playing tab's realm session (src/systems/realmSaves.js `createRealmSession`): the lease a join minted, the
//! sequence it answered, and the checkpoints that write the save at the next sequence only, one put at a time.
//!
//! Sans-io: the session never sends. [`RealmSession::checkpoint`] queues a save and answers a [`Ticket`];
//! [`RealmSession::next_put`] hands the put to send (byte-exact with `realmPut`: the path, the `x-realm-*` headers and
//! the text); [`RealmSession::answered`] takes the service's answer and returns what to tell ([`Told`]). The caller
//! (the home session, the boot) owns the transport and the clock. The device's copy of a save the service has not
//! taken (RESCUE-SAVE) is written through [`crate::identity::Storage`] under the JS's keys.

use std::sync::Arc;

use serde_json::{json, Map, Value};

use crate::identity::Storage;

/// realmSaves.js `REALM_LOST`: the answers that end a session.
pub const REALM_LOST: [&str; 5] = ["lease", "no-realm-character", "auth", "signed-out", "reload"];
/// `REALM_ACT_TRANSIENT`.
pub const REALM_ACT_TRANSIENT: [&str; 3] = ["offline", "server", "rate"];
/// `UNSENT_KEPT_ON`.
const UNSENT_KEPT_ON: [&str; 4] = ["lease", "auth", "signed-out", "home"];
pub const REALM_UNSENT_GRACE_MS: f64 = 1_500.0;
pub const REALM_IDLE_CHECKPOINT_MS: f64 = 10.0 * 60.0 * 1000.0;
pub const REALM_UNSENT_PREFIX: &str = "dagger.realm.unsent.";
pub const REALM_LOCKED_PREFIX: &str = "dagger.realm.locked.";
const LOCKED_SAID_MAX: usize = 256;
pub const REALM_UNSENT_PACK_OVER: usize = 512 * 1024;
pub const REALM_UNSENT_PACKED: &str = "gzip64:";
pub const REALM_STRANDED_PREFIX: &str = "dagger.realm.stranded.";
const DIE_PATH: &str = "/v1/realm/die";

/// `packUnsent`: `gzip64:` and the text's gzip in base64.
// The gzip's bytes are flate2's, not CompressionStream's; `unpackUnsent` on either side reads both.
pub fn pack_unsent(text: &str) -> Option<String> {
    use base64::Engine;
    use std::io::Write;
    let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(text.as_bytes()).ok()?;
    let bytes = z.finish().ok()?;
    Some(format!("{REALM_UNSENT_PACKED}{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// `unpackUnsent`: a packed copy opened to its text, or None.
pub fn unpack_unsent(kept: &str) -> Option<String> {
    use base64::Engine;
    use std::io::Read;
    let bytes = base64::engine::general_purpose::STANDARD.decode(kept.strip_prefix(REALM_UNSENT_PACKED)?).ok()?;
    let mut out = String::new();
    flate2::read::GzDecoder::new(&bytes[..]).read_to_string(&mut out).ok()?;
    Some(out)
}

/// `die`'s `why`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DieWhy {
    Fell,
    Retired,
}

/// `realmDie`'s body: `{id, lease, why}` retired, `{id, lease, hold: true}` held, else `{id, lease}`.
pub fn realm_die_body(id: &str, lease: &str, why: DieWhy, hold: bool) -> String {
    match (why, hold) {
        (DieWhy::Retired, _) => json!({ "id": id, "lease": lease, "why": "retired" }),
        (_, true) => json!({ "id": id, "lease": lease, "hold": true }),
        _ => json!({ "id": id, "lease": lease }),
    }
    .to_string()
}

/// [`RealmSession::die`]'s first half.
#[derive(Debug, Clone, PartialEq)]
pub enum Die {
    /// Answered at once (`true`: stamped already).
    Done(bool),
    /// Send this; `closing`: a held fall's window closing.
    Send { path: String, body: String, closing: bool },
}

/// encodeURIComponent.
fn encode_uri_component(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// `realmSavePath`.
pub fn realm_save_path(id: &str) -> String {
    format!("/v1/realm/{}/data", encode_uri_component(id))
}

/// `headerJson`: JSON with every UTF-16 unit past U+007E escaped as `\uXXXX` (lower-case hex).
pub fn header_json(v: &Value) -> String {
    let s = serde_json::to_string(v).unwrap_or_default();
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if (c as u32) < 0x7f {
            out.push(c);
        } else {
            let mut buf = [0u16; 2];
            for u in c.encode_utf16(&mut buf) {
                out.push_str(&format!("\\u{:04x}", u));
            }
        }
    }
    out
}

/// A put to send: `PUT {base}{path}` with these headers (beside the account's `authorization`, `accept` and the
/// session pass, which the transport adds) and the save's text as its body.
#[derive(Debug, Clone, PartialEq)]
pub struct PutAsk {
    pub path: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
    /// REALM-GZIP: the service opens a packed save; the transport may pack the body.
    pub gzip: bool,
}

/// `realmPut`'s request.
pub fn realm_put(id: &str, lease: &str, seq: i64, summary: Option<&Value>, text: &str, gzip: bool) -> PutAsk {
    let mut headers = vec![
        ("content-type", "application/octet-stream".to_string()),
        ("x-realm-lease", lease.to_string()),
        ("x-realm-seq", seq.to_string()),
    ];
    if let Some(s) = summary.filter(|s| !s.is_null()) {
        headers.push(("x-realm-summary", header_json(s)));
    }
    PutAsk { path: realm_save_path(id), headers, body: text.to_string(), gzip }
}

/// `realmAsk`'s answer: `{ ok, data }` or `{ ok: false, error, status, seq? }`.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Answer {
    pub ok: bool,
    pub error: String,
    pub status: u16,
    pub seq: Option<i64>,
    pub data: Option<Value>,
}

impl Answer {
    pub fn landed(data: Value) -> Answer {
        Answer { ok: true, data: Some(data), ..Answer::default() }
    }
    pub fn refused(error: &str, status: u16, seq: Option<i64>) -> Answer {
        Answer { ok: false, error: error.into(), status, seq, data: None }
    }
    fn data_seq(&self) -> Option<i64> {
        self.data.as_ref().and_then(|d| d.get("seq")).and_then(Value::as_i64)
    }
}

/// A checkpoint's outcome (`{ ok, seq }`, `{ ok, seq, idle }` or `{ ok: false, error }`).
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Saved { seq: i64, idle: bool },
    NotSaved(String),
}

/// What [`RealmSession::checkpoint`] answers: at once, or by the ticket's [`Told::Settled`].
#[derive(Debug, Clone, PartialEq)]
pub enum Ticket {
    Now(Outcome),
    Wait(u64),
}

/// What the host is told.
#[derive(Debug, Clone, PartialEq)]
pub enum Told {
    Settled(u64, Outcome),
    /// `onLost`, once.
    Lost(String),
    /// `onTradeHeld(prev, now, why)`.
    TradeHeld {
        prev: Option<String>,
        now: Option<String>,
        why: Option<Value>,
    },
    /// `onLockedKeys`.
    LockedKeys(Vec<String>),
    /// `onPiecesLocked`: the keys never told on this device.
    PiecesLocked(Vec<String>),
    /// `onCheckpointAnswered`.
    Answered,
}

/// `idleKeyOf`: the save's text with its clocks and its look set aside, beside the summary; None for a text that is
/// not a save's JSON record.
pub fn idle_key_of(text: &str, summary: Option<&Value>) -> Option<String> {
    let Ok(Value::Object(mut s)) = serde_json::from_str::<Value>(text) else { return None };
    s.remove("classicMinutes");
    s.remove("worldMinutes");
    if let Some(Value::Object(p)) = s.get_mut("pose") {
        for k in ["yaw", "pitch", "camera"] {
            p.remove(k);
        }
    }
    if let Some(Value::Object(v)) = s.get_mut("survival") {
        for k in ["lastMinute", "rotMinutes", "thirst", "fed"] {
            v.remove(k);
        }
    }
    if let Some(Value::Object(qs)) = s.get_mut("quest").and_then(|q| q.pointer_mut("/machine/quests")) {
        for q in qs.values_mut() {
            if let Value::Object(q) = q {
                q.remove("ownSecondsAt");
            }
        }
    }
    if let Some(Value::Object(maps)) = s.get_mut("automap") {
        for m in maps.values_mut() {
            if let Value::Object(m) = m {
                m.remove("lastVisited");
            }
        }
    }
    serde_json::to_string(&json!([Value::Object(s), summary.cloned().unwrap_or(Value::Null)])).ok()
}

fn ledger_key(k: &str) -> bool {
    k.len() == 16 && k.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The device's copy (RESCUE-SAVE), under realmSaves.js's keys.
struct Device {
    storage: Option<Arc<dyn Storage>>,
    id: String,
}

impl Device {
    fn text_key(&self) -> String {
        format!("{REALM_UNSENT_PREFIX}{}", self.id)
    }
    fn at_key(&self) -> String {
        format!("{REALM_UNSENT_PREFIX}{}.at", self.id)
    }
    fn owner_key(&self) -> String {
        format!("{REALM_UNSENT_PREFIX}{}.lease", self.id)
    }
    /// `setYieldingStranded`: the copy written, making room by dropping this character's set-aside copy first.
    // shortcut: the JS then drops every other character's set-aside copy (`strandedIds`); identity::Storage cannot
    // list its keys, so only this character's goes. Upgrade when Storage enumerates.
    fn set_yielding_stranded(&self, st: &Arc<dyn Storage>, text: &str) -> bool {
        if st.set(&self.text_key(), text) {
            return true;
        }
        let (sk, sak) =
            (format!("{REALM_STRANDED_PREFIX}{}", self.id), format!("{REALM_STRANDED_PREFIX}{}.at", self.id));
        let dropped = st.get(&sak).zip(st.get(&sk));
        st.remove(&sak);
        st.remove(&sk);
        if st.set(&self.text_key(), text) {
            return true;
        }
        if let Some((at, held)) = dropped {
            st.set(&sk, &held);
            st.set(&sak, &at);
        }
        false
    }

    /// `keepUnsent`: answers whether the copy was written.
    #[allow(clippy::too_many_arguments)]
    fn keep(
        &self,
        seq: i64,
        text: &str,
        lease: &str,
        missed: bool,
        player: Option<&str>,
        base: Option<&str>,
        at: f64,
    ) -> bool {
        let Some(st) = &self.storage else { return false };
        if seq < 1 || text.is_empty() {
            return false;
        }
        if st.get(&self.owner_key()).is_some_and(|o| !lease.is_empty() && o != lease) {
            return false;
        }
        let prev = st.get(&self.at_key());
        st.remove(&self.at_key());
        if !self.set_yielding_stranded(st, text) {
            match prev {
                Some(p) => {
                    st.set(&self.at_key(), &p);
                }
                None => self.forget(),
            }
            return false;
        }
        let mut rec = Map::new();
        rec.insert("seq".into(), seq.into());
        rec.insert("at".into(), json!(at));
        if !lease.is_empty() {
            rec.insert("lease".into(), lease.into());
        }
        if missed {
            rec.insert("missed".into(), true.into());
        }
        if let Some(p) = player {
            rec.insert("player".into(), p.into());
        }
        if let Some(b) = base.filter(|b| !b.is_empty()) {
            rec.insert("base".into(), b.into());
        }
        if !st.set(&self.at_key(), &Value::Object(rec).to_string()) {
            self.forget();
            return false;
        }
        true
    }
    /// `forgetUnsent`.
    fn forget(&self) {
        if let Some(st) = &self.storage {
            st.remove(&self.at_key());
            st.remove(&self.text_key());
        }
    }
    /// `dropUnsent`.
    fn drop_all(&self) {
        self.forget();
        if let Some(st) = &self.storage {
            st.remove(&self.owner_key());
        }
    }
    /// `ownsUnsent`.
    fn owns(&self, lease: &str) -> bool {
        self.storage.as_ref().is_none_or(|st| st.get(&self.owner_key()).is_none_or(|o| o == lease))
    }
    /// `claimUnsent`.
    fn claim(&self, lease: &str) {
        if let (Some(st), false) = (&self.storage, lease.is_empty()) {
            if !st.set(&self.owner_key(), lease) {
                st.remove(&self.owner_key());
            }
        }
    }
    /// `reviseUnsent` with `{ missed: true }`.
    fn mark_missed(&self) {
        let Some(st) = &self.storage else { return };
        let Some(Value::Object(mut at)) = st.get(&self.at_key()).and_then(|s| serde_json::from_str(&s).ok()) else {
            return;
        };
        if !at.get("seq").is_some_and(Value::is_i64) {
            return;
        }
        at.remove("missed");
        at.insert("missed".into(), true.into());
        if !st.set(&self.at_key(), &Value::Object(at).to_string()) {
            self.forget();
        }
    }
    fn locked_told(&self) -> Vec<String> {
        let Some(st) = &self.storage else { return Vec::new() };
        let v: Value = st
            .get(&format!("{REALM_LOCKED_PREFIX}{}", self.id))
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(Value::Null);
        v.as_array()
            .map(|a| a.iter().filter_map(Value::as_str).filter(|k| ledger_key(k)).map(String::from).collect())
            .unwrap_or_default()
    }
    fn keep_locked_told(&self, keys: &[String]) {
        let Some(st) = &self.storage else { return };
        let k = format!("{REALM_LOCKED_PREFIX}{}", self.id);
        if keys.is_empty() {
            st.remove(&k);
        } else {
            st.set(&k, &serde_json::to_string(keys).unwrap_or_default());
        }
    }
}

struct Job {
    text: String,
    summary: Option<Value>,
    waiters: Vec<u64>,
}

/// `createRealmSession`.
pub struct RealmSession {
    pub id: String,
    lease: String,
    current: i64,
    gzip: bool,
    base: Option<String>,
    player: Option<String>,
    device: Device,
    pending: Option<Job>,
    /// The job whose put is out, and whether it is the adopt-and-retry put.
    running: Option<(Job, bool)>,
    unkept: Option<String>,
    unkept_due: Option<f64>,
    latest: Option<String>,
    missed: bool,
    missed_since: Option<f64>,
    saved_at: f64,
    landed_key: Option<String>,
    landed_at: f64,
    landed_text: Option<String>,
    lost: Option<String>,
    holding: bool,
    unsure: bool,
    trade_held: Option<Option<String>>,
    trade_held_why: Option<Value>,
    locked_keys: Vec<String>,
    next_ticket: u64,
    hidden: bool,
    rez_held: bool,
    /// The drain ended on a failure: the save waiting goes with the next checkpoint, not before.
    parked: bool,
}

impl RealmSession {
    /// A join's session: `seq` the sequence it answered, `base` a home's stamp on the save the boot read.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: &str,
        lease: &str,
        seq: i64,
        gzip: bool,
        base: Option<String>,
        storage: Option<Arc<dyn Storage>>,
        player: Option<String>,
        now: f64,
    ) -> Self {
        let device = Device { storage, id: id.into() };
        let locked_keys = device.locked_told();
        RealmSession {
            id: id.into(),
            lease: lease.into(),
            current: seq,
            gzip,
            base,
            player,
            device,
            pending: None,
            running: None,
            unkept: None,
            unkept_due: None,
            latest: None,
            missed: false,
            missed_since: None,
            saved_at: now,
            landed_key: None,
            landed_at: f64::NEG_INFINITY,
            landed_text: None,
            lost: None,
            holding: false,
            unsure: false,
            trade_held: None,
            trade_held_why: None,
            locked_keys,
            next_ticket: 1,
            parked: false,
            hidden: false,
            rez_held: false,
        }
    }

    pub fn seq(&self) -> i64 {
        self.current
    }
    pub fn lost(&self) -> Option<&str> {
        self.lost.as_deref()
    }
    /// `lease`: None once lost.
    pub fn lease(&self) -> Option<&str> {
        self.lost.is_none().then_some(self.lease.as_str())
    }
    pub fn busy(&self) -> bool {
        self.running.is_some() || self.pending.is_some()
    }
    pub fn waiting(&self) -> bool {
        self.pending.is_some()
    }
    pub fn missed_since(&self) -> Option<f64> {
        self.missed_since
    }
    pub fn saved_at(&self) -> f64 {
        self.saved_at
    }
    pub fn locked_keys(&self) -> &[String] {
        &self.locked_keys
    }
    pub fn landed_text(&self) -> Option<&str> {
        self.landed_text.as_deref()
    }
    /// INT3's hold: None before any answer said; Some(None) for none.
    pub fn trade_held(&self) -> Option<Option<&str>> {
        self.trade_held.as_ref().map(|h| h.as_deref())
    }

    fn mark_missed(&mut self, now: f64) {
        self.missed = true;
        self.missed_since.get_or_insert(now);
    }

    fn keep_now(&mut self, now: f64) {
        self.keep_now_as(now, false);
    }

    /// `keepNow(going)`: a save past REALM_UNSENT_PACK_OVER (UTF-16 units, as `text.length`) is packed
    /// (`packUnsent`) unless the page is going or hidden and the device takes it as it stands.
    // CLIENT-DECIDES nothing: the JS packs off the turn and drops a packing the copy moved past (`copyGen`); here the
    // packing is synchronous, so no generation is needed.
    fn keep_now_as(&mut self, now: f64, going: bool) {
        self.unkept_due = None;
        let Some(text) = self.unkept.take() else { return };
        let (seq, lease, missed) = (self.current, self.lease.clone(), self.missed);
        let (player, base) = (self.player.clone(), self.base.clone());
        let keep = |t: &str| self.device.keep(seq, t, &lease, missed, player.as_deref(), base.as_deref(), now);
        if text.encode_utf16().count() <= REALM_UNSENT_PACK_OVER {
            keep(&text);
            return;
        }
        if (going || self.hidden) && keep(&text) {
            return;
        }
        if let Some(packed) = pack_unsent(&text) {
            keep(&packed);
        }
    }

    /// `dropCopy`.
    fn drop_copy(&mut self) {
        self.unkept_due = None;
        self.unkept = None;
        if self.device.owns(&self.lease) {
            self.device.forget();
        }
    }

    /// `rebaseCopy`.
    fn rebase_copy(&mut self, now: f64) {
        self.unkept_due = None;
        if self.device.owns(&self.lease) {
            self.device.forget();
        }
        self.unkept = self.latest.clone();
        self.keep_now(now);
    }

    fn lose(&mut self, error: &str, out: &mut Vec<Told>) {
        if self.lost.is_none() {
            self.lost = Some(error.into());
            out.push(Told::Lost(error.into()));
        }
    }

    /// The clock: a save whose put has waited out REALM_UNSENT_GRACE_MS goes to the device.
    pub fn tick(&mut self, now: f64) {
        if self.unkept_due.is_some_and(|d| now >= d) {
            self.keep_now(now);
        }
    }

    /// `watchHidden`: the page was put away (`hidden` true) or came back.
    pub fn page_hidden(&mut self, hidden: bool, now: f64) {
        self.hidden = hidden;
        if hidden {
            self.keep_now(now);
        }
    }

    /// `checkpoint(text, summary)`. `idle`: the periodic checkpoint (`session.idle`), which a save saying nothing new
    /// answers without a put. `hidden`: the page is hidden.
    pub fn checkpoint(&mut self, text: &str, summary: Option<Value>, idle: bool, hidden: bool, now: f64) -> Ticket {
        if let Some(l) = &self.lost {
            return Ticket::Now(Outcome::NotSaved(l.clone()));
        }
        if self.holding {
            return Ticket::Now(Outcome::NotSaved("held".into()));
        }
        if idle
            && self.landed_key.is_some()
            && self.pending.is_none()
            && self.running.is_none()
            && !self.missed
            && !hidden
            && now - self.landed_at < REALM_IDLE_CHECKPOINT_MS
            && idle_key_of(text, summary.as_ref()) == self.landed_key
        {
            self.saved_at = now;
            return Ticket::Now(Outcome::Saved { seq: self.current, idle: true });
        }
        self.hidden = hidden;
        self.unkept = Some(text.into());
        self.latest = Some(text.into());
        if hidden {
            self.keep_now(now);
        } else if self.unkept_due.is_none() {
            self.unkept_due = Some(now + REALM_UNSENT_GRACE_MS);
        }
        self.parked = false;
        let t = self.next_ticket;
        self.next_ticket += 1;
        let mut waiters = self.pending.take().map(|p| p.waiters).unwrap_or_default();
        waiters.push(t);
        self.pending = Some(Job { text: text.into(), summary, waiters });
        Ticket::Wait(t)
    }

    /// The put to send now, if none is out and a save waits (the drain's next step).
    pub fn next_put(&mut self) -> Option<PutAsk> {
        if self.running.is_none() && self.lost.is_none() && !self.parked {
            let job = self.pending.take()?;
            self.running = Some((job, false));
        }
        let (job, _) = self.running.as_ref()?;
        Some(realm_put(&self.id, &self.lease, self.current + 1, job.summary.as_ref(), &job.text, self.gzip))
    }

    fn heard(&mut self, v: Option<&Value>, why: Option<&Value>, out: &mut Vec<Told>) {
        let Some(v) = v else { return };
        let now = v.as_str().map(String::from);
        let until = why
            .filter(|w| w.get("code").and_then(Value::as_str) == Some("until"))
            .and_then(|w| w.get("until"))
            .and_then(Value::as_i64);
        let what =
            why.filter(|w| w.is_object() && (w.get("t").is_some_and(Value::is_i64) || until.is_some())).map(|w| {
                let mut m = Map::new();
                m.insert("code".into(), w.get("code").and_then(Value::as_str).unwrap_or("").into());
                m.insert("t".into(), w.get("t").filter(|t| t.is_i64()).cloned().unwrap_or(Value::Null));
                if let Some(u) = until {
                    m.insert("until".into(), u.into());
                }
                Value::Object(m)
            });
        let old_until = self.trade_held_why.as_ref().and_then(|w| w.get("until")).and_then(Value::as_i64);
        let moved = Some(&now) != self.trade_held.as_ref() || until != old_until;
        let was_timed = old_until.is_some();
        self.trade_held_why = what.clone();
        if !moved {
            return;
        }
        let prev = self.trade_held.replace(now.clone()).flatten();
        let ran_out = prev.as_deref() == Some("law") && now.as_deref() == Some("law") && was_timed && until.is_none();
        out.push(Told::TradeHeld { prev: if ran_out { None } else { prev }, now, why: what });
    }

    fn heard_locked(&mut self, v: Option<&Value>, out: &mut Vec<Told>) {
        let Some(v) = v else { return };
        let mut keys: Vec<String> = Vec::new();
        for k in v.as_array().into_iter().flatten().filter_map(Value::as_str) {
            if ledger_key(k) && !keys.iter().any(|x| x == k) {
                keys.push(k.into());
            }
        }
        keys.truncate(LOCKED_SAID_MAX);
        let fresh: Vec<String> = keys.iter().filter(|k| !self.locked_keys.contains(k)).cloned().collect();
        self.locked_keys = keys.clone();
        self.device.keep_locked_told(&keys);
        out.push(Told::LockedKeys(keys));
        if !fresh.is_empty() {
            out.push(Told::PiecesLocked(fresh));
        }
    }

    /// The service's answer to the put [`Self::next_put`] handed. After it, call `next_put` again: a save queued
    /// behind (or the adopt-and-retry) goes next.
    pub fn answered(&mut self, r: Answer, now: f64) -> Vec<Told> {
        let mut out = Vec::new();
        let Some((job, retried)) = self.running.take() else { return out };
        if !r.ok && r.error == "seq" && r.seq == Some(self.current + 1) && self.unsure && !retried {
            // our own last checkpoint landed and its answer was lost: adopt it, and send this one at the next
            self.current = r.seq.unwrap_or(self.current);
            self.unsure = false;
            self.base = None;
            self.rebase_copy(now);
            self.running = Some((job, true));
            return out;
        }
        if r.ok {
            self.unsure = false;
            self.current = r.data_seq().unwrap_or(self.current + 1);
            let o = Outcome::Saved { seq: self.current, idle: false };
            out.extend(job.waiters.iter().map(|&w| Told::Settled(w, o.clone())));
            self.base = None;
            let data = r.data.clone().unwrap_or(Value::Null);
            self.heard(data.get("tradeHeld"), data.get("tradeHeldWhy"), &mut out);
            self.heard_locked(data.get("locked"), &mut out);
            self.landed_key = idle_key_of(&job.text, job.summary.as_ref());
            self.landed_text = Some(job.text);
            self.landed_at = now;
            self.saved_at = now;
            self.missed = false;
            self.missed_since = None;
            if self.pending.is_some() {
                self.rebase_copy(now);
            } else {
                self.drop_copy();
                out.push(Told::Answered);
            }
            return out;
        }
        let may_clear = REALM_ACT_TRANSIENT.contains(&r.error.as_str()) || r.status >= 500;
        if REALM_LOST.contains(&r.error.as_str()) || r.error == "seq" || !may_clear {
            if UNSENT_KEPT_ON.contains(&r.error.as_str()) {
                if r.error != "lease" || idle_key_of(&job.text, job.summary.as_ref()) != self.landed_key {
                    self.mark_missed(now);
                    if self.device.owns(&self.lease) {
                        self.device.mark_missed();
                    }
                }
                self.keep_now_as(now, r.error == "home");
            } else {
                self.drop_copy();
            }
            self.lose(&r.error, &mut out);
            let o = Outcome::NotSaved(r.error.clone());
            out.extend(job.waiters.iter().map(|&w| Told::Settled(w, o.clone())));
            if let Some(p) = self.pending.take() {
                out.extend(p.waiters.iter().map(|&w| Told::Settled(w, o.clone())));
            }
            return out;
        }
        if r.error == "offline" || r.error == "server" {
            self.unsure = true;
        }
        self.mark_missed(now);
        self.keep_now(now);
        if self.device.owns(&self.lease) {
            self.device.mark_missed();
        }
        let o = Outcome::NotSaved(r.error.clone());
        out.extend(job.waiters.iter().map(|&w| Told::Settled(w, o.clone())));
        match self.pending.as_mut() {
            // the drain ends: a newer save queued behind is answered with this failure and waits for the next
            Some(p) => {
                out.extend(p.waiters.drain(..).map(|w| Told::Settled(w, o.clone())));
                self.parked = true;
            }
            None => {
                self.pending = Some(Job { text: job.text, summary: job.summary, waiters: Vec::new() });
                self.parked = true;
            }
        }
        out.push(Told::Answered);
        out
    }

    /// `transact`'s start: None when it may run (the caller sends its call at [`Self::seq`] under [`Self::lease`],
    /// after any put out is answered), or the refusal.
    pub fn transact_begin(&mut self) -> Option<Answer> {
        if let Some(l) = &self.lost {
            return Some(Answer::refused(l, 0, None));
        }
        if self.holding {
            return Some(Answer::refused("busy", 0, None));
        }
        if self.running.is_some() {
            return Some(Answer::refused("busy", 0, None));
        }
        if self.pending.is_some() {
            return Some(Answer::refused("offline", 0, None));
        }
        self.holding = true;
        self.landed_key = None;
        None
    }

    /// `transact`'s end: the call's answer (`unknown` an answer that never came).
    pub fn transact_end(&mut self, r: &Answer, unknown: bool) -> Vec<Told> {
        let mut out = Vec::new();
        self.holding = false;
        if r.ok {
            if let Some(s) = r.seq.or(r.data_seq()).filter(|s| *s > self.current) {
                self.current = s;
            }
        }
        if unknown {
            self.lose("unknown", &mut out);
        } else if REALM_LOST.contains(&r.error.as_str()) {
            self.lose(&r.error, &mut out);
        }
        out
    }

    /// `abandon`.
    pub fn abandon(&mut self, error: &str) -> Vec<Told> {
        let mut out = Vec::new();
        self.lose(error, &mut out);
        out
    }

    /// `die(why, { keepalive, hold })`'s first half: the request to send (`POST /v1/realm/die`, `realmDie`'s body),
    /// or the answer at once. A keepalive die (the page going) ends the session here; send its request and do not
    /// wait. Otherwise wait for any put out, send it, and hand its answer to [`Self::die_answered`].
    pub fn die(&mut self, why: DieWhy, keepalive: bool, hold: bool) -> Die {
        if self.lost.as_deref().is_some_and(|l| l != "dead") {
            return Die::Done(false);
        }
        let dead = self.lost.as_deref() == Some("dead");
        if dead && !(self.rez_held && !hold) {
            return Die::Done(true);
        }
        let closing = dead;
        if keepalive {
            self.lost = Some("dead".into());
            self.rez_held = false;
            self.pending = None;
            self.device.drop_all();
            return Die::Send {
                path: DIE_PATH.into(),
                body: realm_die_body(&self.id, &self.lease, why, false),
                closing,
            };
        }
        Die::Send { path: DIE_PATH.into(), body: realm_die_body(&self.id, &self.lease, why, hold && !closing), closing }
    }

    /// `die`'s second half: whether the realm took the tombstone.
    pub fn die_answered(&mut self, ok: bool, why: DieWhy, hold: bool, closing: bool) -> bool {
        if !ok {
            return false;
        }
        self.lost = Some("dead".into());
        self.rez_held = hold && !closing && why == DieWhy::Fell;
        self.pending = None;
        self.device.drop_all();
        true
    }

    /// `raise(diedAt)`: the request (`POST /v1/realm/raise {"id","lease","diedAt"}`), or the session's refusal.
    pub fn raise(&self, died_at: f64) -> Result<(String, String), String> {
        if let Some(l) = self.lost.as_deref().filter(|l| *l != "dead") {
            return Err(l.into());
        }
        Ok(("/v1/realm/raise".into(), json!({ "id": self.id, "lease": self.lease, "diedAt": died_at }).to_string()))
    }

    /// `raise`'s answer: `Ok(held)` or the error.
    pub fn raised(&mut self, r: &Answer) -> Result<bool, String> {
        if !r.ok {
            return Err(r.error.clone());
        }
        if self.lost.as_deref() == Some("dead") {
            self.lost = None;
            self.rez_held = false;
        }
        Ok(r.data.as_ref().and_then(|d| d.get("held")) == Some(&Value::Bool(true)))
    }

    /// `wed(sid, partner, partnerChar, { withdraw })`: the request (`realmWedHalf`'s body), or the session's refusal.
    pub fn wed(
        &self,
        sid: &str,
        partner: &str,
        partner_char: &str,
        withdraw: bool,
    ) -> Result<(String, String), String> {
        if let Some(l) = &self.lost {
            return Err(l.clone());
        }
        let mut b =
            json!({ "id": self.id, "lease": self.lease, "sid": sid, "partner": partner, "partnerChar": partner_char });
        if withdraw {
            b["withdraw"] = true.into();
        }
        Ok(("/v1/realm/wed".into(), b.to_string()))
    }

    /// `wed`'s answer: `Ok((wed, union))` or the error.
    pub fn wedded(r: &Answer) -> Result<(bool, Value), String> {
        if !r.ok {
            return Err(r.error.clone());
        }
        let d = r.data.clone().unwrap_or(Value::Null);
        Ok((d.get("wed") == Some(&Value::Bool(true)), d.get("union").cloned().unwrap_or(Value::Null)))
    }

    /// `leave`: once nothing is out or waiting, the copy kept and the lease given up. Answers the leave's body
    /// (`POST /v1/realm/leave {"id","lease"}`), or None when the session already ended.
    pub fn leave(&mut self, now: f64) -> Option<(String, String)> {
        if self.lost.is_some() {
            return None;
        }
        self.keep_now_as(now, true);
        self.lost = Some("left".into());
        Some(("/v1/realm/leave".into(), json!({ "id": self.id, "lease": self.lease }).to_string()))
    }

    /// `rejoin`'s answer: the join's `(lease, seq, gzip)`, or its error.
    pub fn rejoined(&mut self, j: Result<(String, i64, bool), String>, now: f64) -> Result<i64, String> {
        if self.lost.as_deref() != Some("left") {
            return Err(self.lost.clone().unwrap_or_else(|| "joined".into()));
        }
        self.lost = None;
        let mut out = Vec::new();
        match j {
            Ok((lease, at, gzip)) if at == self.current || (self.unsure && at == self.current + 1) => {
                let moved = at != self.current;
                self.lease = lease;
                self.gzip = gzip;
                self.current = at;
                self.unsure = false;
                self.device.claim(&self.lease);
                if moved {
                    self.base = None;
                    self.rebase_copy(now);
                }
                Ok(at)
            }
            Ok(_) => {
                self.lose("seq", &mut out);
                Err("seq".into())
            }
            Err(e) => {
                self.lose(&e, &mut out);
                Err(e)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Mem(Mutex<HashMap<String, String>>);
    impl Storage for Mem {
        fn get(&self, k: &str) -> Option<String> {
            self.0.lock().unwrap().get(k).cloned()
        }
        fn set(&self, k: &str, v: &str) -> bool {
            self.0.lock().unwrap().insert(k.into(), v.into());
            true
        }
        fn remove(&self, k: &str) -> bool {
            self.0.lock().unwrap().remove(k);
            true
        }
    }

    fn session(st: Option<Arc<dyn Storage>>) -> RealmSession {
        RealmSession::new("r0123", "L1", 4, false, None, st, None, 0.0)
    }

    #[test]
    fn the_put_is_realm_puts_bytes() {
        let p = realm_put("r a", "L", 5, Some(&json!({"name": "\u{141}owca"})), "{}", false);
        assert_eq!(p.path, "/v1/realm/r%20a/data");
        assert_eq!(p.headers[2], ("x-realm-seq", "5".into()));
        assert_eq!(header_json(&json!("\u{141}\u{1F600}")), "\"\\u0141\\ud83d\\ude00\"");
    }

    #[test]
    fn checkpoints_go_in_order_at_the_next_sequence() {
        let mut s = session(None);
        let Ticket::Wait(a) = s.checkpoint("{\"x\":1}", None, false, false, 0.0) else { panic!() };
        let put = s.next_put().unwrap();
        assert_eq!(put.headers[2].1, "5");
        let Ticket::Wait(b) = s.checkpoint("{\"x\":2}", None, false, false, 1.0) else { panic!() };
        let told = s.answered(Answer::landed(json!({"seq": 5})), 2.0);
        assert!(told.contains(&Told::Settled(a, Outcome::Saved { seq: 5, idle: false })));
        assert_eq!(s.next_put().unwrap().headers[2].1, "6");
        let told = s.answered(Answer::landed(json!({"seq": 6})), 3.0);
        assert!(told.contains(&Told::Settled(b, Outcome::Saved { seq: 6, idle: false })));
        // the same save again, periodic: answered without a put
        assert_eq!(
            s.checkpoint("{\"x\":2}", None, true, false, 4.0),
            Ticket::Now(Outcome::Saved { seq: 6, idle: true })
        );
    }

    #[test]
    fn a_lost_answer_is_adopted_once() {
        let mut s = session(None);
        s.checkpoint("{}", None, false, false, 0.0);
        s.next_put();
        s.answered(Answer::refused("offline", 0, None), 1.0);
        assert!(s.next_put().is_none(), "parked until the next checkpoint");
        s.checkpoint("{\"y\":1}", None, false, false, 2.0);
        s.next_put();
        assert!(s.answered(Answer::refused("seq", 409, Some(5)), 3.0).is_empty());
        assert_eq!(s.next_put().unwrap().headers[2].1, "6");
        s.answered(Answer::landed(json!({"seq": 6})), 4.0);
        assert_eq!(s.seq(), 6);
    }

    #[test]
    fn a_large_save_is_packed_and_opens() {
        let st: Arc<dyn Storage> = Arc::new(Mem::default());
        let mut s = session(Some(st.clone()));
        let big = format!("{{\"pad\":\"{}\"}}", "a".repeat(REALM_UNSENT_PACK_OVER));
        s.checkpoint(&big, None, false, false, 0.0);
        s.tick(REALM_UNSENT_GRACE_MS);
        let kept = st.get("dagger.realm.unsent.r0123").unwrap();
        assert!(kept.starts_with(REALM_UNSENT_PACKED));
        assert_eq!(unpack_unsent(&kept).as_deref(), Some(big.as_str()));
    }

    #[test]
    fn die_holds_and_raise_takes_it_back() {
        let mut s = session(None);
        let Die::Send { body, closing, .. } = s.die(DieWhy::Fell, false, true) else { panic!() };
        assert_eq!(body, r#"{"id":"r0123","lease":"L1","hold":true}"#);
        assert!(s.die_answered(true, DieWhy::Fell, true, closing));
        assert_eq!(s.die(DieWhy::Fell, false, true), Die::Done(true));
        assert!(s.raise(5.0).is_ok());
        assert_eq!(s.raised(&Answer::landed(json!({"held": true}))), Ok(true));
        assert!(s.lost().is_none());
        assert_eq!(
            s.wed("s", "p", "c", true).unwrap().1,
            r#"{"id":"r0123","lease":"L1","sid":"s","partner":"p","partnerChar":"c","withdraw":true}"#
        );
    }

    #[test]
    fn a_lease_refusal_ends_it_and_keeps_the_copy() {
        let st: Arc<dyn Storage> = Arc::new(Mem::default());
        let mut s = session(Some(st.clone()));
        s.checkpoint("{\"z\":1}", None, false, false, 0.0);
        s.next_put();
        let told = s.answered(Answer::refused("lease", 409, None), 1.0);
        assert!(told.contains(&Told::Lost("lease".into())));
        assert_eq!(st.get("dagger.realm.unsent.r0123").as_deref(), Some("{\"z\":1}"));
        assert!(st.get("dagger.realm.unsent.r0123.at").unwrap().contains("\"missed\":true"));
        assert_eq!(s.checkpoint("{}", None, false, false, 2.0), Ticket::Now(Outcome::NotSaved("lease".into())));
    }
}
