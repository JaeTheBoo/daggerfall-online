//! The letterbox as the client sees it (`src/net/mail.js`): a letter's shape as the box keeps it, the words the box
//! says, and the box itself as a state machine without I/O. The routes are `dfo_net`'s (`inboxCall`, `readCall`,
//! `sendCall`, `deleteCall`); the host sends them when a method here says so and hands the answer back, the call's
//! `{ ok, data, error }` as a JSON value.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use crate::js::{floor, js_len, js_slice, max as js_max, safe_int};

/// How often the host looks at the box, in ms.
pub const MAIL_POLL_MS: f64 = 3.0 * 60.0 * 1000.0;
/// `src/net/letterLaw.js` LETTER_SUBJECT_MAX, in UTF-16 units.
pub const LETTER_SUBJECT_MAX: usize = 60;
/// `src/net/letterLaw.js` LETTER_BODY_MAX, in UTF-16 units.
pub const LETTER_BODY_MAX: usize = 800;
/// `src/net/letterLaw.js` LETTERS_INBOX_MAX.
pub const LETTERS_INBOX_MAX: f64 = 50.0;
/// `src/net/identityToken.js` GLYPHS_MAX: the most glyphs a badge carries.
pub const GLYPHS_MAX: usize = 34;

/// A letter's head as the box keeps it: who, their badge, what about, when, whether opened.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LetterHead {
    pub id: String,
    pub from: String,
    pub title: Option<String>,
    pub glyphs: Vec<String>,
    pub subject: String,
    pub sent_at: f64,
    pub read: bool,
}

/// A whole letter: its head and its words.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Letter {
    #[serde(flatten)]
    pub head: LetterHead,
    pub body: String,
}

fn text(v: Option<&Value>, max: usize) -> Option<String> {
    v.and_then(Value::as_str).filter(|s| js_len(s) <= max).map(str::to_string)
}

/// `LETTER_ID_RE`: 16-40 of `[A-Za-z0-9_-]`.
pub fn letter_id_ok(s: &str) -> bool {
    (16..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// `letterHead`: a letter's head, or `None` for one that is not a letter's shape. An empty sender or subject is none.
pub fn letter_head(l: &Value) -> Option<LetterHead> {
    let id = l.get("id")?.as_str().filter(|id| letter_id_ok(id))?;
    let from = text(l.get("from"), 64).filter(|s| !s.is_empty())?;
    let subject = text(l.get("subject"), LETTER_SUBJECT_MAX).filter(|s| !s.is_empty())?;
    let sent_at = l.get("sentAt").and_then(Value::as_f64).filter(|v| safe_int(*v) && *v > 0.0)?;
    let glyphs = match l.get("glyphs") {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).take(GLYPHS_MAX).map(str::to_string).collect(),
        _ => Vec::new(),
    };
    Some(LetterHead {
        id: id.to_string(),
        from,
        title: text(l.get("title"), 64),
        glyphs,
        subject,
        sent_at,
        read: l.get("read") == Some(&Value::Bool(true)),
    })
}

/// `letterWhole`: a whole letter (read now), or `None`. An empty body is none.
pub fn letter_whole(l: &Value) -> Option<Letter> {
    let mut head = letter_head(l)?;
    let body = text(l.get("body"), LETTER_BODY_MAX).filter(|s| !s.is_empty())?;
    head.read = true;
    Some(Letter { head, body })
}

// shortcut: private copy of src/net/social.js:agoLadder (dfo-society's ago_ladder), dedupe when a shared text crate exists
/// `src/net/social.js` agoLadder: how long ago, in the friends list's words.
fn ago_ladder(ms: f64) -> String {
    let ago = js_max(0.0, ms);
    let (min, hour) = (60_000.0, 3_600_000.0);
    let (day, week) = (24.0 * hour, 7.0 * 24.0 * hour);
    let n = |d: f64| crate::js::num_text(floor(ago / d));
    if ago < min {
        "just now".into()
    } else if ago < hour {
        format!("{} min ago", n(min))
    } else if ago < day {
        format!("{} h ago", n(hour))
    } else if ago < 2.0 * day {
        "yesterday".into()
    } else if ago < week * 2.0 {
        format!("{} days ago", n(day))
    } else if ago < 365.0 * day {
        format!("{} weeks ago", n(week))
    } else {
        "long ago".into()
    }
}

/// `letterAgeText`: how long ago a letter was sent.
pub fn letter_age_text(sent_at_s: f64, now_ms: f64) -> String {
    ago_ladder(now_ms - sent_at_s * 1000.0)
}

/// `replySubject`: "Re: " once, within the bound.
pub fn reply_subject(subject: Option<&str>) -> String {
    let mut rest = subject.unwrap_or("");
    // /^(re:\s*)+/i
    loop {
        let lower = rest.get(..3).map(str::to_ascii_lowercase);
        if lower.as_deref() != Some("re:") {
            break;
        }
        rest = rest[3..].trim_start_matches(crate::market::is_js_space);
    }
    let s = format!("Re: {rest}");
    if js_len(&s) <= LETTER_SUBJECT_MAX {
        s
    } else {
        js_slice(&s, LETTER_SUBJECT_MAX)
    }
}

/// What a look tells the host's chat: letters that were not there before, or, on a sitting's first look, how many
/// wait unread.
#[derive(Clone, Debug, PartialEq)]
pub enum MailEvent {
    New(Vec<LetterHead>),
    Waiting(f64),
}

/// `mailNoticeText`: the chat's line when a look finds letters.
pub fn mail_notice_text(event: &MailEvent) -> String {
    match event {
        MailEvent::New(ls) if ls.len() == 1 => {
            format!("A letter from {}: \"{}\". Open Social, then Letters.", ls[0].from, ls[0].subject)
        }
        MailEvent::New(ls) => format!("{} new letters. Open Social, then Letters.", ls.len()),
        MailEvent::Waiting(n) => {
            format!(
                "You have {} unread letter{}. Open Social, then Letters.",
                crate::js::num_text(*n),
                if *n == 1.0 { "" } else { "s" }
            )
        }
    }
}

/// What the Letters tab draws its top from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MailState {
    Unknown,
    SignedOut,
    Guest,
    Ready,
    Error,
}

