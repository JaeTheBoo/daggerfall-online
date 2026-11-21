//! The player trade's realm escrow (pkg-panels-open): src/systems/realmSaves.js realmTradeEscrow and
//! settleRealmTradeHalf over the character's home. `hold` asks for the save to be checkpointed as it stands and the
//! home's lease lent (src/systems/realmHome.js `transact` -> lendOnce); `settle` hands the half over, and the half is
//! asked of POST /v1/realm/trade `{ id, lease, seq, sid, give, get, pick }` under that lease, again on `waiting`, until
//! the service says how the trade ended (server-account/src/realmTrade.js tradeRealm). The lease goes back (`acted`)
//! at the sequence the trade left the record at. Sans-IO: the driver sends the frames and the asks, and hands back the
//! home's frames and the service's answers.
// The TradeBook (trade_open.rs) holds a [`RealmEscrow`], whose calls only queue; the driver drains the queue each frame
// into a [`RealmHalf`], so the checkpoint is made by the one that holds the save.

use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::trade_open::TradeEscrow;
use super::Ask;
use crate::js::stringify;
use crate::realm_saves::REALM_LOST;

/// realmSaves.js REALM_TRADE_WAIT_MS: how long a side asks before it calls the answer lost.
pub const REALM_TRADE_WAIT_MS: f64 = 90_000.0;
/// realmSaves.js REALM_TRADE_POLL_MS: how often it asks while the other half has not come.
pub const REALM_TRADE_POLL_MS: f64 = 1_500.0;
/// The trade's path (realmSaves.js realmTradeCall).
pub const TRADE_PATH: &str = "/v1/realm/trade";

/// What the TradeBook asked of the escrow, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum EscrowCmd {
    Hold,
    Settle(Value),
    Release,
    Abandon,
}

/// The queue between the TradeBook and the driver. `can_hold` is the driver's word, each frame, that a hold may begin
/// now (a home ready, nothing lent).
#[derive(Debug, Default)]
pub struct EscrowBox {
    pub cmds: Vec<EscrowCmd>,
    pub can_hold: bool,
}

/// The queue, shared.
pub type Shared = Arc<Mutex<EscrowBox>>;

/// realmTradeEscrow as the TradeBook holds it.
#[derive(Debug, Clone, Default)]
pub struct RealmEscrow(pub Shared);

impl RealmEscrow {
    fn with<R>(&self, f: impl FnOnce(&mut EscrowBox) -> R) -> R {
        f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
    }
}

impl TradeEscrow for RealmEscrow {
    /// realmTradeEscrow.hold: false when the host cannot checkpoint now (onlineCheckpoint's `=== false`).
    fn hold(&mut self) -> bool {
        self.with(|b| {
            if !b.can_hold {
                return false;
            }
            b.can_hold = false;
            b.cmds.push(EscrowCmd::Hold);
            true
        })
    }
    fn settle(&mut self, half: Value) {
        self.with(|b| b.cmds.push(EscrowCmd::Settle(half)));
    }
    fn release(&mut self) {
        self.with(|b| b.cmds.push(EscrowCmd::Release));
    }
    fn abandon(&mut self) {
        self.with(|b| b.cmds.push(EscrowCmd::Abandon));
    }
}

/// What a frame, an answer or the clock meant for the half on its way.
#[derive(Debug, Clone, PartialEq)]
pub enum HalfStep {
    /// A frame for the home (the lend, or the `acted` that gives the lease back).
    Send(String),
    /// Ask the service the half under the lent lease.
    Call(Box<Ask>),
    /// settleRealmTradeHalf's answer, as TradeBook::settled reads it.
    Outcome(Value),
}

/// One half of a trade, from its lend to the lease's return.
#[derive(Debug, Clone)]
pub struct RealmHalf {
    id: String,
    n: i64,
    lease: Option<String>,
    seq: Option<i64>,
    half: Option<Value>,
    /// `Some(None)`: released (a null half).
    given: Option<Option<Value>>,
    lends: u32,
    lend_due: Option<f64>,
    call_due: Option<f64>,
    until: f64,
    asking: bool,
    /// The outcome was given; the lease goes back.
    over: bool,
}

