//! A player's private report, as this client sees it (net/privateReport.js): the desk the report form and the
//! readers' inbox draw. The account calls are dfo-net's (`report*_call`); this is the desk's state without its
//! promises - each step answers the call to make, and the host hands the service's answer back.
//!
//! A send is one report however often it is asked: its `rid` is minted once for the cleaned words and kept until the
//! service answers. The desk is one account's: another session clears it.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::report_law::{
    report_context_of, report_head, report_inbox_head, report_whole, report_words_of, ReportContext, ReportHead,
    ReportInboxHead, ReportWhole, REPORT_INBOX_MAX,
};
use super::teleport::truthy;
use crate::js::{is_safe_integer, js_stringify};

/// `mintReportRid(rand)`: a send's own id from 15 random bytes - the notice board's shape.
pub fn mint_report_rid(bytes: &[u8; 15]) -> String {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let tail: String = bytes.iter().map(|b| DIGITS[usize::from(b % 36)] as char).collect();
    format!("r{tail}")
}

/// `reportContext({ update, build, desktop })`: what rides with a report.
pub fn report_context(update: &str, build: &str, desktop: bool) -> Option<ReportContext> {
    report_context_of(&json!({ "update": update, "build": build, "app": if desktop { "desktop" } else { "browser" } }))
}

/// `reportStateText(state)`: the word a report's state says.
pub fn report_state_text(state: &str) -> String {
    match state {
        "open" => "Open",
        "fixed" => "Fixed",
        "wontfix" => "Won't fix",
        "duplicate" => "Duplicate",
        _ => return state.into(),
    }
    .into()
}

/// `reportKindText(kind)`: the word a report's kind says in a list.
pub fn report_kind_text(kind: &str) -> String {
    match kind {
        "exploit" => "Exploit",
        "bug" => "Bug",
        "security" => "Security",
        _ => return kind.into(),
    }
    .into()
}

/// A reader's counts: unread and open.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Counts {
    pub unread: u64,
    pub open: u64,
}

/// `countsOf(d)`: the counts the service answered, or `None`.
pub fn counts_of(d: &Value) -> Option<Counts> {
    let n = |k: &str| d.get(k).and_then(Value::as_f64).filter(|v| is_safe_integer(*v) && *v >= 0.0);
    Some(Counts { unread: n("unread")? as u64, open: n("open")? as u64 })
}

/// What the form holds.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Draft {
    pub kind: Value,
    pub subject: Value,
    pub body: Value,
}

impl Draft {
    fn empty() -> Self {
        Self { kind: Value::Null, subject: json!(""), body: json!("") }
    }
    fn words_key(&self) -> String {
        match report_words_of(&self.kind, &self.subject, &self.body) {
            Ok(w) => js_stringify(&json!({ "kind": w.kind, "subject": w.subject, "body": w.body })),
            Err(e) => js_stringify(&json!({ "error": e })),
        }
    }
}

/// A call the desk asks the host to make, with what the desk needs to take its answer.
#[derive(Clone, Debug, PartialEq)]
pub struct DeskCall {
    /// The route's body: `report/send` takes the words, context and rid; `inbox` which and page; `read` and `close` id.
    pub body: Value,
    epoch: u64,
    secret: String,
    seq: u64,
    more: bool,
}

/// The two lists of a reader's inbox.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Inbox {
    pub open: Option<Vec<ReportInboxHead>>,
    pub closed: Option<Vec<ReportInboxHead>>,
}

/// THE DESK. `version` moves on every change, so a window repaints on a number.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportDesk {
    pub version: u64,
    pub sending: bool,
    pub draft: Draft,
    pub mine: Option<Vec<ReportHead>>,
    pub mine_error: Option<String>,
    pub inbox: Inbox,
    pub inbox_more: (bool, bool),
    pub inbox_error: Option<String>,
    pub counts: Counts,
    /// The reports opened this sitting, in the order they were opened.
    pub opened: Vec<(String, ReportWhole)>,
    /// How the last send ended, for whichever pane stands when it answers.
    pub last_send: Option<Value>,
    pub closing: BTreeSet<String>,
    secret: Option<String>,
    rid: Option<String>,
    rid_key: Option<String>,
    epoch: u64,
    inbox_seq: (u64, u64),
    mine_look: bool,
    mine_again: bool,
}