/// What an answer did: whether it was good, its refusal, the letters it found new, the chat's event, and whether the
/// host must forget the session (`auth`: src/net/accountClient.js forgetSession).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Taken {
    pub ok: bool,
    pub error: Option<String>,
    pub fresh: Vec<LetterHead>,
    pub event: Option<MailEvent>,
    pub forget_session: bool,
}

/// What opening a letter needs: this sitting's copy, nothing (signed out), or the read call.
#[derive(Clone, Debug, PartialEq)]
pub enum OpenStart {
    Kept(Letter),
    SignedOut,
    Ask,
}

/// One player's letterbox, as this client last saw it (`MailBox`). `version` moves on every change.
#[derive(Clone, Debug, PartialEq)]
pub struct MailBox {
    pub state: MailState,
    pub error: Option<String>,
    pub letters: Vec<LetterHead>,
    pub unread: f64,
    pub max: f64,
    /// The whole letters opened this sitting, by id.
    pub opened: HashMap<String, Letter>,
    pub version: u64,
    /// When the box was last looked at (ms); 0 never.
    pub at: f64,
    /// The ids the last look saw; `None` until the first, which announces differently.
    pub known: Option<HashSet<String>>,
    /// A look is out.
    pub looking: bool,
}

impl Default for MailBox {
    fn default() -> Self {
        MailBox {
            state: MailState::Unknown,
            error: None,
            letters: Vec::new(),
            unread: 0.0,
            max: LETTERS_INBOX_MAX,
            opened: HashMap::new(),
            version: 0,
            at: 0.0,
            known: None,
            looking: false,
        }
    }
}

fn error_of(r: &Value) -> Option<String> {
    r.get("error").and_then(Value::as_str).map(str::to_string)
}

impl MailBox {
    /// A box nobody has looked at.
    pub fn new() -> Self {
        Self::default()
    }

    /// `_io` found no session: the box says so.
    pub fn signed_out(&mut self) {
        if self.state != MailState::SignedOut {
            self.state = MailState::SignedOut;
            self.letters.clear();
            self.unread = 0.0;
            self.opened.clear();
            self.known = None;
            self.version += 1;
        }
    }

    /// `_boxRefusal`: `auth` forgets the session, a guest is a guest; true when it was one of those.
    fn box_refusal(&mut self, error: Option<&str>, out: &mut Taken) -> bool {
        match error {
            Some("auth") => {
                out.forget_session = true;
                self.state = MailState::SignedOut;
                self.letters.clear();
                self.unread = 0.0;
                self.opened.clear();
                self.known = None;
                self.error = Some("auth".into());
                self.version += 1;
                true
            }
            Some("mail-needs-account") => {
                self.state = MailState::Guest;
                self.letters.clear();
                self.unread = 0.0;
                self.error = Some("mail-needs-account".into());
                self.version += 1;
                true
            }
            _ => false,
        }
    }

    /// `due`: is a look due (the host's poll)?
    pub fn due(&self, now_ms: f64) -> bool {
        !self.looking && (self.at == 0.0 || now_ms - self.at >= MAIL_POLL_MS)
    }

    /// The heartbeat part's `soon`: due within `early` ms.
    pub fn due_soon(&self, now_ms: f64, early: f64) -> bool {
        !self.looking && (self.at == 0.0 || now_ms - self.at >= MAIL_POLL_MS - early)
    }

