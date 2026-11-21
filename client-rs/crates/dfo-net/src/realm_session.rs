//! A realm character played through its home on the relay (src/systems/realmHome.js, wire in
//! src/net/realm/charHome.js): the home's token, the socket's hello and the save its `ready` hands over
//! (helloHome, openHomeBoot), and the realm acts' channel (createHomeSession askAct/askKept): a `do` frame, answered
//! by the home's `did`, and `last` to ask after an act whose answer timed out. Sans-IO: the caller opens the socket at
//! [`home_url`], sends the frames these answer, and hands back what the socket says.
//!
//! The checkpoints (`ck`/`ckd`) are realmSaves.js's, ported on their own (realm_saves.rs); an act here goes on the
//! save the home holds.
// shortcut: no sign-in line (mintHomeTokenInLine's `queue`), no rejoin after a dropped socket (comeBack), no device
// copy (keepUnsent) and no re-ask of an act the home did not keep (askKept's ACT_RETRIES); upgrade once a home
// session must outlive its socket.

use serde_json::{json, Map, Value};

use crate::js::stringify;

/// `CHAR_HOME_PREFIX`: the relay's path to a character's home.
pub const CHAR_HOME_PREFIX: &str = "/char/";
/// `HOME_LAW_V`: the home's law the hello names.
pub const HOME_LAW_V: i64 = 2;
/// `HOME_STAMP_FIELD`.
pub const HOME_STAMP_FIELD: &str = "realmCk";
/// `HOME_ANSWER_MS`: the wait for a hello's answer.
pub const HOME_ANSWER_MS: f64 = 15_000.0;
/// charHome.js HOME_LEND_MS: how long a lend may go unanswered before it is off.
pub const HOME_LEND_MS: f64 = 60_000.0;
/// `ACT_ANSWER_MS`: the wait for an act's `did` once its frame is on the way.
pub const ACT_ANSWER_MS: f64 = 8_000.0;
/// `ACT_RETRY_MS`: the first wait before `last` is asked again.
pub const ACT_RETRY_MS: f64 = 1_000.0;
/// `HOME_AGAIN_MAX_MS`: the longest wait between `last` asks.
pub const HOME_AGAIN_MAX_MS: f64 = 15_000.0;
/// `HOME_AGAIN_MS`: the first wait before a lost socket's hello goes again (comeBack).
pub const HOME_AGAIN_MS: f64 = 1_000.0;
/// `ACT_RETRIES`: the most times askKept asks an act again.
pub const ACT_RETRIES: u32 = 3;
/// `ACT_ASK_AGAIN` (actKinds.js): the refusals that can change by the next ask.
pub const ACT_ASK_AGAIN: [&str; 8] = ["hello", "held", "leaving", "busy", "judge", "unlanded", "again", "sheet"];
/// `REALM_UNSENT_PREFIX` (realmSaves.js): the device's copy's keys.
pub const UNSENT_PREFIX: &str = "dagger.realm.unsent.";
/// realmHome.js FATAL: the words a hello or its token never recover from (REALM_LOST and the home's own).
pub const HOME_FATAL: [&str; 12] = [
    "lease",
    "no-realm-character",
    "auth",
    "signed-out",
    "reload",
    "dead",
    "banned",
    "frozen",
    "seq",
    "no-data",
    "token",
    "unbooted",
];
/// HOME_LINE_WAIT_MAX_MS: the longest a boot waits in the sign-in line in all.
pub const HOME_LINE_WAIT_MAX_MS: f64 = 300_000.0;

/// accountClient.js `lineHoldMs(wait, rand)`: the told wait held within MINT_LINE_WAIT_MIN_MS..MAX, a tenth's jitter.
pub fn line_hold_ms(wait: Option<i64>, rand: f64) -> f64 {
    const MIN: f64 = 1_000.0;
    const MAX: f64 = 30_000.0;
    let told = wait.map_or(MIN, |w| w as f64).clamp(MIN, MAX);
    (told * (1.0 + 0.1 * rand)).round().min(MAX)
}

/// `HOME_CLOSE`: refused, replaced, lost.
pub const HOME_CLOSE_REFUSED: u16 = 4400;
pub const HOME_CLOSE_REPLACED: u16 = 4409;
pub const HOME_CLOSE_LOST: u16 = 4410;
/// `REALM_TEXT_MAX_BYTES`'s bound on a save the reader puts back together (realmSaveCodec.js).
pub const TEXT_MAX: usize = 16 * 1024 * 1024;
/// `HOME_PART_CHARS`: the most characters (UTF-16 units) of a save one frame carries.
pub const HOME_PART_CHARS: usize = 256 * 1024;

/// The home's socket: `${relay}${CHAR_HOME_PREFIX}${id}` (openHomeBoot).
pub fn home_url(relay: &str, id: &str) -> String {
    format!("{relay}{CHAR_HOME_PREFIX}{id}")
}

/// `mintHomeToken`'s body for `/v1/auth/token`.
pub fn home_token_body(id: &str) -> Value {
    json!({ "character": id, "home": true })
}

/// `newMark`: 16 hex digits from eight bytes of `byte`.
pub fn new_mark(mut byte: impl FnMut() -> u8) -> String {
    (0..8).map(|_| format!("{:02x}", byte())).collect()
}

/// `homeWord(why)`: the home's word as the realm's door says it.
pub fn home_word(why: Option<&str>) -> String {
    let w = why.filter(|w| !w.is_empty()).unwrap_or("server");
    match w {
        "stale" | "replaced" | "elsewhere" => "lease",
        "moved" => "seq",
        "try-again" | "maintenance" | "overloaded" | "busy" | "no-storage" | "leaving" => "offline",
        w => w,
    }
    .to_string()
}

/// `stampedText(text, mark, n)`: the save's text with this page's stamp as its last field.
pub fn stamped_text(text: &str, mark: &str, n: i64) -> String {
    let tag = format!("\"{HOME_STAMP_FIELD}\":\"{mark}.{n}\"");
    if text == "{}" {
        return format!("{{{tag}}}");
    }
    if text.starts_with('{') && text.ends_with('}') {
        return format!("{},{tag}}}", &text[..text.len() - 1]);
    }
    text.to_string()
}

/// `stampIn(text)`: the stamp a save's text ends with, `(mark, n)`.
pub fn stamp_in(text: &str) -> Option<(String, i64)> {
    let snap: Value = serde_json::from_str(text).ok()?;
    let w = snap[HOME_STAMP_FIELD].as_str()?;
    let (mark, n) = w.split_once('.')?;
    let ok = mark.len() == 16 && mark.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase());
    ok.then_some(())?;
    Some((mark.to_string(), n.parse().ok()?))
}

/// `realmSummaryOf(entity)`: the tile's summary a checkpoint carries.
pub fn summary_of(save: &Value) -> Value {
    let int = |v: &Value| v.as_i64().map_or(Value::Null, |n| json!(n));
    let text = |v: &Value| v.as_str().map_or(Value::Null, |t| json!(t));
    json!({
        "level": int(&save["level"]),
        "className": text(&save["career"]["name"]),
        "race": text(&save["race"]),
        "gender": if save["gender"] == json!("female") { "female" } else { "male" },
        "face": int(&save["faceIndex"]),
    })
}

