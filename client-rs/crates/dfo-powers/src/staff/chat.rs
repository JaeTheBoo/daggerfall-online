//! A staff freeze and the staff chat, the game's half (net/staffChat.js). The relay holds a frozen player whatever the
//! game does; this paints the screen, keeps the Staff tab, and reads the thread the account service keeps. A hub
//! nudge is a reason to read the thread again, never a line.
//!
//! `createStaffChat` without its promises: each call answers the host's work as `ChatOut`s, and the host hands each
//! read's and send's answer back (`read_done`, `said`).

use std::sync::LazyLock;

use regex::Regex;
use serde_json::{json, Value};

use super::re;
use crate::js::is_safe_integer;

/// `STAFF_TAB`: the chat tab's id.
pub const STAFF_TAB: &str = "staff";
/// `STAFF_TAB_ROW`'s label and hint: a private thread with staff, off the bar until it is needed.
pub const STAFF_TAB_LABEL: &str = "Staff";
pub const STAFF_TAB_HINT: &str = "Only you and the game staff";
/// `STAFF_POLL_MS`: the thread read again this often while the tab is on the bar.
pub const STAFF_POLL_MS: f64 = 30_000.0;
/// safetyLaw.js `BAN_FOREVER`: an end that never comes, epoch seconds.
pub const BAN_FOREVER: f64 = 253_402_300_799.0;

/// `frozenTitleText()`.
pub const FROZEN_TITLE: &str = "Frozen by staff";
/// `frozenBodyText()`.
pub const FROZEN_BODY: &str = "You can only look around. Talk to staff in the Staff tab of the chat.";
/// `frozenLiftedText()`.
pub const FROZEN_LIFTED: &str = "Staff lifted your freeze. You can move again.";
/// `frozenChatText()`.
pub const FROZEN_CHAT: &str = "While you are frozen you can only talk to staff, in the Staff tab.";
/// `staffNameText()`.
pub const STAFF_NAME: &str = "Staff";

/// `frozenUntilText(until)`: `when` is the host's local date and time for epoch seconds (`toLocaleString`).
pub fn frozen_until_text(until: f64, when: impl Fn(f64) -> String) -> String {
    let u = if until >= BAN_FOREVER { "for good".to_string() } else { format!("until {}", when(until)) };
    format!("Frozen {u}.")
}
/// `frozenReasonText(reason)`.
pub fn frozen_reason_text(reason: &str) -> String {
    format!("Reason: {reason}")
}
/// `staffInviteText(url)`.
pub fn staff_invite_text(url: &str) -> String {
    format!("Our Discord: {url}")
}

static INVITE: LazyLock<Regex> = LazyLock::new(|| re(r"^https://[^\s]+$"));

/// `inviteOf(v)`: the service's invite, if it is one a player may be shown - an https link, one line.
pub fn invite_of(v: &Value) -> Option<String> {
    v.as_str().filter(|s| crate::js::js_len(s) <= 200 && INVITE.is_match(s)).map(str::to_string)
}

/// What the staff chat asks of its host.
#[derive(Clone, Debug, PartialEq)]
pub enum ChatOut {
    /// A line on the Staff tab (`log.push(STAFF_TAB, line)`).
    Push(Value),
    /// The Staff tab on the bar, or off it.
    Shown(bool),
    /// The Staff tab selected.
    Select,
    /// Read the thread after this line id (`/v1/staff-chat/read`), then `read_done`.
    Read { after: f64 },
    /// Store this line (`/v1/staff-chat/send`), then `said`.
    Send(String),
    /// Nudge the hub with a line's id.
    Nudge(f64),
    /// Paint the freeze screen and hold the motor: `until` 0 lifted.
    Frozen { until: f64, reason: Option<String>, invite: Option<String> },
}

/// The game's staff chat and freeze, one a page.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffChat {
    until: f64,
    reason: Option<String>,
    invite: Option<String>,
    last: f64,
    open: bool,
    read_at: f64,
    reading: bool,
    again: bool,
    heard: u64,
    read_word: u64,
    /// A staff message's copy landed on this log's Staff tab (`staffCopyShown`): keep the tab on the bar.
    pub copied: bool,
}

impl Default for StaffChat {
    fn default() -> Self {
        Self {
            until: 0.0,
            reason: None,
            invite: None,
            last: 0.0,
            open: false,
            read_at: f64::NEG_INFINITY,
            reading: false,
            again: false,
            heard: 0,
            read_word: 0,
            copied: false,
        }
    }
}

impl StaffChat {
    /// Whether staff froze this player at `now` (ms).
    pub fn frozen(&self, now: f64) -> bool {
        self.until > now / 1000.0
    }

    fn paint(&self, now: f64) -> ChatOut {
        ChatOut::Frozen {
            until: if self.frozen(now) { self.until } else { 0.0 },
            reason: self.reason.clone(),
            invite: self.invite.clone(),
        }
    }

    fn shown(&self, now: f64) -> ChatOut {
        ChatOut::Shown(self.frozen(now) || self.open || self.copied)
    }

    fn system(text: String) -> ChatOut {
        ChatOut::Push(json!({ "text": text, "system": true }))
    }