impl Default for ReportDesk {
    fn default() -> Self {
        let mut d = Self {
            version: 0,
            sending: false,
            draft: Draft::empty(),
            mine: None,
            mine_error: None,
            inbox: Inbox::default(),
            inbox_more: (false, false),
            inbox_error: None,
            counts: Counts::default(),
            opened: Vec::new(),
            last_send: None,
            closing: BTreeSet::new(),
            secret: None,
            rid: None,
            rid_key: None,
            epoch: 0,
            inbox_seq: (0, 0),
            mine_look: false,
            mine_again: false,
        };
        d.reset();
        d
    }
}

fn fail(error: &str) -> Value {
    json!({ "ok": false, "error": error })
}

fn error_of(r: &Value) -> String {
    r.get("error").and_then(Value::as_str).unwrap_or("server").into()
}

impl ReportDesk {
    /// `reset()`: everything on the desk gone - another account, or none. A call still out answers to nobody.
    pub fn reset(&mut self) {
        self.draft = Draft::empty();
        self.mine = None;
        self.mine_error = None;
        self.inbox = Inbox::default();
        self.inbox_more = (false, false);
        self.inbox_error = None;
        self.counts = Counts::default();
        self.opened.clear();
        self.last_send = None;
        self.rid = None;
        self.rid_key = None;
        self.mine_look = false;
        self.mine_again = false;
        self.inbox_seq = (0, 0);
        self.epoch += 1;
        self.closing.clear();
        self.version += 1;
    }

    /// `_io()`: the session now (`None` signed out). A session not the one the desk is for clears it first.
    fn io(&mut self, secret: Option<&str>) -> Option<String> {
        let secret = secret.filter(|s| !s.is_empty()).map(str::to_string);
        if secret != self.secret {
            let had = self.secret.take();
            self.secret = secret.clone();
            if had.is_some() {
                self.reset();
            }
        }
        secret
    }

    /// `_stale`: an answer that is nobody's now - the desk was reset, or another session stands.
    fn stale(&self, call: &DeskCall, secret: Option<&str>) -> bool {
        call.epoch != self.epoch || secret.filter(|s| !s.is_empty()) != Some(call.secret.as_str())
    }

    /// `_refused`: `auth` forgets the session (the host forgets it too) and the desk with it; `not-report-reader`
    /// drops what only a reader may hold.
    fn refused(&mut self, error: &str) {
        if error == "auth" {
            self.reset();
            self.secret = None;
        } else if error == "not-report-reader" {
            self.inbox = Inbox::default();
            self.inbox_more = (false, false);
            self.opened.clear();
            self.counts = Counts::default();
            self.version += 1;
        }
    }

    fn call(&self, body: Value, secret: String, seq: u64) -> DeskCall {
        DeskCall { body, epoch: self.epoch, secret, seq, more: false }
    }

    /// `setDraft(patch)`: the form changed (fields left `None` stay).
    pub fn set_draft(&mut self, kind: Option<Value>, subject: Option<Value>, body: Option<Value>) {
        if let Some(k) = kind {
            self.draft.kind = k;
        }
        if let Some(s) = subject {
            self.draft.subject = s;
        }
        if let Some(b) = body {
            self.draft.body = b;
        }
    }

    /// `send()`, its first half: the call to make, or the end said before it. `rid` mints a send id when the cleaned
    /// words changed; `context` is what rides with it.
    pub fn send(
        &mut self,
        secret: Option<&str>,
        rid: impl FnOnce() -> String,
        context: Option<ReportContext>,
    ) -> Result<DeskCall, Value> {
        if self.sending {
            return Err(fail("busy"));
        }
        let words = match report_words_of(&self.draft.kind, &self.draft.subject, &self.draft.body) {
            Ok(w) => w,
            Err(e) => return Err(self.ended(fail(e))),
        };
        let Some(secret) = self.io(secret) else { return Err(self.ended(fail("signed-out"))) };
        let key = self.draft.words_key();
        if self.rid_key.as_deref() != Some(key.as_str()) {
            self.rid = Some(rid());
            self.rid_key = Some(key);
        }
        self.sending = true;
        self.last_send = None;
        self.version += 1;
        let body = json!({
            "kind": words.kind, "subject": words.subject, "body": words.body,
            "context": context, "rid": self.rid,
        });
        Ok(self.call(body, secret, 0))
    }

    fn ended(&mut self, out: Value) -> Value {
        self.last_send = Some(out.clone());
        self.version += 1;
        out
    }