    /// `refresh`'s start: stamped even with no session. True when the host should send the inbox call; a second look
    /// while one is out is none.
    pub fn look(&mut self, now_ms: f64, signed_in: bool) -> bool {
        if self.looking {
            return false;
        }
        self.at = now_ms;
        if !signed_in {
            self.signed_out();
            return false;
        }
        self.looking = true;
        true
    }

    /// `_take`: what a look does with the box's answer. `restamp` false keeps the look's clock from its send.
    pub fn take(&mut self, r: &Value, now_ms: f64, restamp: bool) -> Taken {
        self.looking = false;
        if restamp {
            self.at = now_ms;
        }
        let mut out = Taken::default();
        if r.get("ok") != Some(&Value::Bool(true)) {
            let e = error_of(r);
            if !self.box_refusal(e.as_deref(), &mut out) {
                self.state = MailState::Error;
                self.error = Some(e.clone().unwrap_or_else(|| "server".into()));
                self.version += 1;
            }
            out.error = e;
            return out;
        }
        let data = r.get("data");
        let letters: Vec<LetterHead> = match data.and_then(|d| d.get("letters")) {
            Some(Value::Array(a)) => a.iter().filter_map(letter_head).collect(),
            _ => Vec::new(),
        };
        let first = self.known.is_none();
        let fresh: Vec<LetterHead> = match &self.known {
            None => Vec::new(),
            Some(k) => letters.iter().filter(|l| !l.read && !k.contains(&l.id)).cloned().collect(),
        };
        let known: HashSet<String> = letters.iter().map(|l| l.id.clone()).collect();
        let was = (self.state, self.letters.clone(), self.error.clone());
        self.unread = letters.iter().filter(|l| !l.read).count() as f64;
        self.letters = letters;
        self.max = data
            .and_then(|d| d.get("max"))
            .and_then(Value::as_f64)
            .filter(|m| safe_int(*m))
            .unwrap_or(LETTERS_INBOX_MAX);
        self.state = MailState::Ready;
        self.error = None;
        self.opened.retain(|id, _| known.contains(id));
        self.known = Some(known);
        if (self.state, &self.letters, &self.error) != (was.0, &was.1, &was.2) {
            self.version += 1;
        }
        if !fresh.is_empty() {
            out.event = Some(MailEvent::New(fresh.clone()));
        } else if first && self.unread != 0.0 {
            out.event = Some(MailEvent::Waiting(self.unread));
        }
        out.ok = true;
        out.fresh = fresh;
        out
    }

    /// `open`'s start.
    pub fn open(&mut self, id: &str, signed_in: bool) -> OpenStart {
        if let Some(l) = self.opened.get(id) {
            return OpenStart::Kept(l.clone());
        }
        if !signed_in {
            self.signed_out();
            return OpenStart::SignedOut;
        }
        OpenStart::Ask
    }

    /// `open`'s answer: the whole letter, now kept and read, or the refusal.
    pub fn take_open(&mut self, id: &str, r: &Value) -> (Option<Letter>, Taken) {
        let mut out = Taken::default();
        if r.get("ok") != Some(&Value::Bool(true)) {
            let e = error_of(r);
            out.error = e.clone();
            if self.box_refusal(e.as_deref(), &mut out) {
                return (None, out);
            }
            if e.as_deref() == Some("no-letter") {
                self.drop_letter(id);
            }
            return (None, out);
        }
        let letter = r.get("data").and_then(|d| d.get("letter")).and_then(letter_whole);
        let Some(letter) = letter.filter(|l| l.head.id == id) else {
            out.error = Some("server".into());
            return (None, out);
        };
        self.opened.insert(id.to_string(), letter.clone());
        if let Some(head) = self.letters.iter_mut().find(|l| l.id == id) {
            if !head.read {
                head.read = true;
                self.unread = js_max(0.0, self.unread - 1.0);
            }
        }
        self.version += 1;
        out.ok = true;
        (Some(letter), out)
    }

    /// `remove`'s answer: gone from the box whether deleted now or already gone.
    pub fn take_remove(&mut self, id: &str, r: &Value) -> Taken {
        let mut out = Taken::default();
        let ok = r.get("ok") == Some(&Value::Bool(true));
        let e = error_of(r);
        if !ok && self.box_refusal(e.as_deref(), &mut out) {
            out.error = e;
            return out;
        }
        if ok || e.as_deref() == Some("no-letter") {
            self.drop_letter(id);
            out.ok = true;
            return out;
        }
        out.error = e;
        out
    }

    /// `_drop`.
    fn drop_letter(&mut self, id: &str) {
        if let Some(at) = self.letters.iter().position(|l| l.id == id) {
            if !self.letters[at].read {
                self.unread = js_max(0.0, self.unread - 1.0);
            }
            self.letters.remove(at);
        }
        self.opened.remove(id);
        if let Some(k) = &mut self.known {
            k.remove(id);
        }
        self.version += 1;
    }
}
