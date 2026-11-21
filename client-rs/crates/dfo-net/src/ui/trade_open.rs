//! The player trade behind the social menu's trade row (src/net/tradeSession.js createTradeManager and TradeSession):
//! the asks in and out, the one live session's offer, lock, confirm and cancel, the range rule (TRADE_RANGE_M) and the
//! two version refusals (world.js tradeActionsFor `relay not updated`, TradeSession.receive OLDER_BUILD_TRADE_TEXT).
//!
//! Every frame leaves as `send_directed("trade", d)`. The client sends intents only: the realm settles the goods.
//! shortcut: an offer carries gold only, and both confirms do not reach the realm's escrow (tradeEscrow settle); a
//! confirm is refused in words. Upgrade when the pack's wire/unwire and the realm's trade settle are ported.

use std::collections::HashMap;

use dfo_economy::trade::{
    trade_refused_text, trade_why_text, ASK_TTL_MS, OLDER_BUILD_TRADE_TEXT, REALM_TRADE_REV_BASE, TRADE_RANGE_M,
};
use serde_json::{json, Value};

use super::UiRoute;

/// An ask in either direction: its peer, its session id, when it came.
#[derive(Debug, Clone, PartialEq)]
pub struct TradeAsk {
    pub peer: String,
    pub s: String,
    pub at: f64,
}

/// TradeSession's fields the window reads.
#[derive(Debug, Clone, PartialEq)]
pub struct TradeSess {
    pub sid: String,
    pub peer: String,
    pub initiator: bool,
    /// 'open' | 'done' | 'cancelled'.
    pub phase: &'static str,
    pub rev: f64,
    pub their_rev: f64,
    pub my_gold: i64,
    pub their_gold: i64,
    pub their_items: Vec<Value>,
    pub my_lock: bool,
    pub their_lock: bool,
    pub my_confirm: bool,
    pub their_confirm: bool,
    /// The last line the window's footer shows (`lastMessage`).
    pub last: String,
}

impl TradeSess {
    fn new(sid: &str, peer: &str, initiator: bool) -> Self {
        // the realm escrow is always on online: revisions start at REALM_TRADE_REV_BASE
        TradeSess {
            sid: sid.into(),
            peer: peer.into(),
            initiator,
            phase: "open",
            rev: REALM_TRADE_REV_BASE,
            their_rev: REALM_TRADE_REV_BASE,
            my_gold: 0,
            their_gold: 0,
            their_items: Vec::new(),
            my_lock: false,
            their_lock: false,
            my_confirm: false,
            their_confirm: false,
            last: String::new(),
        }
    }
    pub fn is_over(&self) -> bool {
        matches!(self.phase, "done" | "cancelled")
    }
    fn both_locked(&self) -> bool {
        self.my_lock && self.their_lock
    }
    fn has_content(&self) -> bool {
        self.my_gold > 0 || self.their_gold > 0 || !self.their_items.is_empty()
    }
    fn unlock_both(&mut self) {
        self.my_lock = false;
        self.their_lock = false;
        self.my_confirm = false;
        self.their_confirm = false;
    }
}

/// createTradeManager's state, with what the host gives it each frame.
#[derive(Debug, Default)]
pub struct TradeBook {
    pub outgoing: Option<TradeAsk>,
    pub incoming: Vec<TradeAsk>,
    pub session: Option<TradeSess>,
    /// `near(peer)`: within TRADE_RANGE_M, measured by the client each frame (an unknown place is not near).
    pub near: HashMap<String, bool>,
    /// online.tradeOk: the welcome's relay routes trade frames (wire.js relaySupportsTrade).
    pub relay_ok: bool,
    /// `selfId`: my peer id.
    pub me: String,
    /// The lines `say` spoke since the last take.
    pub said: Vec<String>,
    out: Vec<Value>,
}

const FAR_TEXT: &str = "too far away (max 5 m)";

impl TradeBook {
    fn near(&self, peer: &str) -> bool {
        self.near.get(peer) == Some(&true)
    }