    /// `send()`, its second half: the service's answer. Answers the end and whether my list should be looked at
    /// again (`load_mine`).
    pub fn send_done(&mut self, call: &DeskCall, r: &Value, secret: Option<&str>) -> (Value, bool) {
        let finish = |d: &mut Self, out: Option<Value>| {
            d.sending = false;
            if let Some(o) = &out {
                if call.epoch == d.epoch {
                    d.last_send = Some(o.clone());
                }
            }
            d.version += 1;
        };
        if self.stale(call, secret) {
            finish(self, None);
            return (fail("signed-out"), false);
        }
        if !r.get("ok").is_some_and(truthy) {
            let e = error_of(r);
            self.refused(&e);
            let out = fail(&e);
            finish(self, Some(out.clone()));
            return (out, false);
        }
        let key = self.rid_key.take();
        self.rid = None;
        if key.is_some_and(|k| k == self.draft.words_key()) {
            self.draft = Draft::empty();
        }
        let mut out = json!({ "ok": true, "repeat": r.pointer("/data/repeat") == Some(&Value::Bool(true)) });
        if let Some(id) = r.pointer("/data/id") {
            out["id"] = id.clone();
        }
        finish(self, Some(out.clone()));
        (out, true)
    }

    /// `loadMine()`: look at my own. A look asked while one is out is coalesced: the out look is followed by another.
    /// Answers the call to make, `Ok(None)` when coalesced, or the end when signed out.
    pub fn load_mine(&mut self, secret: Option<&str>) -> Result<Option<DeskCall>, Value> {
        if self.mine_look {
            self.mine_again = true;
            return Ok(None);
        }
        self.mine_look = true;
        self.mine_again = false;
        self.mine_call(secret).map(Some)
    }

    fn mine_call(&mut self, secret: Option<&str>) -> Result<DeskCall, Value> {
        let Some(secret) = self.io(secret) else {
            self.mine = None;
            self.mine_error = Some("signed-out".into());
            self.version += 1;
            self.mine_look = false;
            return Err(fail("signed-out"));
        };
        Ok(self.call(json!({}), secret, 0))
    }

    /// My list's answer. Answers the look's end and the next look to make (a coalesced one), or `None` when the
    /// look is over.
    pub fn mine_done(&mut self, call: &DeskCall, r: &Value, secret: Option<&str>) -> (Value, Option<DeskCall>) {
        let out = if self.stale(call, secret) {
            fail("signed-out")
        } else if !r.get("ok").is_some_and(truthy) {
            let e = error_of(r);
            self.refused(&e);
            self.mine_error = Some(e.clone());
            self.version += 1;
            fail(&e)
        } else {
            let list = r.pointer("/data/reports").and_then(Value::as_array);
            self.mine = Some(list.into_iter().flatten().filter_map(report_head).collect());
            self.mine_error = None;
            self.version += 1;
            json!({ "ok": true })
        };
        if self.mine_again {
            self.mine_again = false;
            match self.mine_call(secret) {
                Ok(next) => return (out, Some(next)),
                Err(e) => return (e, None),
            }
        }
        self.mine_look = false;
        (out, None)
    }

    /// `loadInbox(which, { more })`: a reader's list, its first page or the next. `which` is `open` unless `closed`.
    pub fn load_inbox(&mut self, closed: bool, more: bool, secret: Option<&str>) -> Result<DeskCall, Value> {
        let Some(secret) = self.io(secret) else {
            self.inbox_error = Some("signed-out".into());
            self.version += 1;
            return Err(fail("signed-out"));
        };
        let held = if closed { &self.inbox.closed } else { &self.inbox.open };
        let page = if more { held.as_ref().map_or(0, Vec::len).div_ceil(REPORT_INBOX_MAX) } else { 0 };
        let seq = if closed { &mut self.inbox_seq.1 } else { &mut self.inbox_seq.0 };
        *seq += 1;
        let seq = *seq;
        let which = if closed { "closed" } else { "open" };
        let mut call = self.call(json!({ "which": which, "page": page }), secret, seq);
        call.more = more;
        Ok(call)
    }