/// `framesOf(head, text)`: the frames a save rides in, `{ ...head, i, of, d }`, cut at HOME_PART_CHARS UTF-16 units.
pub fn frames_of(head: &Value, text: &str) -> Vec<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let of = units.len().div_ceil(HOME_PART_CHARS).max(1);
    (0..of)
        .map(|i| {
            let part = &units[(i * HOME_PART_CHARS).min(units.len())..((i + 1) * HOME_PART_CHARS).min(units.len())];
            let mut f = head.clone();
            f["i"] = json!(i);
            f["of"] = json!(of);
            // a cut through a surrogate pair leaves a lone half, which JSON.stringify writes as `\udXXX`
            f["d"] = json!(String::from_utf16_lossy(part));
            stringify(&f)
        })
        .collect()
}

/// helloHome's hello: `{ t: 'hello', tok, hv, ca? }`.
pub fn hello_frame(tok: &str, ca: Option<i64>) -> String {
    let mut f = json!({ "t": "hello", "tok": tok, "hv": HOME_LAW_V });
    if let Some(ca) = ca {
        f["ca"] = json!(ca);
    }
    stringify(&f)
}

/// `partsReader(max)`: a save's parts put back together. `take` answers the whole text with its last part.
#[derive(Debug, Default)]
pub struct PartsReader {
    parts: Vec<String>,
    size: usize,
    count: i64,
    /// After a None: "parts" or "too-large" for a refused stream, None while it waits.
    pub why: Option<&'static str>,
}

impl PartsReader {
    pub fn take(&mut self, f: &Value) -> Option<String> {
        self.why = None;
        let (i, of, d) = (f["i"].as_i64(), f["of"].as_i64(), f["d"].as_str());
        let (Some(n), Some(all), Some(d)) = (i, of, d) else { return self.refuse("parts") };
        if n == 0 {
            self.parts.clear();
            self.size = 0;
            self.count = all;
        }
        if n != self.parts.len() as i64 || all < 1 || n >= all || all != self.count {
            return self.refuse("parts");
        }
        // JS counts a string's UTF-16 units
        self.size += d.encode_utf16().count();
        if self.size > TEXT_MAX {
            return self.refuse("too-large");
        }
        self.parts.push(d.to_string());
        if (self.parts.len() as i64) < all {
            return None;
        }
        self.size = 0;
        Some(std::mem::take(&mut self.parts).concat())
    }

    fn refuse(&mut self, why: &'static str) -> Option<String> {
        self.parts.clear();
        self.size = 0;
        self.why = Some(why);
        None
    }
}

/// What the home's `ready` handed over (helloHome's answer).
#[derive(Debug, Clone, PartialEq)]
pub struct Ready {
    pub seq: i64,
    /// The service's last move on the record, or None.
    pub svc: Option<i64>,
    pub summary: Value,
    /// The save's text as the home holds it.
    pub text: String,
    /// The held waits (`w`).
    pub w: Value,
    /// The last change the save holds (`tn`).
    pub tn: i64,
    /// "on", "log" or "off".
    pub claims: String,
}

/// `didAnswer(f)`, or an act the home never answered.
#[derive(Debug, Clone, PartialEq)]
#[allow(clippy::large_enum_variant)] // one answer an act, never held in bulk
pub enum ActAnswer {
    /// `{ ok: true, set, own?, v?, pc?, cr? }`: the server's fields, and the rest as the home told them.
    Yes { set: Map<String, Value>, own: Option<Value>, v: Option<String>, pc: Option<Value>, cr: Option<Value> },
    /// `{ ok: false, why }`: the judge's words or a code ("offline", "timeout", ...).
    No { why: String },
}

/// What the session heard.
#[derive(Debug, Clone, PartialEq)]
pub enum HomeEvent {
    /// The hello's answer: the save handed over.
    Ready(Ready),
    /// Act `n`'s answer. `late` when it came after its timeout (keepLate).
    Did { n: i64, answer: ActAnswer, late: bool },
    /// A change the home told (`own`, or carried on a `did`/`ckd`): the session applies it in order.
    Change(Value),
    /// A checkpoint the home kept (`ckd`), and the server's fields it told (`onServerFields`).
    /// `answer` is the whole `ckd` frame, whose `locked`, `tradeHeld` and `tradeHeldWhy` the save loop reads
    /// (realmSaves.js:onTradeHeld, onLockedKeys).
    Checkpointed { n: i64, set: Option<Value>, answer: Value },
    /// A checkpoint the home did not keep: it waits on the device, and the next one carries it (`missed`).
    Missed { n: i64, why: String },
    /// The session ended for good, in the door's word.
    Lost(String),
    /// Lend `n` given: the record's lease and sequence for one act (`lent`).
    Lent { n: i64, lease: String, seq: i64 },
    /// Lend `n` refused (`no`), in the home's word.
    LendRefused { n: i64, why: String },
    /// A `q` ask's answer (`rolled`, `packed`): the whole frame, or None when its time ran out (`timeout`).
    Gained { q: i64, kind: &'static str, frame: Option<Value> },
    /// Lend `n`'s lease taken back (`back`), the record at `seq`.
    LendBack { n: i64, seq: Option<i64> },
    /// comeBack's hello found the home holding this page's save: the session goes on at the home's `seq`.
    Back { seq: i64 },
}

/// realmHome.js rollAnswer: the lists the stock answered, or why not.
#[derive(Debug, Clone, PartialEq)]
pub enum RollAnswer {
    /// `{ ok: true, seat, ls, os?, qy?, pa? }`.
    Yes {
        seat: Value,
        ls: Vec<Value>,
        os: Option<Vec<Value>>,
        terms: Option<(i64, i64)>,
    },
    No {
        why: String,
    },
}

/// rollAnswer(f).
pub fn roll_answer(f: &Value) -> RollAnswer {
    let Some(ls) = f["ls"].as_array().filter(|_| f["ok"] == json!(true)) else {
        return RollAnswer::No { why: f["why"].as_str().unwrap_or("refused").into() };
    };
    let terms = match (f["qy"].as_i64(), f["pa"].as_i64()) {
        (Some(qy), Some(pa)) => Some((qy, pa)),
        _ => None,
    };
    RollAnswer::Yes { seat: f["seat"].clone(), ls: ls.clone(), os: f["os"].as_array().cloned(), terms }
}

/// One act asked and not yet answered.
#[derive(Debug, Clone)]
struct Asked {
    n: i64,
    /// When its clock runs out (the page clock, ms).
    until: f64,
    /// askKept's act, its arguments and the asks so far, for asking again.
    k: String,
    a: Value,
    tries: u32,
    /// The `n` the act was first asked as: its answer is told by that number.
    first: i64,
}

/// An act askKept asks again once its backoff runs out.
#[derive(Debug, Clone)]
struct AskAgain {
    k: String,
    a: Value,
    tries: u32,
    at: f64,
    first: i64,
}

/// The act that timed out, until the home says whether it kept it (keepLate).
#[derive(Debug, Clone)]
struct Unresolved {
    n: i64,
    first: i64,
    next_ask: f64,
    wait: f64,
}

/// THE SESSION OVER A CHARACTER'S HOME (createHomeSession), its act channel.
#[derive(Debug)]
pub struct HomeSession {
    /// This page's mark (`newMark`), on each `do` and `last`.
    pub mark: String,
    reader: PartsReader,
    /// Whether the home said `ready`: acts go only then.
    pub ready: bool,
    pub seq: i64,
    act_n: i64,
    /// The last change applied (`ca`).
    pub ca: i64,
    asked: Option<Asked>,
    unresolved: Option<Unresolved>,
    /// The word the session ended on, once it did.
    pub lost: Option<String>,
    hello_until: Option<f64>,
    ck_n: i64,
    /// The checkpoint on its way: its number, when its answer is late, its job.
    running: Option<(i64, f64, CkJob)>,
    /// The newest checkpoint not yet sent (drain's `pending`).
    pending: Option<CkJob>,
    /// The last checkpoint the home kept, and the stamp of the save it holds.
    pub landed_n: i64,
    pub stamp: Option<(String, i64)>,
    /// A checkpoint not kept since the last one that was (`missed`).
    pub missed: bool,
    /// The lends asked (realmHome.js lendOnce `lendN`), and the one out, if any.
    pub lend_n: i64,
    pub lending: Option<i64>,
    /// When the lend out is given up unanswered (the page clock, ms); set by [`HomeSession::lend_at`].
    pub lend_until: Option<f64>,
    /// The asks that answer by `q` (realmHome.js gainN: roll, pack), each with its kind and clock.
    pub gain_n: i64,
    gains: Vec<(i64, &'static str, f64)>,
    /// comeBack: the socket dropped after a ready, and the session waits to say hello again.
    pub away: bool,
    again_ms: f64,
    again_at: Option<f64>,
    /// A hello on its way after a drop: its ready is a rejoin, not a boot.
    rejoining: bool,
    /// The newest checkpoint's text (`latest`), sent again to a home that holds less.
    latest: Option<CkJob>,
    again: Option<AskAgain>,
    /// The page's 0..1 draw for the next backoff (the caller's `rand`).
    pub jitter: f64,
}

/// One checkpoint: its stamped text, its summary, its number and the change it was told up to.
#[derive(Debug, Clone)]
struct CkJob {
    text: String,
    summary: Value,
    n: i64,
    ca: i64,
    again: bool,
}

impl HomeSession {
    pub fn new(mark: String) -> Self {
        HomeSession {
            mark,
            reader: PartsReader::default(),
            ready: false,
            seq: 0,
            act_n: 0,
            ca: 0,
            asked: None,
            unresolved: None,
            lost: None,
            hello_until: None,
            ck_n: 0,
            running: None,
            pending: None,
            landed_n: 0,
            stamp: None,
            missed: false,
            lend_n: 0,
            lending: None,
            lend_until: None,
            gain_n: 0,
            gains: Vec::new(),
            away: false,
            again_ms: HOME_AGAIN_MS,
            again_at: None,
            rejoining: false,
            latest: None,
            again: None,
            jitter: 0.5,
        }
    }

