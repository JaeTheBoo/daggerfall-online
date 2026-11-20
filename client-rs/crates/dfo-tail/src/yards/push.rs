//! `src/net/yardPush.js`: the page's end of the yard push, its module state made a struct. An order a decor answer
//! carried is held YARD_ORDER_KEEP_MS and sent one each YARD_SEND_MS, only to a hub whose welcome said `yd: 1`; the
//! hub's frames are gated to YARD_IN_HZ_MAX a second. The socket and the timer are the caller's: `send` answers whether
//! a frame went down, and [`YardPush::armed`] says when the caller should call [`YardPush::fired`]. A hub frame's words
//! are read by `dfo-wire`'s `valid_yard_frame` before [`YardPush::hear`].

use serde_json::{json, Value};

use crate::js::js_len;

/// `src/net/yardWordLaw.js` YARD_ORDER_HZ_MAX, YARD_IN_HZ_MAX and YARD_WELCOME_FIELD.
pub const YARD_ORDER_HZ_MAX: f64 = 2.0;
pub const YARD_IN_HZ_MAX: f64 = 2.0;
pub const YARD_WELCOME_FIELD: &str = "yd";
/// How long a yard order is held for a hub link to take it.
pub const YARD_ORDER_KEEP_MS: f64 = 50_000.0;
/// The wait between two orders down the link: `ceil(1000 / YARD_ORDER_HZ_MAX) + 100`.
pub const YARD_SEND_MS: f64 = 600.0;

/// `src/net/wire.js` tokenGate's bucket.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bucket {
    pub tokens: f64,
    pub at: f64,
}
/// `tokenGate(bucket, nowMs, rate, cap = rate)`: the bucket after, and whether this one passes.
pub fn token_gate(bucket: Option<Bucket>, now: f64, rate: f64) -> (Bucket, bool) {
    let cap = rate;
    let b = bucket.unwrap_or(Bucket { tokens: cap, at: now });
    let refill = ((now - b.at) / 1000.0) * rate;
    let tokens = dfo_motor::jsmath::min(cap, b.tokens + dfo_motor::jsmath::max(0.0, refill));
    if tokens < 1.0 {
        return (Bucket { tokens, at: now }, false);
    }
    (Bucket { tokens: tokens - 1.0, at: now }, true)
}

/// The push's state: the link (its session's id), whether it is healthy, the welcomes counted, the held orders.
#[derive(Debug, Clone, PartialEq)]
pub struct YardPush {
    link: Option<u64>,
    healthy: bool,
    epoch: u64,
    held: Vec<(String, f64)>,
    sent_at: f64,
    armed: Option<f64>,
    in_bucket: Option<Bucket>,
}
impl Default for YardPush {
    fn default() -> Self {
        YardPush {
            link: None,
            healthy: false,
            epoch: 0,
            held: Vec::new(),
            sent_at: f64::NEG_INFINITY,
            armed: None,
            in_bucket: None,
        }
    }
}

impl YardPush {
    /// `yardLinkWelcomed(session, welcome, send, now)`: `welcome` the hub's welcome frame.
    pub fn welcomed(
        &mut self,
        session: u64,
        welcome: Option<&Value>,
        now: f64,
        send: &mut dyn FnMut(&str) -> bool,
    ) -> u32 {
        self.link = Some(session);
        self.healthy = crate::decor::val::is_num(crate::decor::val::get(welcome, YARD_WELCOME_FIELD), 1.0);
        self.epoch += 1;
        self.sent_at = f64::NEG_INFINITY;
        self.flush(now, send)
    }
    /// `yardLinkClosed(session)`: the push is broken until the next welcome.
    pub fn closed(&mut self, session: u64) {
        if self.link != Some(session) {
            return;
        }
        self.link = None;
        self.healthy = false;
    }
    /// `yardPushState()`: whether healthy, and the count of welcomes.
    pub fn state(&self) -> (bool, u64) {
        (self.healthy, self.epoch)
    }
    /// `carryYardOrder(order, now)`: held and sent; whether it went down now.
    pub fn carry(&mut self, order: Option<&Value>, now: f64, send: &mut dyn FnMut(&str) -> bool) -> bool {
        let Some(o) = order.and_then(Value::as_str).filter(|o| !o.is_empty() && js_len(o) <= 1024) else {
            return false;
        };
        self.held.push((o.to_string(), now + YARD_ORDER_KEEP_MS));
        self.flush(now, send) > 0
    }
    /// `flushYardOrders(now)`: the next held order down the link (`{"t":"yard","order":...}`); how many went now.
    pub fn flush(&mut self, now: f64, send: &mut dyn FnMut(&str) -> bool) -> u32 {
        self.held.retain(|(_, until)| now < *until);
        if self.held.is_empty() || self.link.is_none() || !self.healthy {
            return 0;
        }
        let wait = self.sent_at + YARD_SEND_MS - now;
        if wait > 0.0 {
            self.arm(now, wait);
            return 0;
        }
        let frame = json!({ "t": "yard", "order": self.held[0].0 }).to_string();
        if !send(&frame) {
            return 0;
        }
        self.held.remove(0);
        self.sent_at = now;
        if !self.held.is_empty() {
            self.arm(now, YARD_SEND_MS);
        }
        1
    }
    fn arm(&mut self, now: f64, ms: f64) {
        if self.armed.is_none() {
            self.armed = Some(now + ms);
        }
    }
    /// When the flush timer is due (None: no timer armed).
    pub fn armed(&self) -> Option<f64> {
        self.armed
    }
    /// The flush timer fired at `now`.
    pub fn fired(&mut self, now: f64, send: &mut dyn FnMut(&str) -> bool) -> u32 {
        self.armed = None;
        self.flush(now, send)
    }
    /// `hearYardFrame(session, m, now)`: the frame's words (already read by `valid_yard_frame`; None for a bad frame),
    /// if it is the link's and passes the gate.
    pub fn hear(&mut self, session: u64, words: Option<Value>, now: f64) -> Option<Value> {
        if self.link != Some(session) {
            return None;
        }
        let words = words.filter(|w| !w.is_null())?;
        let (bucket, pass) = token_gate(self.in_bucket, now, YARD_IN_HZ_MAX);
        self.in_bucket = Some(bucket);
        pass.then_some(words)
    }
    /// The held orders, oldest first (each with its last moment).
    pub fn held(&self) -> &[(String, f64)] {
        &self.held
    }
}