    /// A reader's list's answer: `Ok(())`, or the end (`stale` for an answer older than the newest look). Answers
    /// the counts taken, for the box's envelope.
    pub fn inbox_done(&mut self, call: &DeskCall, r: &Value, secret: Option<&str>) -> (Value, Option<Counts>) {
        let closed = call.body["which"] == "closed";
        let newest = if closed { self.inbox_seq.1 } else { self.inbox_seq.0 };
        if self.stale(call, secret) || call.seq != newest {
            return (fail("stale"), None);
        }
        if !r.get("ok").is_some_and(truthy) {
            let e = error_of(r);
            self.refused(&e);
            self.inbox_error = Some(e.clone());
            self.version += 1;
            return (fail(&e), None);
        }
        let list: Vec<ReportInboxHead> = r
            .pointer("/data/reports")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(report_inbox_head)
            .collect();
        let slot = if closed { &mut self.inbox.closed } else { &mut self.inbox.open };
        if call.more {
            let mut held = slot.take().unwrap_or_default();
            let seen: BTreeSet<String> = held.iter().map(|p| p.head.id.clone()).collect();
            held.extend(list.into_iter().filter(|p| !seen.contains(&p.head.id)));
            *slot = Some(held);
        } else {
            *slot = Some(list);
        }
        let more = r.pointer("/data/more") == Some(&Value::Bool(true));
        if closed {
            self.inbox_more.1 = more;
        } else {
            self.inbox_more.0 = more;
        }
        let counts = counts_of(r.get("data").unwrap_or(&Value::Null));
        if let Some(c) = counts {
            self.counts = c;
        }
        self.inbox_error = None;
        self.version += 1;
        (json!({ "ok": true }), counts)
    }

    /// `open(id)`: a reader's report from this sitting's copy, or the call that fetches it (marking it read).
    pub fn open(&mut self, id: &str, secret: Option<&str>) -> Result<DeskCall, Value> {
        if let Some((_, kept)) = self.opened.iter().find(|(k, _)| k == id) {
            return Err(json!({ "ok": true, "report": kept }));
        }
        let Some(secret) = self.io(secret) else { return Err(fail("signed-out")) };
        Ok(self.call(json!({ "id": id }), secret, 0))
    }

    /// The report's answer. Answers the end and the counts taken, if the report was unread.
    pub fn open_done(&mut self, call: &DeskCall, r: &Value, secret: Option<&str>) -> (Value, Option<Counts>) {
        if self.stale(call, secret) {
            return (fail("signed-out"), None);
        }
        if !r.get("ok").is_some_and(truthy) {
            let e = error_of(r);
            self.refused(&e);
            return (fail(&e), None);
        }
        let id = call.body["id"].as_str().unwrap_or("");
        let Some(whole) = r.pointer("/data/report").and_then(report_whole).filter(|w| w.head.head.id == id) else {
            return (fail("server"), None);
        };
        self.opened.retain(|(k, _)| k != id);
        self.opened.push((id.into(), whole.clone()));
        let mut taken = None;
        if let Some(head) = self.inbox.open.as_mut().and_then(|l| l.iter_mut().find(|p| p.head.id == id)) {
            if !head.head.read {
                head.head.read = true;
                self.counts.unread = self.counts.unread.saturating_sub(1);
                taken = Some(self.counts);
            }
        }
        self.version += 1;
        (json!({ "ok": true, "report": whole }), taken)
    }

    /// `close(id, state)`: close a report as `state` (or open it again). One close a report at a time.
    pub fn close(&mut self, id: &str, state: &str, secret: Option<&str>) -> Result<DeskCall, Value> {
        if self.closing.contains(id) {
            return Err(fail("busy"));
        }
        let Some(secret) = self.io(secret) else { return Err(fail("signed-out")) };
        self.closing.insert(id.into());
        self.version += 1;
        Ok(self.call(json!({ "id": id, "state": state }), secret, 0))
    }

    /// The close's answer. On success the copy kept takes the state, and the host looks at both lists again
    /// (`load_inbox`: open, and closed if it was looked at), then calls `close_over`.
    pub fn close_done(&mut self, call: &DeskCall, r: &Value, secret: Option<&str>) -> Value {
        let id = call.body["id"].as_str().unwrap_or("").to_string();
        let state = call.body["state"].as_str().unwrap_or("").to_string();
        if self.stale(call, secret) {
            self.close_over(&id);
            return fail("signed-out");
        }
        if !r.get("ok").is_some_and(truthy) {
            let e = error_of(r);
            self.refused(&e);
            self.close_over(&id);
            return fail(&e);
        }
        if let Some((_, kept)) = self.opened.iter_mut().find(|(k, _)| *k == id) {
            kept.head.head.state = state.clone();
        }
        self.version += 1;
        json!({ "ok": true, "state": state })
    }

    /// A close is over (its lists looked at): another close of it may go.
    pub fn close_over(&mut self, id: &str) {
        self.closing.remove(id);
        self.version += 1;
    }
}