    /// `refresh()`: one read at a time; one asked meanwhile runs after it.
    pub fn refresh(&mut self, now: f64) -> Vec<ChatOut> {
        if self.reading {
            self.again = true;
            return vec![];
        }
        self.read_at = now;
        self.read_word = self.heard;
        self.reading = true;
        vec![ChatOut::Read { after: self.last }]
    }

    /// The read's answer (`{ ok, data }`, or `None` when it failed), with `me` the player's shown name.
    pub fn read_done(&mut self, answer: Option<&Value>, me: &str, now: f64) -> Vec<ChatOut> {
        let mut out = Vec::new();
        let data = answer
            .filter(|r| r.get("ok").is_some_and(super::teleport::truthy))
            .and_then(|r| r.get("data"))
            .filter(|d| super::teleport::truthy(d));
        if let Some(d) = data {
            self.open = d.get("open") == Some(&Value::Bool(true));
            // the service's answer both ways, unless the relay spoke while it was read: its word is the newer
            if self.read_word == self.heard {
                let f = d
                    .get("frozen")
                    .filter(|f| super::teleport::truthy(f))
                    .filter(|f| f.get("until").and_then(Value::as_f64).is_some_and(is_safe_integer));
                self.reason = f.and_then(|f| f.get("reason")).and_then(Value::as_str).map(str::to_string);
                self.until = f.and_then(|f| f.get("until")).and_then(Value::as_f64).unwrap_or(0.0);
            }
            if let Some(url) = invite_of(d.get("invite").unwrap_or(&Value::Null)) {
                if self.invite.as_deref() != Some(url.as_str()) {
                    out.push(ChatOut::Push(json!({ "text": staff_invite_text(&url), "system": true, "copy": url })));
                    self.invite = Some(url);
                }
            }
            for l in d.get("lines").and_then(Value::as_array).into_iter().flatten() {
                let Some(id) = l.get("id").and_then(Value::as_f64).filter(|i| is_safe_integer(*i)) else { continue };
                let Some(text) = l.get("text").and_then(Value::as_str) else { continue };
                if id <= self.last {
                    continue;
                }
                self.last = id;
                let at = l.get("at").and_then(Value::as_f64).unwrap_or(f64::NAN) * 1000.0;
                let at = if at.is_finite() { json!(at) } else { Value::Null };
                let staff = l.get("staff").is_some_and(super::teleport::truthy);
                out.push(ChatOut::Push(if staff {
                    json!({ "id": "staff", "name": STAFF_NAME, "text": text, "at": at })
                } else {
                    json!({ "id": "me", "name": me, "text": text, "at": at, "mine": true })
                }));
            }
            out.push(self.shown(now));
            out.push(self.paint(now));
        }
        self.reading = false;
        if self.again {
            self.again = false;
            out.extend(self.refresh(now));
        }
        out
    }

    /// `heardFrozen(u)`: the relay's word - frozen until then (epoch seconds), or 0 lifted.
    pub fn heard_frozen(&mut self, u: f64, now: f64) -> Vec<ChatOut> {
        if !is_safe_integer(u) || u < 0.0 {
            return vec![];
        }
        self.heard += 1;
        let was = self.frozen(now);
        self.until = u;
        if !self.frozen(now) {
            self.reason = None;
        }
        let mut out = vec![self.paint(now), self.shown(now)];
        if self.frozen(now) && !was {
            out.push(ChatOut::Select);
            out.extend(self.refresh(now));
        } else if !self.frozen(now) && was {
            out.push(Self::system(FROZEN_LIFTED.into()));
        }
        out
    }

    /// `heardNudge()`: the thread has a line to read.
    pub fn heard_nudge(&mut self, now: f64) -> Vec<ChatOut> {
        self.refresh(now)
    }

    /// `say(text)`: a line typed on the Staff tab - the service stores it first, then the hub is nudged.
    pub fn say(&mut self, text: &str) -> Vec<ChatOut> {
        vec![ChatOut::Send(text.into())]
    }

    /// The send's answer; `refusal` the host's words for a refusal word (accountClient.js `accountRefusalText`).
    pub fn said(&mut self, answer: Option<&Value>, refusal: impl Fn(&str) -> String, now: f64) -> Vec<ChatOut> {
        let ok = answer.and_then(|r| r.get("ok")).is_some_and(super::teleport::truthy);
        if !ok {
            let word = answer.and_then(|r| r.get("error")).and_then(Value::as_str).unwrap_or("server");
            return vec![Self::system(refusal(word))];
        }
        let mut out = Vec::new();
        let id = answer.and_then(|r| r.pointer("/data/line/id")).and_then(Value::as_f64);
        if let Some(id) = id.filter(|i| is_safe_integer(*i)) {
            out.push(ChatOut::Nudge(id));
        }
        out.extend(self.refresh(now));
        out
    }

    /// `tick(at)`: the slow read while the tab is on the bar.
    pub fn tick(&mut self, at: f64) -> Vec<ChatOut> {
        if (self.frozen(at) || self.open) && at - self.read_at >= STAFF_POLL_MS {
            return self.refresh(at);
        }
        vec![]
    }
}