    /// realmHome.js lendOnce: ask the home for its lease for one act. The frame to send, with the lend's number; None
    /// while a lend is out or the home is not ready.
    pub fn lend(&mut self) -> Option<(i64, String)> {
        if !self.ready || self.lost.is_some() || self.lending.is_some() {
            return None;
        }
        self.lend_n += 1;
        self.lending = Some(self.lend_n);
        self.lend_until = None;
        Some((self.lend_n, stringify(&json!({ "t": "lend", "n": self.lend_n }))))
    }

    /// The lend's clock starts at `now`: unanswered by HOME_LEND_MS, [`HomeSession::tick`] answers it refused.
    pub fn lend_at(&mut self, now: f64) {
        self.lend_until = Some(now + HOME_LEND_MS);
    }

    /// realmHome.js roll: the stock of sources `s` (stockBook.js), `g` the character's gender. The frame and its `q`.
    pub fn roll(&mut self, s: Value, g: Option<&str>, now: f64) -> Option<(i64, String)> {
        let mut f = json!({ "t": "roll", "s": s });
        if let Some(g) = g {
            f["g"] = json!(g);
        }
        self.gain("rolled", f, now)
    }

    /// realmHome.js pack: pieces arrived (`as`), told with the count of the last checkpoint. The frame and its `q`.
    pub fn pack(&mut self, arrivals: Value, now: f64) -> Option<(i64, String)> {
        self.pack_parts(json!({ "as": arrivals }), now)
    }

    /// realmHome.js pack with every part the watch tells (`as`, `us`, `of`, `ws`), spread into the frame.
    pub fn pack_parts(&mut self, parts: Value, now: f64) -> Option<(i64, String)> {
        let mut f = json!({ "t": "pack", "n": self.ck_n });
        for (k, v) in parts.as_object().into_iter().flatten() {
            f[k] = v.clone();
        }
        self.gain("packed", f, now)
    }

    fn gain(&mut self, answer: &'static str, mut f: Value, now: f64) -> Option<(i64, String)> {
        if !self.ready || self.lost.is_some() {
            return None;
        }
        self.gain_n += 1;
        f["q"] = json!(self.gain_n);
        self.gains.push((self.gain_n, answer, now + HOME_ANSWER_MS));
        Some((self.gain_n, stringify(&f)))
    }

    /// The act under lend `n` is done, the record at `seq`: the lease given back (`acted`).
    pub fn acted(&mut self, n: i64, seq: i64) -> String {
        stringify(&json!({ "t": "acted", "n": n, "seq": seq }))
    }

    /// The hello once the socket opened (helloHome `onopen`); the home has HOME_ANSWER_MS to say `ready`.
    pub fn hello(&mut self, tok: &str, now: f64) -> String {
        self.hello_until = Some(now + HOME_ANSWER_MS);
        hello_frame(tok, (self.ca > 0).then_some(self.ca))
    }

    /// Whether an act may be asked now: the home holds the character, and none waits (realmActs.js doAct's one at a
    /// time, a timed-out one too).
    pub fn can_act(&self) -> bool {
        self.ready && self.lost.is_none() && self.asked.is_none() && self.unresolved.is_none() && self.again.is_none()
    }

    /// askKept's frame for act `k` with arguments `a`: `{ t: 'do', n, k, a, m }`. None while another waits or no
    /// home holds the character. `roomFor(k)` adds nothing for an act no mentor's level goes with.
    // shortcut: PUPIL_ACTS' room (`wr`, `ly`) is not added; upgrade with the practice door's acts.
    pub fn act(&mut self, k: &str, a: Value, now: f64) -> Option<(i64, String)> {
        if !self.can_act() {
            return None;
        }
        self.act_n += 1;
        let n = self.act_n;
        // a checkpoint ahead of the frame is answered first: the whole wait is ACT_WAIT_MAX_MS
        let wait = if self.running.is_some() { HOME_ANSWER_MS + ACT_ANSWER_MS } else { ACT_ANSWER_MS };
        let frame = stringify(&json!({ "t": "do", "n": n, "k": k, "a": a, "m": self.mark }));
        self.asked = Some(Asked { n, until: now + wait, k: k.into(), a, tries: 0, first: n });
        Some((n, frame))
    }

    /// askKept: an answer that can change by the next ask goes again after a backoff, ACT_RETRIES times at most;
    /// a timeout never does (it may have landed). Answers the event to tell, or None while it is asked again.
    fn kept(&mut self, asked: Asked, answer: ActAnswer, now: f64) -> Option<HomeEvent> {
        let again =
            matches!(&answer, ActAnswer::No { why } if why == "offline" || ACT_ASK_AGAIN.contains(&why.as_str()));
        if !again || self.lost.is_some() || asked.tries >= ACT_RETRIES {
            return Some(HomeEvent::Did { n: asked.first, answer, late: false });
        }
        let ms = ACT_RETRY_MS * f64::from(1u32 << asked.tries) * (0.75 + self.jitter / 2.0);
        self.again =
            Some(AskAgain { k: asked.k, a: asked.a, tries: asked.tries + 1, at: now + ms, first: asked.first });
        None
    }

