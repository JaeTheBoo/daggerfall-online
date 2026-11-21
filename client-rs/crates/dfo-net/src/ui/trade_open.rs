//! The player trade behind the social menu's trade row (src/net/tradeSession.js createTradeManager and TradeSession):
//! the asks in and out, the one live session's offer, lock, confirm and cancel, the range rule (TRADE_RANGE_M) and the
//! two version refusals (world.js tradeActionsFor `relay not updated`, TradeSession.receive OLDER_BUILD_TRADE_TEXT).
//!
//! Every frame leaves as `send_directed("trade", d)`. The client sends intents only: the realm settles the goods.
//! An offer carries items through the pack (trade_pack_open.rs wire/unwire). Both confirms hand the goods to the
//! realm's escrow ([`TradeEscrow`], TradeSession._settle): the realm moves both records or neither, and the client
//! only gives what its answer names. No commit frame is ever goods here.
//! shortcut: the client wires no escrow yet (the home's lend of POST /v1/realm/trade with its `waiting` poll), so a
//! confirm is refused in words online; upgrade when the driver lends the trade call.

use std::collections::HashMap;

use dfo_economy::trade::{
    trade_refused_text, trade_why_text, ASK_TTL_MS, COMMIT_WAIT_MS, OLDER_BUILD_TRADE_TEXT, REALM_TRADE_REV_BASE,
    TRADE_RANGE_M,
};
use serde_json::{json, Value};

use super::trade_pack_open::{PackHandle, TradePack};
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
    /// 'open' | 'committing' | 'done' | 'cancelled'.
    pub phase: &'static str,
    pub rev: f64,
    pub their_rev: f64,
    /// My offer: `(key, count)` over my pack, and its records as they went on the wire.
    pub mine: Vec<(u64, i64)>,
    pub mine_wire: Vec<Value>,
    pub my_gold: i64,
    pub their_gold: i64,
    /// Their records as my game mints them (pack.unwire), and as they came (`_theirRaw`).
    pub their_items: Vec<Value>,
    pub their_raw: Vec<Value>,
    pub my_lock: bool,
    pub their_lock: bool,
    pub my_confirm: bool,
    pub their_confirm: bool,
    /// `_withdrawn`: my cancel after my confirm left, waiting on the peer's answer.
    pub withdrawn: Option<(String, f64)>,
    /// `_settling`: the half is with the realm; only its answer ends this.
    pub settling: bool,
    handle: Option<PackHandle>,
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
            mine: Vec::new(),
            mine_wire: Vec::new(),
            my_gold: 0,
            their_gold: 0,
            their_items: Vec::new(),
            their_raw: Vec::new(),
            my_lock: false,
            their_lock: false,
            my_confirm: false,
            their_confirm: false,
            withdrawn: None,
            settling: false,
            handle: None,
            last: String::new(),
        }
    }
    pub fn is_over(&self) -> bool {
        matches!(self.phase, "done" | "cancelled")
    }
    pub fn both_locked(&self) -> bool {
        self.my_lock && self.their_lock
    }
    pub fn has_content(&self) -> bool {
        !self.mine.is_empty() || self.my_gold > 0 || self.their_gold > 0 || !self.their_items.is_empty()
    }
    /// `withdrawing`.
    pub fn withdrawing(&self) -> bool {
        self.withdrawn.is_some() && self.phase == "open"
    }
    fn unlock_both(&mut self) {
        self.my_lock = false;
        self.their_lock = false;
        self.my_confirm = false;
        self.their_confirm = false;
    }
}

/// The realm's escrow (realmSaves.js realmTradeEscrow): `hold` checkpoints the save as it stands and begins the
/// session's hold (false: it cannot now), `settle` hands the half to the service, `release` gives back a hold whose
/// goods could not be reserved, `abandon` ends the realm session. The answer comes back by [`TradeBook::settled`].
pub trait TradeEscrow {
    fn hold(&mut self) -> bool;
    fn settle(&mut self, half: Value);
    fn release(&mut self);
    fn abandon(&mut self);
}

/// createTradeManager's state, with what the host gives it each frame.
#[derive(Default)]
pub struct TradeBook {
    /// The pack the offer is made from (world.js tradePack); the client sets it each frame.
    pub pack: Option<Box<dyn TradePack + Send>>,
    /// The realm's escrow. None: Confirm is refused in words (see the module's note).
    pub escrow: Option<Box<dyn TradeEscrow + Send>>,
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
    /// The clock the last tick read, ms.
    pub now: f64,
    out: Vec<Value>,
}