impl RealmHalf {
    /// The hold begins: the `lend` frame for the record `id`. `n` is the page's lend number.
    // CLIENT-DECIDES: the lend numbers run from 2_000_000 so they never meet the home session's or lend_trade.rs's.
    pub fn begin(id: &str, n: i64) -> (Self, String) {
        let n = 2_000_000 + n;
        let me = RealmHalf {
            id: id.to_string(),
            n,
            lease: None,
            seq: None,
            half: None,
            given: None,
            lends: 1,
            lend_due: None,
            call_due: None,
            until: 0.0,
            asking: false,
            over: false,
        };
        (me, stringify(&json!({ "t": "lend", "n": n })))
    }

    /// The lend's number.
    pub fn n(&self) -> i64 {
        self.n
    }

    fn acted(&self, seq: i64) -> HalfStep {
        HalfStep::Send(stringify(&json!({ "t": "acted", "n": self.n, "seq": seq })))
    }

    fn call(&mut self, now: f64) -> Vec<HalfStep> {
        let (Some(lease), Some(seq), Some(h)) = (self.lease.clone(), self.seq, self.half.clone()) else {
            return Vec::new();
        };
        if self.until == 0.0 {
            self.until = now + REALM_TRADE_WAIT_MS;
        }
        let body = json!({ "id": self.id, "lease": lease, "seq": seq, "sid": h["sid"], "give": h["give"],
            "get": h["get"], "pick": h["pick"] });
        match crate::account_routes::realm_trade_call(&body) {
            Ok(a) => {
                self.asking = true;
                vec![HalfStep::Call(Box::new(a))]
            }
            Err(_) => self.end(json!({ "ok": false, "why": "refused" }), seq),
        }
    }

    fn end(&mut self, outcome: Value, seq: i64) -> Vec<HalfStep> {
        self.over = true;
        self.asking = false;
        let mut out = Vec::new();
        if self.lease.is_some() {
            out.push(self.acted(seq));
        }
        out.push(HalfStep::Outcome(outcome));
        out
    }

    /// The half handed over (`settle`), or None (`release`: nothing is asked, and the lease goes back unchanged).
    pub fn give(&mut self, half: Option<Value>, now: f64) -> Vec<HalfStep> {
        if self.given.is_some() || self.over {
            return Vec::new();
        }
        self.given = Some(half.clone());
        match half {
            Some(h) => {
                self.half = Some(h);
                self.call(now)
            }
            None => {
                self.over = true;
                self.seq.map(|s| vec![self.acted(s)]).unwrap_or_default()
            }
        }
    }

    /// A text frame from the home: what it means for this half, or None when it is not this lend's.
    pub fn heard(&mut self, text: &str, now: f64) -> Option<Vec<HalfStep>> {
        let f: Value = serde_json::from_str(text).ok()?;
        if f["n"].as_i64() != Some(self.n) && f["t"] != "lost" {
            return None;
        }
        Some(match f["t"].as_str()? {
            "lent" if self.lease.is_none() => {
                let (Some(lease), Some(seq)) = (f["lease"].as_str(), f["seq"].as_i64()) else {
                    return Some(self.end(json!({ "ok": false, "why": "offline" }), 0));
                };
                self.lease = Some(lease.to_string());
                self.seq = Some(seq);
                match &self.given {
                    Some(Some(_)) => self.call(now),
                    Some(None) => vec![self.acted(seq)],
                    None => Vec::new(),
                }
            }
            "no" if self.lease.is_none() && f["why"] == "busy" && self.lends < super::lend_trade::LEND_ASKS => {
                self.lends += 1;
                self.lend_due = Some(now + super::lend_trade::ACT_RETRY_MS);
                Vec::new()
            }
            "no" if self.lease.is_none() => {
                let why = crate::realm_session::home_word(f["why"].as_str());
                self.end(json!({ "ok": false, "why": why }), 0)
            }
            // the lease is back (or the home lost it): the half is over whatever it was
            "back" | "no" | "lost" => {
                let mut out = Vec::new();
                if !self.over {
                    out = self.end(json!({ "ok": false, "unknown": true }), self.seq.unwrap_or(0));
                    out.retain(|s| matches!(s, HalfStep::Outcome(_)));
                }
                self.lease = None;
                self.over = true;
                out
            }
            _ => Vec::new(),
        })
    }