    fn send(&mut self, d: Value) {
        self.out.push(d);
    }

    /// The frames to send since the last call, as routes.
    pub fn take_routes(&mut self) -> Vec<UiRoute> {
        std::mem::take(&mut self.out)
            .into_iter()
            .map(|d| UiRoute::RelaySend { send: "send_directed", arg: json!(["trade", d]) })
            .collect()
    }

    fn incoming_get(&self, peer: &str) -> Option<&TradeAsk> {
        self.incoming.iter().find(|a| a.peer == peer)
    }

    fn incoming_take(&mut self, peer: &str) -> Option<TradeAsk> {
        let i = self.incoming.iter().position(|a| a.peer == peer)?;
        Some(self.incoming.remove(i))
    }

    fn live(&self) -> Option<&TradeSess> {
        self.session.as_ref().filter(|s| !s.is_over())
    }

    /// mgr.stateFor: 'none' | 'incoming' | 'outgoing' | 'active' | 'busy'.
    pub fn state_for(&self, peer: &str) -> &'static str {
        if let Some(s) = self.live() {
            return if s.peer == peer { "active" } else { "busy" };
        }
        if self.incoming_get(peer).is_some() {
            return "incoming";
        }
        match &self.outgoing {
            Some(o) if o.peer == peer => "outgoing",
            Some(_) => "busy",
            None => "none",
        }
    }

    /// world.js tradeActionsFor: `(canTrade, whyNotTrade, tradeLabel)` for the F-menu.
    pub fn actions_for(&self, peer: &str) -> (bool, Option<String>, Option<String>) {
        if !self.relay_ok {
            return (false, Some("relay not updated".into()), None);
        }
        let far = (false, Some(FAR_TEXT.to_string()), None);
        match self.state_for(peer) {
            "incoming" if self.near(peer) => (true, None, Some("Accept trade".into())),
            "outgoing" => (false, Some("request sent".into()), None),
            "active" => (false, Some("already trading".into()), None),
            "busy" => (false, Some("you are trading".into()), None),
            "incoming" => far,
            _ if self.near(peer) => (true, None, None),
            _ => far,
        }
    }

    /// mgr.request: an ask of theirs is accepted, else my own ask leaves. Err is the why.
    pub fn request(&mut self, peer: &str, sid: String, name: &str, now: f64) -> Result<(), String> {
        if !self.relay_ok {
            return Err("relay not updated".into());
        }
        match self.state_for(peer) {
            "incoming" => return self.accept(peer, now),
            "none" => {}
            "outgoing" => return Err("request sent".into()),
            "active" => return Err("already trading".into()),
            _ => return Err("you are trading".into()),
        }
        if !self.near(peer) {
            return Err(FAR_TEXT.into());
        }
        self.send(json!({"k": "ask", "to": peer, "s": sid}));
        self.outgoing = Some(TradeAsk { peer: peer.into(), s: sid, at: now });
        self.said.push(format!("You offered to trade with {name}."));
        Ok(())
    }

    /// mgr.accept: taking an ask up takes my own pending ask back.
    pub fn accept(&mut self, peer: &str, _now: f64) -> Result<(), String> {
        if self.incoming_get(peer).is_none() || self.live().is_some() {
            return Err("gone".into());
        }
        if !self.near(peer) {
            return Err(FAR_TEXT.into());
        }
        let Some(a) = self.incoming_take(peer) else { return Err("gone".into()) };
        self.send(json!({"k": "yes", "to": peer, "s": a.s}));
        if let Some(o) = self.outgoing.take() {
            self.send(json!({"k": "cancel", "to": o.peer, "s": o.s}));
        }
        self.session = Some(TradeSess::new(&a.s, peer, false));
        Ok(())
    }

    /// mgr.decline.
    pub fn decline(&mut self, peer: &str) -> bool {
        let Some(a) = self.incoming_take(peer) else { return false };
        self.send(json!({"k": "no", "to": peer, "s": a.s}));
        true
    }

    /// TradeSession._enqueue: a session frame, addressed.
    fn sess_send(&mut self, mut d: Value) {
        let Some(s) = self.session.as_ref() else { return };
        d["to"] = json!(s.peer);
        d["s"] = json!(s.sid);
        self.send(d);
    }

    /// TradeSession._finish / _end: the session over, the peer told unless it is the one answering.
    fn end(&mut self, why: &str, tell: bool, text: Option<String>, name: &str) {
        if tell {
            self.sess_send(json!({"k": "cancel", "why": why}));
        }
        let line = text.unwrap_or_else(|| {
            if why == "cancelled" {
                "You canceled the trade.".into()
            } else {
                trade_why_text(why, name)
            }
        });
        if let Some(s) = self.session.as_mut() {
            s.phase = "cancelled";
            s.last = line.clone();
        }
        if why != "cancelled" || !tell {
            self.said.push(line);
        }
    }

    /// TradeSession.setOffer, gold only (see the module's shortcut).
    pub fn set_gold(&mut self, g: i64, held: i64) -> Result<(), String> {
        let s = self.session.as_mut().filter(|s| s.phase == "open").ok_or("The trade is over.")?;
        if s.my_confirm {
            return Err("You have confirmed. Cancel the trade to change your offer.".into());
        }
        if g < 0 {
            return Err("That is not an amount of gold.".into());
        }
        if g > held {
            return Err("You do not have that much gold.".into());
        }
        s.my_gold = g;
        s.rev += 1.0;
        s.unlock_both();
        let r = s.rev;
        self.sess_send(json!({"k": "offer", "r": r, "items": [], "g": g}));
        Ok(())
    }

    /// TradeSession.lock: refused on an empty table or out of range.
    pub fn lock(&mut self, name: &str) -> Result<(), String> {
        let near = self.session.as_ref().is_some_and(|s| self.near(&s.peer));
        let s = self.session.as_mut().filter(|s| s.phase == "open" && !s.my_lock).ok_or("")?;
        if !s.has_content() {
            return Err("Nothing is being traded.".into());
        }
        if !near {
            return Err(format!("You must stay within {TRADE_RANGE_M} m of {name} to trade."));
        }
        s.my_lock = true;
        let (r, o) = (s.rev, s.their_rev);
        self.sess_send(json!({"k": "lock", "r": r, "o": o, "l": 1}));
        Ok(())
    }

    /// TradeSession.unlock.
    pub fn unlock(&mut self) -> bool {
        let Some(s) = self.session.as_mut().filter(|s| s.phase == "open" && s.my_lock && !s.my_confirm) else {
            return false;
        };
        s.my_lock = false;
        s.their_confirm = false;
        let (r, o) = (s.rev, s.their_rev);
        self.sess_send(json!({"k": "lock", "r": r, "o": o, "l": 0}));
        true
    }

    /// TradeSession.confirm. shortcut: the realm's settle is not ported, so the final press is refused in words.
    pub fn confirm(&mut self) -> Result<(), String> {
        let _ = self.session.as_ref().filter(|s| s.phase == "open" && s.both_locked() && !s.my_confirm).ok_or("")?;
        Err("This build cannot finish a trade yet. Cancel it and trade in the browser game.".into())
    }

    /// TradeSession.cancel while negotiating (a confirm never leaves here, so there is no withdraw to wait on).
    pub fn cancel(&mut self, why: &str, name: &str) -> bool {
        if self.session.as_ref().is_none_or(|s| s.phase != "open") {
            return false;
        }
        self.end(why, true, None, name);
        true
    }

    /// mgr.onFrame: a projected trade frame from `from`, addressed to me.
    pub fn on_frame(&mut self, from: &str, d: &Value, name: &str, now: f64) {
        let k = d.get("k").and_then(Value::as_str).unwrap_or("");
        let s = d.get("s").and_then(Value::as_str).unwrap_or("").to_string();
        let live = self.live().map(|l| (l.peer.clone(), l.sid.clone()));
        match k {
            "ask" => {
                if live.is_some() {
                    return self.send(json!({"k": "no", "to": from, "s": s}));
                }
                if !self.near(from) {
                    return self.send(json!({"k": "cancel", "to": from, "s": s, "why": "range"}));
                }
                if self.outgoing.as_ref().is_some_and(|o| o.peer == from) {
                    // crossed asks: the smaller id keeps its own ask, the other takes it up
                    if *from < *self.me.as_str() {
                        self.outgoing = None;
                        self.incoming.push(TradeAsk { peer: from.into(), s, at: now });
                        let _ = self.accept(from, now);
                    }
                    return;
                }
                if self.incoming.len() >= 4 && self.incoming_get(from).is_none() {
                    return;
                }
                let fresh = self.incoming_take(from).is_none();
                self.incoming.push(TradeAsk { peer: from.into(), s, at: now });
                if fresh {
                    self.said.push(format!("{name} wants to trade. Press F on them to accept."));
                }
            }
            "yes" => {
                if live.is_none() && self.outgoing.as_ref().is_some_and(|o| o.peer == from && o.s == s) {
                    self.outgoing = None;
                    self.session = Some(TradeSess::new(&s, from, true));
                    return;
                }
                if live.as_ref().is_some_and(|(p, sid)| p == from && *sid == s) {
                    return;
                }
                let why = if live.is_some() { "busy" } else { "timeout" };
                self.send(json!({"k": "cancel", "to": from, "s": s, "why": why}));
            }
            "no" => {
                if self.outgoing.as_ref().is_some_and(|o| o.peer == from && o.s == s) {
                    self.outgoing = None;
                    self.said.push(trade_why_text("declined", name));
                }
            }
            "cancel" if live.as_ref().is_some_and(|(p, _)| p == from) => self.receive(d, name),
            "cancel" => {
                let why = d.get("why").and_then(Value::as_str).unwrap_or("cancelled");
                if self.outgoing.as_ref().is_some_and(|o| o.peer == from && o.s == s) {
                    self.outgoing = None;
                    self.said.push(trade_why_text(why, name));
                } else if self.incoming_get(from).is_some_and(|a| a.s == s) {
                    self.incoming_take(from);
                    if why == "timeout" {
                        self.said.push(format!("{name}'s trade offer expired."));
                    }
                }
            }
            _ if live.as_ref().is_some_and(|(p, _)| p == from) => self.receive(d, name),
            _ => {}
        }
    }

    /// TradeSession.receive: the live session's frames, with the older-build refusal first.
    fn receive(&mut self, d: &Value, name: &str) {
        let Some(sess) = self.session.as_mut().filter(|x| !x.is_over()) else { return };
        if d.get("s").and_then(Value::as_str) != Some(sess.sid.as_str()) {
            return;
        }
        let k = d.get("k").and_then(Value::as_str).unwrap_or("");
        let r = d.get("r").and_then(Value::as_f64).unwrap_or(-1.0);
        let o = d.get("o").and_then(Value::as_f64).unwrap_or(-1.0);
        if sess.phase == "open" && matches!(k, "offer" | "lock" | "confirm") && r < REALM_TRADE_REV_BASE {
            return self.end("refused", true, Some(OLDER_BUILD_TRADE_TEXT.into()), name);
        }
        match k {
            "offer" if sess.phase == "open" && r > sess.their_rev => {
                sess.their_items = d.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
                sess.their_gold = d.get("g").and_then(Value::as_i64).unwrap_or(0);
                sess.their_rev = r;
                sess.unlock_both();
            }
            "lock" if sess.phase == "open" && r == sess.their_rev && o == sess.rev => {
                sess.their_lock = d.get("l").and_then(Value::as_i64) == Some(1);
                if !sess.their_lock {
                    sess.their_confirm = false;
                    sess.my_confirm = false;
                }
            }
            "confirm" if sess.phase == "open" && sess.both_locked() && r == sess.their_rev && o == sess.rev => {
                sess.their_confirm = true;
            }
            "cancel" if sess.phase == "open" => {
                let why = d.get("why").and_then(Value::as_str).unwrap_or("cancelled").to_string();
                let text = if why == "refused" { trade_refused_text(name) } else { trade_why_text(&why, name) };
                self.end(&why, true, Some(text), name);
            }
            _ => {}
        }
    }

    /// mgr.tick: asks past ASK_TTL_MS go, and a live trade ends the frame the peer is out of range.
    pub fn tick(&mut self, now: f64, name_of: impl Fn(&str) -> String) {
        if let Some(o) = self.outgoing.take_if(|o| now - o.at > ASK_TTL_MS) {
            self.send(json!({"k": "cancel", "to": o.peer, "s": o.s, "why": "timeout"}));
            let secs = ASK_TTL_MS / 1000.0;
            self.said.push(format!(
                "{} did not accept within {secs} seconds. The trade offer is withdrawn.",
                name_of(&o.peer)
            ));
        }
        let (old, keep): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.incoming).into_iter().partition(|a| now - a.at > ASK_TTL_MS);
        self.incoming = keep;
        for a in old {
            self.said.push(format!("{}'s trade offer expired.", name_of(&a.peer)));
        }
        if let Some(peer) = self.session.as_ref().filter(|s| s.phase == "open").map(|s| s.peer.clone()) {
            if !self.near(&peer) {
                self.end("range", true, None, &name_of(&peer));
            }
        }
    }

    /// mgr.peerGone.
    pub fn peer_gone(&mut self, peer: &str, name: &str) {
        self.incoming_take(peer);
        self.outgoing.take_if(|o| o.peer == peer);
        if self.session.as_ref().is_some_and(|s| s.phase == "open" && s.peer == peer) {
            self.end("left", false, None, name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> TradeBook {
        let mut b = TradeBook { relay_ok: true, me: "m".into(), ..TradeBook::default() };
        b.near.insert("p".into(), true);
        b
    }

    #[test]
    fn an_old_relay_and_a_far_peer_are_refused() {
        let mut b = book();
        b.relay_ok = false;
        assert_eq!(b.actions_for("p").1.as_deref(), Some("relay not updated"));
        b.relay_ok = true;
        b.near.insert("p".into(), false);
        assert_eq!(b.request("p", "s".into(), "P", 0.0), Err(FAR_TEXT.into()));
        b.on_frame("p", &json!({"k": "ask", "s": "x"}), "P", 0.0);
        assert!(b.incoming.is_empty());
        assert_eq!(b.take_routes().len(), 1);
    }

    #[test]
    fn an_ask_answered_opens_a_session_and_an_older_build_ends_it() {
        let mut b = book();
        b.request("p", "abc".into(), "P", 0.0).unwrap();
        b.on_frame("p", &json!({"k": "yes", "s": "abc"}), "P", 1.0);
        assert_eq!(b.state_for("p"), "active");
        b.set_gold(5, 10).unwrap();
        b.on_frame("p", &json!({"k": "offer", "s": "abc", "r": 1, "items": [], "g": 0}), "P", 2.0);
        assert_eq!(b.session.as_ref().unwrap().phase, "cancelled");
        assert_eq!(b.said.last().map(String::as_str), Some(OLDER_BUILD_TRADE_TEXT));
    }

    #[test]
    fn a_trade_ends_out_of_range_and_asks_time_out() {
        let mut b = book();
        b.on_frame("p", &json!({"k": "ask", "s": "q"}), "P", 0.0);
        b.accept("p", 0.0).unwrap();
        b.near.insert("p".into(), false);
        b.tick(1.0, |_| "P".into());
        assert!(b.live().is_none());
        b.near.insert("p".into(), true);
        b.request("p", "z".into(), "P", 0.0).unwrap();
        b.tick(ASK_TTL_MS + 1.0, |_| "P".into());
        assert!(b.outgoing.is_none());
    }
}
