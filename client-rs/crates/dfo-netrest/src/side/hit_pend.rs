//! `src/net/hitPend.js`: the one door a page's blows go out of. A blow the wire's gate cannot carry now waits, in
//! order, for a later frame of the same room - never another room's, never past its age - and each blow's story
//! (sent or dropped) ends exactly once.

use std::collections::VecDeque;

use serde_json::Value;

/// How a held blow's story ended: its fate's id, and whether it went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settled {
    /// The caller's fate id.
    pub fate: u64,
    /// Sent (true) or dropped (false).
    pub sent: bool,
}

#[derive(Clone, Debug)]
struct Held {
    room: String,
    hit: Value,
    at: f64,
    fate: Option<u64>,
}

/// src/net/hitPend.js `makeHitPend`: the queue. `send` is the session's sendHit (true when it really went), passed per call
/// with the room a blow would be struck in now and the clock (ms).
#[derive(Clone, Debug)]
pub struct HitPend {
    pend: VecDeque<Held>,
    drop_said: bool,
    /// The most blows held at once.
    pub max: usize,
    /// The oldest a held blow may be (ms).
    pub ms: f64,
    /// Every story ended, in order (the host runs each fate's handler).
    pub settled: Vec<Settled>,
    /// The warnings said (`warn`).
    pub warnings: Vec<String>,
}

impl Default for HitPend {
    fn default() -> Self {
        Self::new(64, 2000.0)
    }
}

impl HitPend {
    /// A queue holding at most `max` blows, none older than `ms`.
    pub fn new(max: usize, ms: f64) -> Self {
        Self { pend: VecDeque::new(), drop_said: false, max, ms, settled: Vec::new(), warnings: Vec::new() }
    }

    fn settle(&mut self, fate: Option<u64>, sent: bool) {
        if let Some(fate) = fate {
            self.settled.push(Settled { fate, sent });
        }
    }

    fn wipe(&mut self) {
        while let Some(e) = self.pend.pop_front() {
            self.settle(e.fate, false);
        }
    }

    fn push(&mut self, room: &str, hit: Value, at: f64, fate: Option<u64>) {
        if self.pend.len() >= self.max {
            if let Some(e) = self.pend.pop_front() {
                self.settle(e.fate, false);
            }
            if !self.drop_said {
                self.drop_said = true;
                self.warnings.push(format!(
                    "[online] more blows than the wire will carry - the oldest go ({} held, {} ms)",
                    self.max,
                    crate::js::num_str(self.ms)
                ));
            }
        }
        self.pend.push_back(Held { room: room.to_string(), hit, at, fate });
    }

    /// src/net/hitPend.js `flush`: every blow still waiting, oldest first, while the gate lets them out. Answers whether any went.
    pub fn flush(&mut self, room: Option<&str>, at: f64, send: &mut dyn FnMut(&Value) -> bool) -> bool {
        if self.pend.is_empty() {
            return false;
        }
        match room {
            Some(r) if self.pend.front().is_some_and(|e| e.room == r) => {}
            _ => {
                self.wipe();
                return false;
            }
        }
        while self.pend.front().is_some_and(|e| at - e.at > self.ms) {
            if let Some(e) = self.pend.pop_front() {
                self.settle(e.fate, false);
            }
        }
        let mut went = false;
        while let Some(e) = self.pend.front() {
            if !send(&e.hit) {
                break;
            }
            if let Some(e) = self.pend.pop_front() {
                self.settle(e.fate, true);
            }
            went = true;
        }
        went
    }

    /// src/net/hitPend.js `send`: a blow out now, or held behind those already waiting. Not an object, or no room: dropped.
    pub fn send(
        &mut self,
        hit: &Value,
        fate: Option<u64>,
        room: Option<&str>,
        now: f64,
        send: &mut dyn FnMut(&Value) -> bool,
    ) -> bool {
        if !hit.is_object() {
            self.settle(fate, false);
            return false;
        }
        let Some(r) = room else {
            self.wipe();
            self.settle(fate, false);
            return false;
        };
        if self.pend.front().is_some_and(|e| e.room != r) {
            self.wipe();
        }
        if !self.pend.is_empty() {
            self.push(r, hit.clone(), now, fate);
            return self.flush(Some(r), now, send);
        }
        if send(hit) {
            self.settle(fate, true);
            return true;
        }
        self.push(r, hit.clone(), now, fate);
        false
    }

    /// src/net/hitPend.js `clear`: the pool going away ends every held blow's story.
    pub fn clear(&mut self) {
        self.wipe();
    }

    /// src/net/hitPend.js `held`.
    pub fn held(&self) -> usize {
        self.pend.len()
    }
}