    /// The act asked again (askKept's next turn): a new `n`, its frame, or an `offline` answer with no home to hear it.
    fn ask_again(&mut self, now: f64, ev: &mut Vec<HomeEvent>, out: &mut Vec<String>) {
        let Some(g) = self.again.take_if(|g| now >= g.at) else { return };
        self.act_n += 1;
        let n = self.act_n;
        let asked = Asked { n, until: now + ACT_ANSWER_MS, k: g.k, a: g.a, tries: g.tries, first: g.first };
        if !self.ready {
            ev.extend(self.kept(asked, ActAnswer::No { why: "offline".into() }, now));
            return;
        }
        out.push(stringify(&json!({ "t": "do", "n": n, "k": asked.k, "a": asked.a, "m": self.mark })));
        self.asked = Some(asked);
    }

    /// The newest checkpoint's stamped text and the stamp the home last held (`base`), for the device's copy.
    pub fn latest(&self) -> Option<(&str, Option<String>)> {
        let base = self.stamp.as_ref().map(|(m, n)| format!("{m}.{n}"));
        self.latest.as_ref().map(|j| (j.text.as_str(), base))
    }

    /// comeBack's next hello is due: the caller mints a token and opens the socket again. Clears the wait.
    pub fn again_due(&mut self, now: f64) -> bool {
        if !self.away || self.rejoining || self.lost.is_some() {
            return false;
        }
        let at = *self.again_at.get_or_insert(now + self.again_ms * (0.5 + self.jitter));
        if now < at {
            return false;
        }
        self.again_at = None;
        self.again_ms = (self.again_ms * 2.0).min(HOME_AGAIN_MAX_MS);
        self.rejoining = true;
        true
    }

    /// The session ends on `word` (a rejoin's token refused for good): the events to tell.
    pub fn end(&mut self, word: &str) -> Vec<HomeEvent> {
        let mut ev = Vec::new();
        self.lose(home_word(Some(word)), &mut ev);
        ev
    }

    /// A rejoin's token or socket failed short of a ready: the next hello waits its backoff.
    pub fn again_failed(&mut self) {
        self.rejoining = false;
        self.hello_until = None;
    }

    /// A checkpoint of the save (createHomeSession checkpoint, drain): stamped with this page's mark and count, sent
    /// in parts at once when none is on its way, else held as the newest; frames to send.
    pub fn checkpoint(&mut self, save: &Value, now: f64) -> Vec<String> {
        if self.lost.is_some() || !self.ready {
            return Vec::new();
        }
        self.ck_n += 1;
        let text = stamped_text(&stringify(save), &self.mark, self.ck_n);
        let job = CkJob { text, summary: summary_of(save), n: self.ck_n, ca: self.ca, again: false };
        self.latest = Some(job.clone());
        self.pending = Some(job);
        self.drain(now)
    }

    /// Whether a checkpoint is on its way or waits.
    pub fn saving(&self) -> bool {
        self.running.is_some() || self.pending.is_some()
    }

    /// drain: the pending checkpoint sent when none runs. `sendCk`'s head: `{ t: 'ck', n, ca, summary }`.
    // shortcut: practiceRoom's `wr`/`ly` are not added; upgrade with the practice door.
    fn drain(&mut self, now: f64) -> Vec<String> {
        if self.running.is_some() {
            return Vec::new();
        }
        let Some(job) = self.pending.take() else { return Vec::new() };
        let head = json!({ "t": "ck", "n": job.n, "ca": job.ca, "summary": job.summary });
        let frames = frames_of(&head, &job.text);
        self.running = Some((job.n, now + HOME_ANSWER_MS, job));
        frames
    }

    /// A `ckd` or a `no` for the running checkpoint (drain's answers); frames for the next.
    fn ck_answer(&mut self, f: &Value, ev: &mut Vec<HomeEvent>, now: f64) -> Vec<String> {
        let Some((n, _, job)) = self.running.take_if(|r| f["n"].as_i64() == Some(r.0)) else { return Vec::new() };
        if f["t"] == "ckd" {
            self.landed_n = self.landed_n.max(n);
            self.stamp = Some((self.mark.clone(), n));
            self.missed = false;
            let set = f["set"].is_object().then(|| f["set"].clone());
            ev.push(HomeEvent::Checkpointed { n, set, answer: f.clone() });
            return self.drain(now);
        }
        let why = f["why"].as_str().unwrap_or("server").to_string();
        match why.as_str() {
            // the home holds this one for now: it goes again with the next ask
            "held" => {
                self.pending.get_or_insert(job);
            }
            // the home lost a part on the way: the checkpoint goes again, once
            "parts" if !job.again => {
                self.pending.get_or_insert(CkJob { again: true, ..job });
                return self.drain(now);
            }
            "too-large" | "save" | "parts" | "leaving" => {}
            w => {
                self.lose(home_word(Some(w)), ev);
                return Vec::new();
            }
        }
        self.missed = true;
        ev.push(HomeEvent::Missed { n, why });
        Vec::new()
    }

    /// `askLast`'s frame: `{ t: 'last', m, n }`.
    fn last_frame(&self, n: i64) -> String {
        stringify(&json!({ "t": "last", "m": self.mark, "n": n }))
    }

