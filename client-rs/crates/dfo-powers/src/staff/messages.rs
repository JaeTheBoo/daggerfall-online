//! A staff message in the middle of one player's screen, the game's half (net/staffMessages.js). The hub's
//! `{ t: 'smsg', mi }` only says a message waits; the words come off the account service with the player's own
//! session, paced and one ask at a time. Each message is shown once, one box at a time, oldest first, and its OK goes
//! back to the service. A copy goes on the Staff tab.
//!
//! `createStaffMessages` without its promises and timers: calls answer `MsgOut`s; the host hands answers back.

use std::collections::HashSet;

use serde_json::{json, Value};

use crate::js::is_safe_integer;

/// `STAFF_ASK_GAP_MS`: one ask of the service at most this often.
pub const STAFF_ASK_GAP_MS: f64 = 5000.0;
/// `STAFF_MESSAGES_KEPT`: messages kept in the module's own list.
pub const STAFF_MESSAGES_KEPT: usize = 20;

/// `staffMessageLine(m)`: the Staff tab's line for a message.
pub fn staff_message_line(from: &str, text: &str) -> String {
    format!("Message from staff ({from}): {text}")
}

/// A staff message the game has shown.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffMessage {
    pub id: String,
    pub from: String,
    pub text: String,
    /// When it was sent, ms.
    pub at: f64,
}

/// What the staff messages ask of their host.
#[derive(Clone, Debug, PartialEq)]
pub enum MsgOut {
    /// Ask the service (`/v1/safety/staff-messages`), then `asked`.
    Ask,
    /// Call `timer_fired` after this many ms.
    Wait(f64),
    /// A copy for the Staff tab (`log.push(STAFF_TAB, line)`); if it landed, the tab stays on the bar.
    Copy(Value),
    /// Show this message's box; its OK calls `ok_pressed`.
    Show(StaffMessage),
    /// Tell the service the player pressed OK (`/v1/safety/staff-message-ok`), then `ok_said`.
    SayOk(String),
}

/// The game's staff messages.
#[derive(Clone, Debug, PartialEq)]
pub struct StaffMessages {
    seen: HashSet<String>,
    kept: Vec<StaffMessage>,
    queue: Vec<StaffMessage>,
    up: bool,
    asking: bool,
    again: bool,
    timer: bool,
    more: bool,
    asked_at: f64,
}

impl Default for StaffMessages {
    fn default() -> Self {
        Self {
            seen: HashSet::new(),
            kept: vec![],
            queue: vec![],
            up: false,
            asking: false,
            again: false,
            timer: false,
            more: false,
            asked_at: f64::NEG_INFINITY,
        }
    }
}

impl StaffMessages {
    fn next(&mut self) -> Vec<MsgOut> {
        if self.up || self.queue.is_empty() {
            return vec![];
        }
        self.up = true;
        vec![MsgOut::Show(self.queue.remove(0))]
    }

    /// `ask()`: paced, one at a time. `session` is whether a signed-in session stands.
    pub fn ask(&mut self, session: bool, now: f64) -> Vec<MsgOut> {
        if self.asking {
            self.again = true;
            return vec![];
        }
        let gap = self.asked_at + STAFF_ASK_GAP_MS - now;
        if gap > 0.0 {
            if !self.timer {
                self.timer = true;
                return vec![MsgOut::Wait(gap)];
            }
            return vec![];
        }
        if !session {
            return vec![];
        }
        self.asking = true;
        self.asked_at = now;
        vec![MsgOut::Ask]
    }

    /// The pacing wait is over.
    pub fn timer_fired(&mut self, session: bool, now: f64) -> Vec<MsgOut> {
        self.timer = false;
        self.ask(session, now)
    }

    /// `heard(mi)`: the hub's nudge - a message waits.
    pub fn heard(&mut self, mi: &Value, session: bool, now: f64) -> Vec<MsgOut> {
        match mi.as_str() {
            Some(id) if !self.seen.contains(id) => self.ask(session, now),
            _ => vec![],
        }
    }

    /// The service's answer to `Ask` (`{ ok, data: { messages, more } }`).
    pub fn asked(&mut self, answer: &Value, session: bool, now: f64) -> Vec<MsgOut> {
        let mut out = Vec::new();
        let ok = answer.get("ok").is_some_and(super::teleport::truthy);
        self.more = ok && answer.pointer("/data/more") == Some(&Value::Bool(true));
        let list = if ok { answer.pointer("/data/messages").and_then(Value::as_array) } else { None };
        for m in list.into_iter().flatten() {
            let Some(id) = m.get("id").and_then(Value::as_str) else { continue };
            let Some(text) = m.get("text").and_then(Value::as_str).filter(|t| !t.is_empty()) else { continue };
            if self.seen.contains(id) {
                continue;
            }
            self.seen.insert(id.into());
            let at = m.get("at").and_then(Value::as_f64).filter(|a| is_safe_integer(*a));
            let one = StaffMessage {
                id: id.into(),
                from: m.get("from").and_then(Value::as_str).unwrap_or("").into(),
                text: text.into(),
                at: at.map_or(now, |a| a * 1000.0),
            };
            self.kept.push(one.clone());
            if self.kept.len() > STAFF_MESSAGES_KEPT {
                self.kept.remove(0);
            }
            out.push(MsgOut::Copy(
                json!({ "text": staff_message_line(&one.from, &one.text), "at": one.at, "system": true }),
            ));
            self.queue.push(one);
        }
        self.asking = false;
        out.extend(self.next());
        if self.again {
            self.again = false;
            out.extend(self.ask(session, now));
        }
        out
    }

    /// The box for message `id` was OK'd: its OK said (with a session), and the next box shown.
    pub fn ok_pressed(&mut self, id: &str, session: bool) -> Vec<MsgOut> {
        self.up = false;
        let mut out = Vec::new();
        if session {
            out.push(MsgOut::SayOk(id.into()));
        }
        out.extend(self.next());
        out
    }

    /// The OK is in: the last box OK'd asks for the ones past the answer's bound.
    pub fn ok_said(&mut self, session: bool, now: f64) -> Vec<MsgOut> {
        if !self.up && self.more {
            return self.ask(session, now);
        }
        vec![]
    }

    /// `list()`: the messages this game has shown, oldest first.
    pub fn list(&self) -> &[StaffMessage] {
        &self.kept
    }
}