    /// Whether the lease is back and nothing more will come.
    pub fn done(&self) -> bool {
        self.over && self.lease.is_none()
    }

    /// The clock: a lend or an ask again once its wait is over.
    pub fn tick(&mut self, now: f64) -> Vec<HalfStep> {
        if let Some(at) = self.lend_due.filter(|at| now >= *at) {
            let _ = at;
            self.lend_due = None;
            return vec![HalfStep::Send(stringify(&json!({ "t": "lend", "n": self.n })))];
        }
        if self.call_due.is_some_and(|at| now >= at) {
            self.call_due = None;
            return self.call(now);
        }
        Vec::new()
    }

    /// settleRealmTradeHalf's loop over one answer of the service.
    pub fn answered(&mut self, ask: &Ask, a: &Value, now: f64) -> Vec<HalfStep> {
        if !self.asking || self.over || ask.path != TRADE_PATH || ask.body.as_ref().map(|b| &b["id"]) != Some(&json!(self.id))
        {
            return Vec::new();
        }
        self.asking = false;
        let lent = self.seq.unwrap_or(0);
        let ok = a["ok"] == json!(true);
        let d = &a["data"];
        let err = a["error"].as_str().unwrap_or("");
        if ok && d["state"] == "done" {
            let seq = d["seq"].as_i64().filter(|s| *s > lent).unwrap_or(lent);
            let items = if d["items"].is_array() { d["items"].clone() } else { json!([]) };
            let o = json!({ "ok": true, "seq": d["seq"], "items": items, "gold": d["gold"].as_i64().unwrap_or(0) });
            return self.end(o, seq);
        }
        if ok && d["state"] == "refused" {
            let why = d["why"].as_str().unwrap_or("refused");
            let held = d["held"].as_str().filter(|h| *h == "mine" || *h == "theirs");
            let text = realm_trade_refusal_text(why, held);
            return self.end(json!({ "ok": false, "why": why, "held": held, "text": text }), lent);
        }
        if !ok && REALM_LOST.contains(&err) {
            return self.end(json!({ "ok": false, "error": err, "why": err, "text": realm_trade_refusal_text(err, None) }), lent);
        }
        // AUDIT REALM L2-F1: a record off the half's sequence is a move this page never made: only a join reads it
        if !ok && err == "seq" {
            return self.end(json!({ "ok": false, "unknown": true }), lent);
        }
        if !ok && (err == "trade-spent" || a["status"].as_i64() == Some(400)) {
            return self.end(json!({ "ok": false, "why": "refused", "text": realm_trade_refusal_text("refused", None) }), lent);
        }
        // waiting, or no answer at all: ask again - the half may have landed
        if now >= self.until {
            return self.end(json!({ "ok": false, "unknown": true }), lent);
        }
        self.call_due = Some(now + REALM_TRADE_POLL_MS);
        Vec::new()
    }
}