    /// A text frame from the home (`onFrame`): the events it makes, and frames to send back.
    pub fn heard(&mut self, text: &str, now: f64) -> (Vec<HomeEvent>, Vec<String>) {
        let mut ev = Vec::new();
        let mut out = Vec::new();
        let Ok(f) = serde_json::from_str::<Value>(text) else { return (ev, out) };
        let Some(t) = f["t"].as_str() else { return (ev, out) };
        if !self.ready {
            if t == "no" && f["n"].is_null() || t == "lost" {
                self.lose(home_word(f["why"].as_str()), &mut ev);
            }
            if t != "ready" {
                return (ev, out);
            }
            let Some(text) = self.reader.take(&f) else { return (ev, out) };
            if self.rejoining {
                return self.back(&f, &text, now);
            }
            self.ready = true;
            self.hello_until = None;
            self.seq = f["seq"].as_i64().unwrap_or(0);
            let tn = f["tn"].as_i64().filter(|n| *n > 0).unwrap_or(0);
            self.ca = self.ca.max(tn);
            let claims = f["claims"].as_str().filter(|c| matches!(*c, "on" | "log")).unwrap_or("off");
            ev.push(HomeEvent::Ready(Ready {
                seq: self.seq,
                svc: f["svc"].as_i64(),
                summary: f["summary"].clone(),
                text,
                w: f["w"].clone(),
                tn,
                claims: claims.into(),
            }));
            return (ev, out);
        }
        let lend = self.lending.filter(|l| f["n"].as_i64() == Some(*l));
        match (t, lend) {
            ("lent", Some(n)) => match (f["lease"].as_str(), f["seq"].as_i64()) {
                (Some(lease), Some(seq)) => {
                    self.lend_until = None;
                    ev.push(HomeEvent::Lent { n, lease: lease.into(), seq });
                    return (ev, out);
                }
                _ => {
                    self.lending = None;
                    ev.push(HomeEvent::LendRefused { n, why: "server".into() });
                    return (ev, out);
                }
            },
            ("no", Some(n)) if self.running.as_ref().is_none_or(|r| r.0 != n) => {
                self.lending = None;
                ev.push(HomeEvent::LendRefused { n, why: home_word(f["why"].as_str()) });
                return (ev, out);
            }
            ("back", Some(n)) => {
                self.lending = None;
                let seq = f["seq"].as_i64();
                if let Some(s) = seq.filter(|s| *s > self.seq) {
                    self.seq = s;
                }
                ev.push(HomeEvent::LendBack { n, seq });
                return (ev, out);
            }
            _ => {}
        }
        // a change the home told, alone or carried on an answer (takeChange: in order, the caller places it)
        if let Some(at) = self.gains.iter().position(|(q, k, _)| *k == t && f["q"].as_i64() == Some(*q)) {
            let (q, kind, _) = self.gains.remove(at);
            ev.push(HomeEvent::Gained { q, kind, frame: Some(f) });
            return (ev, out);
        }
        if t == "own" && f["n"].is_i64() {
            self.change(&f, &mut ev);
        }
        if matches!(t, "ckd" | "did" | "gained") && f["own"].is_object() {
            self.change(&f["own"], &mut ev);
        }
        if matches!(t, "ckd" | "no") && f["n"].is_i64() {
            out = self.ck_answer(&f, &mut ev, now);
        }
        match t {
            "no" if f["n"].is_null() && f["why"] == "held" => {}
            "saved" => {
                if let Some(s) = f["seq"].as_i64().filter(|s| *s > self.seq) {
                    self.seq = s;
                }
            }
            "lost" => self.lose(home_word(f["why"].as_str()), &mut ev),
            // a `did` for this page: its mark, or none (the answer on the socket that asked)
            "did" if f["m"].is_null() || f["m"].as_str() == Some(self.mark.as_str()) => {
                let n = f["n"].as_i64().unwrap_or(-1);
                if let Some(a) = self.asked.take_if(|a| a.n == n) {
                    ev.extend(self.kept(a, did_answer(&f), now));
                } else if let Some(u) = self.unresolved.take_if(|u| u.n == n) {
                    ev.push(HomeEvent::Did { n: u.first, answer: did_answer(&f), late: true });
                }
            }
            _ => {}
        }
        (ev, out)
    }

    /// hello's rejoin: the home's save must be this page's, or the one it held when this page last heard it, with no
    /// service move since; else the character moved on without this page (`seq`).
    fn back(&mut self, f: &Value, text: &str, now: f64) -> (Vec<HomeEvent>, Vec<String>) {
        let (mut ev, mut out) = (Vec::new(), Vec::new());
        self.rejoining = false;
        self.hello_until = None;
        let s = stamp_in(text);
        let seq = f["seq"].as_i64().unwrap_or(0);
        let ours = s.as_ref().is_some_and(|(m, n)| *m == self.mark && *n <= self.ck_n);
        let moved = f["svc"].as_i64().is_some_and(|v| v > self.seq);
        if moved || (!ours && !(s == self.stamp && (s.is_some() || seq == self.seq))) {
            self.lose("seq".into(), &mut ev);
            return (ev, out);
        }
        let behind = s != self.stamp;
        self.seq = seq;
        self.stamp = s;
        self.again_ms = HOME_AGAIN_MS;
        self.away = false;
        self.ready = true;
        if let Some(u) = &self.unresolved {
            out.push(self.last_frame(u.n));
        }
        if behind && self.pending.is_none() {
            self.pending = self.latest.clone();
        }
        out.extend(self.drain(now));
        ev.push(HomeEvent::Back { seq });
        (ev, out)
    }

    fn change(&mut self, ch: &Value, ev: &mut Vec<HomeEvent>) {
        if let Some(n) = ch["n"].as_i64().filter(|n| *n > self.ca) {
            self.ca = n;
            if ch["all"] != json!(true) {
                ev.push(HomeEvent::Change(ch.clone()));
            }
        }
    }

    fn lose(&mut self, why: String, ev: &mut Vec<HomeEvent>) {
        if self.lost.is_some() {
            return;
        }
        self.lost = Some(why.clone());
        self.asked = None;
        self.away = false;
        self.again = None;
        self.unresolved = None;
        ev.push(HomeEvent::Lost(why));
    }

    /// The socket closed (attach's close): the code's word, and an act that waited answered `offline`.
    pub fn closed(&mut self, code: u16, why: Option<&str>) -> Vec<HomeEvent> {
        self.closed_at(code, why, f64::NAN)
    }

    /// [`HomeSession::closed`] at `now`: a socket that drops after a ready comes back (comeBack); the home's own
    /// closes, and a drop before the first ready, end the session.
    pub fn closed_at(&mut self, code: u16, why: Option<&str>, now: f64) -> Vec<HomeEvent> {
        let mut ev = Vec::new();
        let word = match code {
            HOME_CLOSE_LOST => Some(home_word(Some(why.unwrap_or("stale")))),
            HOME_CLOSE_REPLACED => Some("lease".into()),
            HOME_CLOSE_REFUSED => Some(home_word(Some(why.unwrap_or("token")))),
            _ => None,
        };
        let booted = self.ready || self.away;
        if let Some(a) = self.asked.take() {
            let t = if now.is_nan() { 0.0 } else { now };
            ev.extend(self.kept(a, ActAnswer::No { why: "offline".into() }, t));
        }
        match word {
            Some(w) => self.lose(w, &mut ev),
            None if booted && !now.is_nan() => {
                self.ready = false;
                self.away = true;
                self.rejoining = false;
                self.hello_until = None;
                self.reader = PartsReader::default();
                // the checkpoint on its way went with the socket: it waits on the device, and goes on the return
                if let Some((n, _, job)) = self.running.take() {
                    self.missed = true;
                    self.pending.get_or_insert(job);
                    ev.push(HomeEvent::Missed { n, why: "offline".into() });
                }
            }
            None => self.lose("offline".into(), &mut ev),
        }
        ev
    }