impl std::fmt::Debug for TradeBook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TradeBook").field("session", &self.session).field("escrow", &self.escrow.is_some()).finish()
    }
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

    /// TradeSession._end: the session over as cancelled, the peer told unless it is the one answering.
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
        // the player's own cancel is said by the window closing
        self.finish("cancelled", Some(line), why == "cancelled" && tell);
    }

    /// TradeSession._finish: goods reserved and not with the realm come back whichever way it ends.
    fn finish(&mut self, phase: &'static str, text: Option<String>, silent: bool) {
        let Some(s) = self.session.as_mut().filter(|s| !s.is_over()) else { return };
        s.phase = phase;
        let back = if s.settling { None } else { s.handle.take() };
        if let Some(t) = &text {
            s.last = t.clone();
        }
        if let (Some(h), Some(p)) = (back, self.pack.as_mut()) {
            p.restore(h);
        }
        if let (Some(t), false) = (text, silent) {
            self.said.push(t);
        }
    }

    /// TradeSession.setOffer: my offer replaced; every change unlocks both sides. A refusal leaves it as it was.
    pub fn set_offer(&mut self, entries: &[(u64, i64)], g: i64) -> Result<(), String> {
        let s = self.session.as_ref().filter(|s| s.phase == "open").ok_or("The trade is over.")?;
        if s.my_confirm {
            return Err("You have confirmed. Cancel the trade to change your offer.".into());
        }
        let pack = self.pack.as_ref().ok_or("That cannot be traded.")?;
        if g < 0 {
            return Err("That is not an amount of gold.".into());
        }
        if g > pack.gold() {
            return Err("You do not have that much gold.".into());
        }
        let mut clean: Vec<(u64, i64)> = Vec::new();
        for &(key, count) in entries {
            if clean.iter().any(|e| e.0 == key) {
                return Err("That item is already offered.".into());
            }
            if let Some(no) = pack.offerable(key) {
                return Err(no);
            }
            let have = pack.have(key).unwrap_or(0);
            if count < 1 || count > have {
                return Err("You do not have that many.".into());
            }
            clean.push((key, count));
        }
        let wired = if clean.is_empty() { Vec::new() } else { pack.wire(&clean).ok_or("That cannot be traded.")? };
        if !dfo_economy::trade::offer_fits(&Value::Array(wired.clone()), g as f64, &s.peer, &s.sid, s.rev) {
            return Err(dfo_economy::trade::OFFER_TOO_BIG_TEXT.into());
        }
        let s = self.session.as_mut().expect("checked above");
        s.mine = clean;
        s.mine_wire = wired.clone();
        s.my_gold = g;
        s.rev += 1.0;
        s.unlock_both();
        let r = s.rev;
        self.sess_send(json!({"k": "offer", "r": r, "items": wired, "g": g}));
        Ok(())
    }

    /// The gold box: setOffer with the items as they stand.
    pub fn set_gold(&mut self, g: i64) -> Result<(), String> {
        let mine = self.session.as_ref().map(|s| s.mine.clone()).unwrap_or_default();
        self.set_offer(&mine, g)
    }

    /// The window's Offer of `count` of a piece (enhancedPlayerTrade.js stage): setOffer with it added.
    pub fn offer_item(&mut self, key: u64, count: i64) -> Result<(), String> {
        let (mut mine, g) = self.session.as_ref().map(|s| (s.mine.clone(), s.my_gold)).unwrap_or_default();
        mine.retain(|e| e.0 != key);
        mine.push((key, count));
        self.set_offer(&mine, g)
    }

    /// The window's Remove: setOffer without the piece.
    pub fn remove_item(&mut self, key: u64) -> Result<(), String> {
        let (mut mine, g) = self.session.as_ref().map(|s| (s.mine.clone(), s.my_gold)).unwrap_or_default();
        mine.retain(|e| e.0 != key);
        self.set_offer(&mine, g)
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
        let fits = self.pack.as_ref().is_some_and(|p| p.fits(&s.their_items, s.their_gold, &s.mine, s.my_gold));
        if !fits {
            return Err("You cannot carry that much.".into());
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

    /// TradeSession.confirm: the final press, both locked. The realm settles once the peer has confirmed too.
    // shortcut: with no escrow wired (the client's realm settle), the press is refused in words and nothing moves.
    pub fn confirm(&mut self, name: &str) -> Result<(), String> {
        let near = self.session.as_ref().is_some_and(|s| self.near(&s.peer));
        let s = self.session.as_mut().filter(|s| s.phase == "open" && s.both_locked() && !s.my_confirm).ok_or("")?;
        if self.escrow.is_none() {
            return Err("This build cannot finish a trade yet. Cancel it and trade in the browser game.".into());
        }
        if !near {
            return Err(format!("You must stay within {TRADE_RANGE_M} m of {name} to trade."));
        }
        s.my_confirm = true;
        let (r, o) = (s.rev, s.their_rev);
        self.sess_send(json!({"k": "confirm", "r": r, "o": o}));
        self.maybe_commit(name);
        Ok(())
    }

    /// TradeSession.cancel: free while negotiating. Once my confirm has left, the cancel is asked and the peer's
    /// answer ends it (a frame here leaves the moment it is routed, so a confirm made has always left).
    pub fn cancel(&mut self, why: &str, name: &str) -> Result<bool, String> {
        let now = self.now;
        let Some(s) = self.session.as_mut() else { return Err(String::new()) };
        if s.phase != "open" {
            return Err(if s.phase == "committing" {
                "The goods are already changing hands.".into()
            } else {
                String::new()
            });
        }
        if s.my_confirm {
            if s.withdrawn.is_none() {
                s.withdrawn = Some((why.to_string(), now));
                self.sess_send(json!({"k": "cancel", "why": why}));
            }
            return Ok(true);
        }
        self.end(why, true, None, name);
        Ok(false)
    }

    /// TradeSession._maybeCommit with the realm's escrow (_settle). No range check here: both confirms were given in
    /// range, and the peer may already have handed its half over.
    fn maybe_commit(&mut self, name: &str) {
        let Some(s) = self.session.as_ref() else { return };
        if s.phase != "open" || !(s.my_confirm && s.their_confirm && s.both_locked()) {
            return;
        }
        let Some(escrow) = self.escrow.as_mut() else { return };
        // _settle: the save as it stands is checkpointed first, while the goods are still in the pack
        if !escrow.hold() {
            self.end("refused", true, None, name);
            self.said.push("The realm cannot take a trade right now. Nothing changed hands.".into());
            return;
        }
        let (mine, gold) = (s.mine.clone(), s.my_gold);
        let pick = self.pack.as_ref().map(|p| p.picks(&mine)).unwrap_or_default();
        let handle = self.pack.as_mut().and_then(|p| p.take(&mine, gold));
        let Some(handle) = handle else {
            if let Some(e) = self.escrow.as_mut() {
                e.release();
            }
            self.end("refused", true, None, name);
            self.said.push("Your goods changed. The trade is off.".into());
            return;
        };
        let s = self.session.as_mut().expect("checked above");
        s.handle = Some(handle);
        s.phase = "committing";
        s.settling = true;
        let half = json!({
            "sid": s.sid,
            "give": { "items": s.mine_wire, "gold": s.my_gold },
            "get": { "items": s.their_raw, "gold": s.their_gold },
            "pick": pick,
        });
        if let Some(e) = self.escrow.as_mut() {
            e.settle(half);
        }
    }

    /// TradeSession._settled: the realm's answer `{ ok, items, gold }`, `{ ok: false, text }` (nothing moved) or
    /// `{ ok: false, unknown: true }`. Goods it moved are never restored; a refusal restores them; an unknown answer
    /// keeps them out (the realm's copy decides, and a join reads it).
    pub fn settled(&mut self, r: &Value, name: &str) {
        let Some(s) = self.session.as_mut().filter(|s| !s.is_over() && s.settling) else { return };
        let handle = s.handle.take();
        if r["ok"] == json!(true) {
            let recs = r["items"].as_array().cloned().unwrap_or_default();
            let items =
                if recs.is_empty() { Some(Vec::new()) } else { self.pack.as_ref().and_then(|p| p.unwire(&recs)) };
            let Some(items) = items else {
                if let Some(e) = self.escrow.as_mut() {
                    e.abandon();
                }
                let t = format!(
                    "The realm has {name}'s goods, but your game could not receive them. Rejoin to load the trade from the realm."
                );
                return self.finish("done", Some(t), false);
            };
            if let Some(p) = self.pack.as_mut() {
                p.give(&items, r["gold"].as_i64().unwrap_or(0));
            }
            return self.finish("done", Some(format!("Trade with {name} complete.")), false);
        }
        if r["unknown"] == json!(true) {
            let t = "The realm did not answer. Your trade stands as the realm recorded it.".to_string();
            return self.finish("done", Some(t), false);
        }
        if let (Some(h), Some(p)) = (handle, self.pack.as_mut()) {
            p.restore(h);
        }
        let t = r["text"]
            .as_str()
            .filter(|t| !t.is_empty())
            .unwrap_or("The realm refused the trade. Nothing changed hands.");
        self.finish("cancelled", Some(t.to_string()), false);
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
                let raw = d.get("items").and_then(Value::as_array).cloned().unwrap_or_default();
                let items =
                    if raw.is_empty() { Some(Vec::new()) } else { self.pack.as_ref().and_then(|p| p.unwire(&raw)) };
                let Some(items) = items else {
                    return self.end("refused", true, Some(dfo_economy::trade::trade_unreadable_text(name)), name);
                };
                let sess = self.session.as_mut().expect("live above");
                sess.their_items = items;
                sess.their_raw = raw;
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
                self.maybe_commit(name);
            }
            // my own withdrawal answered ends it as I asked
            "cancel" if sess.phase == "open" && sess.withdrawn.is_some() => {
                let why = sess.withdrawn.as_ref().map(|w| w.0.clone()).unwrap_or_default();
                self.end(&why, false, None, name);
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
        self.now = now;
        // TradeSession.tick: a withdrawal nobody answers is given up when a commit would be
        let late = self.session.as_ref().and_then(|s| {
            s.withdrawn
                .as_ref()
                .filter(|w| s.phase == "open" && now - w.1 > COMMIT_WAIT_MS)
                .map(|w| (w.0.clone(), s.peer.clone()))
        });
        if let Some((why, peer)) = late {
            self.end(&why, false, None, &name_of(&peer));
        }
        if let Some(peer) = self.session.as_ref().filter(|s| s.phase == "open").map(|s| s.peer.clone()) {
            if !self.near(&peer) {
                let _ = self.cancel("range", &name_of(&peer));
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
        b.pack = Some(Box::new(EntityPack::new(json!({"goldPieces": 10}))));
        b.set_gold(5).unwrap();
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

    use super::super::trade_pack_open::EntityPack;
    use std::sync::{Arc, Mutex};

    /// A local realm (server-account realmTrade.js's settle, cut to the law the test pins): both halves of one sid
    /// held, each side's give must be the other's get, then both are answered with what the other gave.
    #[derive(Default)]
    struct Realm {
        halves: Vec<(String, Value)>,
    }
    struct Escrow(Arc<Mutex<Realm>>, &'static str);
    impl TradeEscrow for Escrow {
        fn hold(&mut self) -> bool {
            true
        }
        fn settle(&mut self, half: Value) {
            self.0.lock().unwrap().halves.push((self.1.to_string(), half));
        }
        fn release(&mut self) {}
        fn abandon(&mut self) {}
    }
    impl Realm {
        fn answer(&self, me: &str) -> Value {
            let mine = &self.halves.iter().find(|h| h.0 == me).unwrap().1;
            let Some((_, theirs)) = self.halves.iter().find(|h| h.0 != me) else { return json!({"ok": false}) };
            if mine["give"] != theirs["get"] || mine["get"] != theirs["give"] {
                return json!({"ok": false, "text": "refused"});
            }
            json!({"ok": true, "items": theirs["give"]["items"], "gold": theirs["give"]["gold"]})
        }
    }

    fn player(
        me: &str,
        peer: &str,
        items: Value,
        gold: i64,
        realm: &Arc<Mutex<Realm>>,
        tag: &'static str,
    ) -> TradeBook {
        let mut b = TradeBook { relay_ok: true, me: me.into(), ..TradeBook::default() };
        b.near.insert(peer.into(), true);
        b.pack = Some(Box::new(EntityPack::new(json!({"items": items, "goldPieces": gold}))));
        b.escrow = Some(Box::new(Escrow(realm.clone(), tag)));
        b
    }

    /// Every frame `from` sent, handed to `to`.
    fn pass(from: &mut TradeBook, fid: &str, to: &mut TradeBook) {
        for r in from.take_routes() {
            let UiRoute::RelaySend { arg, .. } = r else { continue };
            to.on_frame(fid, &arg[1], "X", 0.0);
        }
    }

    fn sword() -> Value {
        json!({"group": "Weapons", "templateIndex": 113, "name": "Longsword", "id": 7, "material": 0,
            "currentCondition": 100, "maxCondition": 100, "value": 10, "weightKg": 2.0})
    }

    #[test]
    fn two_local_players_trade_one_item_and_each_pack_ends_with_one_copy() {
        let realm = Arc::new(Mutex::new(Realm::default()));
        let mut a = player("a", "b", json!([sword()]), 0, &realm, "a");
        let mut b = player("b", "a", json!([]), 50, &realm, "b");
        a.request("b", "sid0000001".into(), "B", 0.0).unwrap();
        pass(&mut a, "a", &mut b);
        b.accept("a", 0.0).unwrap();
        pass(&mut b, "b", &mut a);
        a.offer_item(7, 1).unwrap();
        b.set_gold(20).unwrap();
        pass(&mut a, "a", &mut b);
        pass(&mut b, "b", &mut a);
        a.lock("B").unwrap();
        b.lock("A").unwrap();
        pass(&mut a, "a", &mut b);
        pass(&mut b, "b", &mut a);
        a.confirm("B").unwrap();
        pass(&mut a, "a", &mut b);
        b.confirm("A").unwrap();
        pass(&mut b, "b", &mut a);
        // both halves are with the realm, and the goods are out of both packs while it decides
        assert_eq!(realm.lock().unwrap().halves.len(), 2);
        assert_eq!(a.session.as_ref().unwrap().phase, "committing");
        let (ra, rb) = {
            let r = realm.lock().unwrap();
            (r.answer("a"), r.answer("b"))
        };
        a.settled(&ra, "B");
        b.settled(&rb, "A");
        // a frame or answer heard again moves nothing more
        a.settled(&ra, "B");
        b.settled(&rb, "A");
        let pa = a.pack.as_ref().unwrap();
        let pb = b.pack.as_ref().unwrap();
        let n = |p: &dyn TradePack| p.have(7).unwrap_or(0);
        assert_eq!((n(pa.as_ref()), n(pb.as_ref())), (0, 1), "one copy in all, with the receiver");
        assert_eq!((pa.gold(), pb.gold()), (20, 30));
        assert_eq!(a.session.as_ref().unwrap().phase, "done");
    }

    #[test]
    fn a_refused_settle_restores_and_an_unknown_one_keeps_out() {
        let realm = Arc::new(Mutex::new(Realm::default()));
        for (answer, back) in [(json!({"ok": false, "text": "no"}), 1), (json!({"ok": false, "unknown": true}), 0)] {
            let mut a = player("a", "b", json!([sword()]), 0, &realm, "a");
            let mut b = player("b", "a", json!([]), 0, &realm, "b");
            a.request("b", "sid0000002".into(), "B", 0.0).unwrap();
            pass(&mut a, "a", &mut b);
            b.accept("a", 0.0).unwrap();
            pass(&mut b, "b", &mut a);
            a.offer_item(7, 1).unwrap();
            pass(&mut a, "a", &mut b);
            a.lock("B").unwrap();
            b.lock("A").unwrap();
            pass(&mut a, "a", &mut b);
            pass(&mut b, "b", &mut a);
            a.confirm("B").unwrap();
            b.confirm("A").unwrap();
            pass(&mut a, "a", &mut b);
            pass(&mut b, "b", &mut a);
            a.settled(&answer, "B");
            assert_eq!(a.pack.as_ref().unwrap().have(7).unwrap_or(0), back);
            // nothing reaches the receiver unless the realm said so
            assert_eq!(b.pack.as_ref().unwrap().have(7), None);
        }
    }

    #[test]
    fn no_escrow_keeps_confirm_refused() {
        let realm = Arc::new(Mutex::new(Realm::default()));
        let mut a = player("a", "b", json!([sword()]), 0, &realm, "a");
        a.escrow = None;
        a.on_frame("b", &json!({"k": "ask", "s": "q"}), "B", 0.0);
        a.accept("b", 0.0).unwrap();
        a.offer_item(7, 1).unwrap();
        a.lock("B").unwrap();
        a.session.as_mut().unwrap().their_lock = true;
        assert!(a.confirm("B").is_err());
        assert_eq!(a.pack.as_ref().unwrap().have(7), Some(1));
    }
}