/// src/net/realm/realmTradeLaw.js realmTradeRefusalText, without the session's own hold notice.
// shortcut: a hold of mine is said in the generic words, not the session's notice; upgrade with the hold notices.
pub fn realm_trade_refusal_text(why: &str, held: Option<&str>) -> String {
    let t = match (why, held) {
        ("trade-held", Some("mine")) => "The realm is reviewing your character, and its trading is frozen. Nothing was traded.",
        ("trade-held", Some("theirs")) => {
            "The realm is reviewing the other character in this trade, and its trading is frozen. Nothing changed hands."
        }
        ("record-unjudged", Some("mine")) => {
            "The realm has not read your latest save yet. Nothing changed hands. Try again in a moment."
        }
        ("record-unjudged", Some("theirs")) => {
            "The realm has not read the other character's latest save yet. Nothing changed hands. Try again in a moment."
        }
        ("expired", _) => "The other side never reached the realm. Nothing changed hands.",
        ("mismatch", _) => "The two offers did not match. Nothing changed hands.",
        ("goods", _) => "The realm could not find the goods offered. Nothing changed hands.",
        ("moved", _) => "A character moved on before the trade was settled. Nothing changed hands.",
        ("offline", _) => "The realm could not be reached. Nothing changed hands.",
        ("trade-held", _) => {
            "The realm is reviewing a character in this trade, and its trading is frozen. Nothing changed hands."
        }
        ("piece-dupe", _) => {
            "An item in this trade is locked because a copy of it was found in the realm. Nothing changed hands."
        }
        ("piece-claimed", _) => {
            "Another character also has an item in this trade, and the realm is still deciding whose it is. Nothing changed hands."
        }
        ("piece-legacy", _) => {
            "An item in this trade came from a classic save, and the realm does not trade those. Nothing changed hands."
        }
        ("record-unjudged", _) => {
            "The realm has not read a character's latest save yet. Nothing changed hands. Try again in a moment."
        }
        _ => "The realm refused the trade. Nothing changed hands.",
    };
    t.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn half() -> Value {
        json!({ "sid": "abc", "give": { "items": [], "gold": 5 }, "get": { "items": [], "gold": 0 }, "pick": [] })
    }

    #[test]
    fn a_half_is_asked_until_done_and_the_lease_goes_back_one_on() {
        let (mut h, lend) = RealmHalf::begin("c1", 1);
        assert_eq!(lend, r#"{"t":"lend","n":2000001}"#);
        assert!(h.give(Some(half()), 0.0).is_empty(), "nothing is asked before the lease");
        let s = h.heard(r#"{"t":"lent","n":2000001,"lease":"L","seq":4}"#, 0.0).unwrap();
        let HalfStep::Call(c) = &s[0] else { panic!("{s:?}") };
        assert_eq!(c.path, TRADE_PATH);
        assert_eq!(c.body.as_ref().unwrap()["seq"], json!(4));
        assert!(h.answered(c, &json!({ "ok": true, "data": { "state": "waiting" } }), 10.0).is_empty());
        assert!(h.tick(100.0).is_empty());
        let s = h.tick(1_600.0);
        let HalfStep::Call(c) = &s[0] else { panic!("{s:?}") };
        let a = json!({ "ok": true, "data": { "state": "done", "seq": 5, "items": [], "gold": 0 } });
        let s = h.answered(c, &a, 1_700.0);
        assert_eq!(s[0], HalfStep::Send(r#"{"t":"acted","n":2000001,"seq":5}"#.into()));
        assert!(matches!(&s[1], HalfStep::Outcome(o) if o["ok"] == json!(true)));
        assert!(h.answered(c, &a, 1_800.0).is_empty(), "an answer said again moves nothing");
        assert!(h.heard(r#"{"t":"back","n":2000001,"seq":5}"#, 1_900.0).unwrap().is_empty());
        assert!(h.done());
    }

    #[test]
    fn silence_past_the_wait_is_unknown_and_a_release_gives_the_lease_back() {
        let (mut h, _) = RealmHalf::begin("c1", 2);
        h.heard(r#"{"t":"lent","n":2000002,"lease":"L","seq":4}"#, 0.0);
        let s = h.give(Some(half()), 0.0);
        let HalfStep::Call(c) = &s[0] else { panic!() };
        let s = h.answered(c, &json!({ "ok": false, "error": "offline" }), REALM_TRADE_WAIT_MS + 1.0);
        assert!(matches!(&s[1], HalfStep::Outcome(o) if o["unknown"] == json!(true)));
        let (mut r, _) = RealmHalf::begin("c1", 3);
        assert!(r.give(None, 0.0).is_empty());
        let s = r.heard(r#"{"t":"lent","n":2000003,"lease":"L","seq":9}"#, 0.0).unwrap();
        assert_eq!(s, vec![HalfStep::Send(r#"{"t":"acted","n":2000003,"seq":9}"#.into())]);
    }

    #[test]
    fn the_escrow_holds_once_and_only_when_allowed() {
        let mut e = RealmEscrow::default();
        assert!(!e.hold());
        e.0.lock().unwrap().can_hold = true;
        assert!(e.hold());
        assert!(!e.hold(), "one hold at a time");
        e.settle(half());
        assert_eq!(e.0.lock().unwrap().cmds.len(), 2);
    }
}