    /// The clocks (`now` the page clock, ms): a hello unanswered, an act timed out (answered `timeout`, then `last`
    /// asked on a backoff until its late `did`).
    pub fn tick(&mut self, now: f64) -> (Vec<HomeEvent>, Vec<String>) {
        let (mut ev, mut out): (Vec<HomeEvent>, Vec<String>) = (Vec::new(), Vec::new());
        let (late, kept): (Vec<_>, Vec<_>) = self.gains.drain(..).partition(|(_, _, until)| now >= *until);
        self.gains = kept;
        ev.extend(late.into_iter().map(|(q, kind, _)| HomeEvent::Gained { q, kind, frame: None }));
        if let (Some(n), Some(_)) = (self.lending, self.lend_until.filter(|u| now >= *u)) {
            (self.lending, self.lend_until) = (None, None);
            ev.push(HomeEvent::LendRefused { n, why: "offline".into() });
        }
        if self.hello_until.is_some_and(|u| now >= u) {
            self.hello_until = None;
            if self.rejoining {
                self.again_failed();
            } else {
                self.lose("offline".into(), &mut ev);
            }
        }
        self.ask_again(now, &mut ev, &mut out);
        // no answer: it waits on the device, and the next checkpoint carries it
        if let Some((n, _, _)) = self.running.take_if(|r| now >= r.1) {
            self.missed = true;
            ev.push(HomeEvent::Missed { n, why: "offline".into() });
            out.extend(self.drain(now));
        }
        if let Some(a) = self.asked.take_if(|a| now >= a.until) {
            let n = a.n;
            ev.push(HomeEvent::Did { n: a.first, answer: ActAnswer::No { why: "timeout".into() }, late: false });
            self.unresolved = Some(Unresolved { n, next_ask: now, wait: ACT_RETRY_MS, first: a.first });
        }
        if let Some(u) = self.unresolved.as_mut().filter(|u| now >= u.next_ask) {
            let n = u.n;
            u.next_ask = now + u.wait;
            u.wait = (u.wait * 2.0).min(HOME_AGAIN_MAX_MS);
            out.push(self.last_frame(n));
        }
        (ev, out)
    }
}

/// `REALM_UNSENT_PACK_OVER`: a copy longer than this (UTF-16 units) is kept packed.
pub const UNSENT_PACK_OVER: usize = 512 * 1024;
/// `REALM_UNSENT_PACKED`: a packed copy's head.
pub const UNSENT_PACKED: &str = "gzip64:";
/// `REALM_STRANDED_PREFIX`: a copy set aside, played on elsewhere since.
pub const STRANDED_PREFIX: &str = "dagger.realm.stranded.";

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn crc32(bytes: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in bytes {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// `packUnsent`: the text gzipped, then base64, behind UNSENT_PACKED.
pub fn pack_unsent(text: &str) -> String {
    let mut gz = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];
    gz.extend(miniz_oxide::deflate::compress_to_vec(text.as_bytes(), 6));
    gz.extend(crc32(text.as_bytes()).to_le_bytes());
    gz.extend((text.len() as u32).to_le_bytes());
    let mut out = String::from(UNSENT_PACKED);
    for ch in gz.chunks(3) {
        let n =
            (u32::from(ch[0]) << 16) | (u32::from(*ch.get(1).unwrap_or(&0)) << 8) | u32::from(*ch.get(2).unwrap_or(&0));
        for i in 0..4 {
            out.push(if i <= ch.len() { B64[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

/// `unpackUnsent`: a packed copy's text, or None.
pub fn unpack_unsent(kept: &str) -> Option<String> {
    let b64 = kept.strip_prefix(UNSENT_PACKED)?.trim_end_matches('=');
    let mut bytes = Vec::with_capacity(b64.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in b64.bytes() {
        acc = (acc << 6) | B64.iter().position(|&b| b == c)? as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((acc >> bits) as u8);
        }
    }
    // the gzip member: a 10-byte head (no optional fields from a page), the deflate, crc32, size
    if bytes.len() < 18 || bytes[0..3] != [0x1f, 0x8b, 8] || bytes[3] != 0 {
        return None;
    }
    let raw = miniz_oxide::inflate::decompress_to_vec(&bytes[10..bytes.len() - 8]).ok()?;
    let text = String::from_utf8(raw).ok()?;
    let crc = u32::from_le_bytes(bytes[bytes.len() - 8..bytes.len() - 4].try_into().ok()?);
    (crc == crc32(text.as_bytes())).then_some(text)
}

/// The device's copy of a save the home has not kept (RESCUE-SAVE), under realmSaves.js's keys: `keepUnsent`,
/// `readUnsent`, `forgetUnsent`, `claimUnsent`, `strandUnsent`. A copy past UNSENT_PACK_OVER is kept packed.
// shortcut: a stranded copy is not yielded for room (`setYieldingStranded`); upgrade when a device runs short.
pub struct HomeCopy {
    pub storage: std::sync::Arc<dyn crate::identity::Storage>,
    pub id: String,
}

/// `readUnsent`'s record.
#[derive(Debug, Clone, PartialEq)]
pub struct Kept {
    pub seq: i64,
    pub text: String,
    pub missed: bool,
    pub base: Option<String>,
}

impl HomeCopy {
    fn key(&self, tail: &str) -> String {
        format!("{UNSENT_PREFIX}{}{tail}", self.id)
    }
    /// `keepUnsent`: false when the device kept nothing, or another page holds the copy.
    pub fn keep(&self, seq: i64, text: &str, lease: &str, missed: bool, base: Option<&str>, at: f64) -> bool {
        let st = &self.storage;
        if seq < 1 || text.is_empty() || st.get(&self.key(".lease")).is_some_and(|o| !lease.is_empty() && o != lease) {
            return false;
        }
        let prev = st.get(&self.key(".at"));
        st.remove(&self.key(".at"));
        let packed = (text.encode_utf16().count() > UNSENT_PACK_OVER).then(|| pack_unsent(text));
        if !st.set(&self.key(""), packed.as_deref().unwrap_or(text)) {
            match prev {
                Some(p) => st.set(&self.key(".at"), &p),
                None => self.forget(),
            };
            return false;
        }
        let mut rec = serde_json::Map::new();
        rec.insert("seq".into(), seq.into());
        rec.insert("at".into(), json!(at));
        if !lease.is_empty() {
            rec.insert("lease".into(), lease.into());
        }
        if missed {
            rec.insert("missed".into(), true.into());
        }
        if let Some(b) = base.filter(|b| !b.is_empty()) {
            rec.insert("base".into(), b.into());
        }
        st.set(&self.key(".at"), &stringify(&Value::Object(rec))) || {
            self.forget();
            false
        }
    }
    /// `readUnsent`: None for no copy, or a packed one this client cannot open.
    pub fn read(&self) -> Option<Kept> {
        let at: Value = serde_json::from_str(&self.storage.get(&self.key(".at"))?).ok()?;
        let kept = self.storage.get(&self.key("")).filter(|t| !t.is_empty())?;
        let text = if kept.starts_with(UNSENT_PACKED) { unpack_unsent(&kept)? } else { kept };
        Some(Kept {
            seq: at["seq"].as_i64()?,
            text,
            missed: at["missed"] == json!(true),
            base: at["base"].as_str().filter(|b| !b.is_empty()).map(str::to_string),
        })
    }
    /// `forgetUnsent`.
    pub fn forget(&self) -> bool {
        self.storage.remove(&self.key(".at"));
        self.storage.remove(&self.key(""))
    }
    /// `strandUnsent`: the copy set aside under the stranded keys (the Online door can recover it), then forgotten.
    pub fn strand(&self, record_seq: i64, now_ms: f64) -> bool {
        let st = &self.storage;
        let sk = format!("{STRANDED_PREFIX}{}", self.id);
        let rec: Option<Value> = st.get(&self.key(".at")).and_then(|r| serde_json::from_str(&r).ok());
        let text = st.get(&self.key("")).filter(|t| !t.is_empty());
        let kept = match (rec.filter(|r| r["seq"].is_i64()), text) {
            (Some(r), Some(t)) => {
                st.remove(&format!("{sk}.at"));
                st.remove(&sk);
                let at = r["at"].as_f64().map_or(Value::Null, |a| json!(a));
                let player = r["player"].as_str().map_or(Value::Null, |p| json!(p));
                let meta = json!({ "seq": r["seq"], "recordSeq": record_seq, "at": at, "strandedAt": now_ms, "player": player });
                st.set(&sk, &t) && st.set(&format!("{sk}.at"), &stringify(&meta))
            }
            _ => false,
        };
        self.forget();
        kept
    }

    /// `claimUnsent`: the copy is this page's.
    pub fn claim(&self, lease: &str) {
        if !lease.is_empty() && !self.storage.set(&self.key(".lease"), lease) {
            self.storage.remove(&self.key(".lease"));
        }
    }
}

/// `stampOf(word)`: a stamp's `mark.n`, or None.
pub fn stamp_of(word: Option<&str>) -> Option<(String, i64)> {
    let (mark, n) = word?.split_once('.')?;
    (mark.len() == 16 && mark.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))).then_some(())?;
    Some((mark.to_string(), n.parse().ok()?))
}

/// `didAnswer(f)`.
pub fn did_answer(f: &Value) -> ActAnswer {
    if f["ok"] == json!(true) {
        let obj = |v: &Value| v.is_object().then(|| v.clone());
        ActAnswer::Yes {
            set: f["set"].as_object().cloned().unwrap_or_default(),
            own: obj(&f["own"]),
            v: f["v"].as_str().map(str::to_string),
            pc: obj(&f["pc"]),
            cr: obj(&f["cr"]),
        }
    } else {
        ActAnswer::No { why: f["why"].as_str().unwrap_or("refused").to_string() }
    }
}

/// The level-up act's arguments as realmActs.js doAct sends them (`{ to, s }`, levelUpAct.js).
pub fn level_up_args(to: i64, spread: &[i32; 8]) -> Value {
    json!({ "to": to, "s": spread })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ready(s: &mut HomeSession) {
        let r = json!({"t":"ready","seq":1,"svc":null,"summary":null,"tn":0,"i":0,"of":1,"d":"{\"level\":1}"});
        let (ev, _) = s.heard(&r.to_string(), 0.0);
        assert!(matches!(&ev[0], HomeEvent::Ready(r) if r.text == "{\"level\":1}"));
    }

    #[test]
    fn the_frames_are_the_pages_bytes() {
        assert_eq!(hello_frame("v1.x", None), r#"{"t":"hello","tok":"v1.x","hv":2}"#);
        assert_eq!(hello_frame("v1.x", Some(3)), r#"{"t":"hello","tok":"v1.x","hv":2,"ca":3}"#);
        let mut s = HomeSession::new("0123456789abcdef".into());
        assert!(s.act("levelUp", json!({}), 0.0).is_none());
        ready(&mut s);
        let (n, f) = s.act("levelUp", level_up_args(2, &[5, 0, 0, 0, 0, 0, 0, 0]), 0.0).unwrap();
        assert_eq!(n, 1);
        assert_eq!(f, r#"{"t":"do","n":1,"k":"levelUp","a":{"to":2,"s":[5,0,0,0,0,0,0,0]},"m":"0123456789abcdef"}"#);
        assert!(s.act("levelUp", json!({}), 0.0).is_none(), "one act at a time");
    }

    #[test]
    fn a_did_answers_its_act_and_a_timeout_asks_last() {
        let mut s = HomeSession::new("0123456789abcdef".into());
        ready(&mut s);
        s.act("levelUp", json!({}), 0.0);
        let (ev, _) = s.heard(r#"{"t":"did","n":1,"m":"ffffffffffffffff","ok":true,"set":{}}"#, 0.0);
        assert!(ev.is_empty(), "another page's did");
        let (ev, _) = s.heard(r#"{"t":"did","n":1,"m":"0123456789abcdef","ok":true,"set":{"level":2}}"#, 0.0);
        assert!(
            matches!(&ev[0], HomeEvent::Did { n: 1, answer: ActAnswer::Yes { set, .. }, late: false } if set["level"] == 2)
        );
        s.act("levelUp", json!({}), 0.0);
        let (ev, out) = s.tick(ACT_ANSWER_MS);
        assert!(matches!(&ev[0], HomeEvent::Did { answer: ActAnswer::No { why }, .. } if why == "timeout"));
        assert_eq!(out, vec![r#"{"t":"last","m":"0123456789abcdef","n":2}"#.to_string()]);
        assert!(!s.can_act());
        let (ev, _) = s.heard(r#"{"t":"did","n":2,"ok":false,"why":"No level is owed yet."}"#, 0.0);
        assert!(matches!(&ev[0], HomeEvent::Did { late: true, .. }));
        assert!(s.can_act());
    }

    #[test]
    fn a_checkpoint_goes_stamped_in_parts_and_the_next_waits_for_its_answer() {
        let mut s = HomeSession::new("0123456789abcdef".into());
        ready(&mut s);
        let save = json!({"level": 2, "race": "Breton"});
        let f = s.checkpoint(&save, 0.0);
        assert_eq!(f, vec![r#"{"t":"ck","n":1,"ca":0,"summary":{"level":2,"className":null,"race":"Breton","gender":"male","face":null},"i":0,"of":1,"d":"{\"level\":2,\"race\":\"Breton\",\"realmCk\":\"0123456789abcdef.1\"}"}"#.to_string()]);
        assert!(s.checkpoint(&save, 0.0).is_empty(), "one on its way at a time");
        let (ev, out) = s.heard(r#"{"t":"ckd","n":1,"set":{"held":{}}}"#, 0.0);
        assert!(matches!(&ev[0], HomeEvent::Checkpointed { n: 1, set: Some(_), .. }));
        assert!(out[0].starts_with(r#"{"t":"ck","n":2,"#), "the newest went next");
        let (ev, out) = s.heard(r#"{"t":"no","n":2,"why":"parts"}"#, 0.0);
        assert!(ev.is_empty() && out[0].starts_with(r#"{"t":"ck","n":2,"#), "a part lost goes again once");
        let (ev, _) = s.heard(r#"{"t":"no","n":2,"why":"parts"}"#, 0.0);
        assert!(matches!(&ev[0], HomeEvent::Missed { n: 2, .. }) && s.missed);
        assert_eq!(s.stamp, Some(("0123456789abcdef".into(), 1)));
        assert_eq!(frames_of(&json!({"t":"ck"}), &"a".repeat(HOME_PART_CHARS + 1)).len(), 2);
        assert_eq!(stamp_in(&stamped_text("{}", "0123456789abcdef", 7)), Some(("0123456789abcdef".into(), 7)));
    }

    #[test]
    fn parts_come_back_together_and_words_read_as_the_door_says() {
        let mut r = PartsReader::default();
        assert_eq!(r.take(&json!({"i":0,"of":2,"d":"ab"})), None);
        assert_eq!(r.take(&json!({"i":1,"of":2,"d":"c"})), Some("abc".into()));
        assert_eq!(r.take(&json!({"i":1,"of":2,"d":"c"})), None);
        assert_eq!(r.why, Some("parts"));
        assert_eq!(home_word(Some("replaced")), "lease");
        assert_eq!(home_word(None), "server");
        let mut s = HomeSession::new("0123456789abcdef".into());
        ready(&mut s);
        assert_eq!(s.closed(HOME_CLOSE_LOST, None), vec![HomeEvent::Lost("lease".into())]);
    }

    #[test]
    fn a_roll_and_a_pack_are_answered_by_their_q() {
        let mut h = HomeSession::new("m".into());
        ready(&mut h);
        let (q, f) = h.roll(json!([{"k": "shelf", "i": 0, "bt": 7}]), Some("male"), 0.0).unwrap();
        assert!(f.contains("\"roll\"") && f.contains("\"g\":\"male\""));
        let (ev, _) =
            h.heard(&format!("{{\"t\":\"rolled\",\"q\":{q},\"ok\":true,\"ls\":[[]],\"qy\":12,\"pa\":1000}}"), 1.0);
        assert!(matches!(&ev[..], [HomeEvent::Gained { kind: "rolled", frame: Some(_), .. }]));
        let (_, _) = h.pack(json!([]), 2.0).unwrap();
        let (ev, _) = h.tick(2.0 + HOME_ANSWER_MS);
        assert!(ev.iter().any(|e| matches!(e, HomeEvent::Gained { kind: "packed", frame: None, .. })));
    }

    #[test]
    fn a_lend_is_asked_given_and_taken_back() {
        let mut h = HomeSession::new("m".into());
        assert!(h.lend().is_none(), "no lend before ready");
        h.ready = true;
        let (n, frame) = h.lend().unwrap();
        assert!(frame.contains("\"lend\""));
        assert!(h.lend().is_none(), "one lend at a time");
        let (ev, _) = h.heard(&format!("{{\"t\":\"lent\",\"n\":{n},\"lease\":\"L\",\"seq\":4}}"), 0.0);
        assert!(matches!(&ev[..], [HomeEvent::Lent { lease, seq: 4, .. }] if lease == "L"));
        assert!(h.acted(n, 5).contains("\"acted\""));
        let (ev, _) = h.heard(&format!("{{\"t\":\"back\",\"n\":{n},\"seq\":5}}"), 0.0);
        assert!(matches!(&ev[..], [HomeEvent::LendBack { seq: Some(5), .. }]));
        assert_eq!(h.seq, 5);
        assert!(h.lend().is_some(), "the next lend may go");
    }

    #[test]
    fn a_dropped_socket_comes_back_and_the_checkpoint_goes_again() {
        let mut s = HomeSession::new("0123456789abcdef".into());
        ready(&mut s);
        let save = json!({"level": 2});
        assert_eq!(s.checkpoint(&save, 0.0).len(), 1);
        let ev = s.closed_at(1006, None, 10.0);
        assert!(matches!(&ev[0], HomeEvent::Missed { n: 1, .. }) && s.away && s.lost.is_none());
        assert!(!s.again_due(10.0), "the first wait is HOME_AGAIN_MS");
        assert!(s.again_due(10.0 + HOME_AGAIN_MS));
        let _ = s.hello("v1.t", 1_100.0);
        // the home still holds the boot's unstamped save: this page's, so the session goes on and sends the newest
        let r = json!({"t":"ready","seq":1,"tn":0,"i":0,"of":1,"d":"{\"level\":1}"});
        let (ev, out) = s.heard(&r.to_string(), 1_200.0);
        assert!(matches!(&ev[0], HomeEvent::Back { seq: 1 }) && s.ready && !s.away);
        assert!(out[0].starts_with(r#"{"t":"ck","n":1,"#), "the missed checkpoint went on the return");
    }

    #[test]
    fn a_rejoin_to_a_save_another_page_stamped_is_lost() {
        let mut s = HomeSession::new("0123456789abcdef".into());
        ready(&mut s);
        s.closed_at(1006, None, 0.0);
        assert!(!s.again_due(0.0) && s.again_due(5_000.0));
        let d = stringify(&json!({"level": 3, "realmCk": "fedcba9876543210.4"}));
        let r = json!({"t":"ready","seq":2,"tn":0,"i":0,"of":1,"d":d});
        let (ev, _) = s.heard(&r.to_string(), 5_000.0);
        assert!(matches!(&ev[0], HomeEvent::Lost(w) if w == "seq"));
    }

    #[test]
    fn an_act_refused_for_now_is_asked_again_and_a_timeout_is_not() {
        let mut s = HomeSession::new("0123456789abcdef".into());
        ready(&mut s);
        s.jitter = 0.5;
        let (n, _) = s.act("levelUp", json!({"to": 2}), 0.0).unwrap();
        let (ev, _) =
            s.heard(&format!(r#"{{"t":"did","n":{n},"ok":false,"why":"busy","m":"0123456789abcdef"}}"#), 10.0);
        assert!(ev.is_empty() && !s.can_act(), "busy: asked again after the backoff");
        let (_, out) = s.tick(10.0 + ACT_RETRY_MS);
        assert_eq!(out, vec![r#"{"t":"do","n":2,"k":"levelUp","a":{"to":2},"m":"0123456789abcdef"}"#.to_string()]);
        let (ev, _) = s.tick(20_000.0);
        assert!(
            matches!(&ev[0], HomeEvent::Did { n: 1, answer: ActAnswer::No { why }, .. } if why == "timeout"),
            "told as first asked"
        );
    }

    #[test]
    fn the_device_copy_keeps_reads_and_forgets() {
        let st = std::sync::Arc::new(crate::identity::MemStorage::default());
        let c = HomeCopy { storage: st.clone(), id: "c1".into() };
        assert!(c.keep(3, "{\"level\":2}", "0123456789abcdef", true, Some("0123456789abcdef.2"), 7.0));
        assert_eq!(
            crate::identity::Storage::get(&*st, "dagger.realm.unsent.c1.at").unwrap(),
            r#"{"seq":3,"at":7,"lease":"0123456789abcdef","missed":true,"base":"0123456789abcdef.2"}"#
        );
        assert_eq!(
            c.read().unwrap(),
            Kept { seq: 3, text: "{\"level\":2}".into(), missed: true, base: Some("0123456789abcdef.2".into()) }
        );
        c.claim("fedcba9876543210");
        assert!(!c.keep(4, "{}", "0123456789abcdef", false, None, 8.0), "another page holds the copy");
        c.forget();
        assert!(c.read().is_none());
        assert_eq!(stamp_of(Some("0123456789abcdef.2")), Some(("0123456789abcdef".into(), 2)));
    }

    #[test]
    fn a_large_copy_is_packed_and_read_back() {
        let st = std::sync::Arc::new(crate::identity::MemStorage::default());
        let c = HomeCopy { storage: st.clone(), id: "c2".into() };
        let big = format!("{{\"note\":\"{}\"}}", "ab".repeat(UNSENT_PACK_OVER / 2 + 10));
        assert!(c.keep(2, &big, "", false, None, 1.0));
        assert!(crate::identity::Storage::get(&*st, "dagger.realm.unsent.c2").unwrap().starts_with("gzip64:"));
        assert_eq!(c.read().unwrap().text, big);
        assert_eq!(unpack_unsent(&pack_unsent("héllo")).as_deref(), Some("héllo"));
        // a gzip64 of "hi" from another gzip writer (its head and level differ)
        assert_eq!(unpack_unsent("gzip64:H4sIAAAAAAAC/8vIBACsKpPYAgAAAA==").as_deref(), Some("hi"));
        assert!(c.strand(9, 5.0) && c.read().is_none());
        let meta = crate::identity::Storage::get(&*st, "dagger.realm.stranded.c2.at").unwrap();
        assert_eq!(meta, r#"{"seq":2,"recordSeq":9,"at":1,"strandedAt":5,"player":null}"#);
    }

    #[test]
    fn the_line_holds_the_told_wait() {
        assert_eq!(line_hold_ms(Some(5_000), 0.0), 5_000.0);
        assert_eq!(line_hold_ms(Some(5_000), 1.0), 5_500.0);
        assert_eq!(line_hold_ms(None, 0.5), 1_050.0);
        assert_eq!(line_hold_ms(Some(90_000), 1.0), 30_000.0);
    }
}
