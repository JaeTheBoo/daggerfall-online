//! pkg-panels-open: the player trade's escrow run by the driver (src/systems/realmSaves.js realmTradeEscrow over the
//! home's lend, dfo-net ui/escrow_open.rs). The TradeBook's calls are drained each frame. A hold checkpoints the save
//! as it stands, then the lend is asked on the same socket, so the home commits that checkpoint before it lends. A
//! settle takes the goods out of the save itself (tradePack.js take); the outcome gives what came in (give), gives the
//! goods back on a refusal (restore), and keeps them out when the answer is unknown (the realm's copy decides).

use dfo_net::ui::escrow_open::{EscrowCmd, HalfStep, RealmEscrow, RealmHalf};
use dfo_net::ui::trade_pack_open::{key_of, EntityPack, PackHandle, TradePack};
use dfo_net::ui::Ask;
use serde_json::Value;

/// What the driver does with a step.
#[derive(Debug, Default)]
pub struct EscrowOut {
    /// Checkpoint the save now, before the frames go.
    pub checkpoint: bool,
    pub home: Vec<String>,
    pub asks: Vec<Ask>,
    /// The answer for TradeBook::settled.
    pub outcome: Option<Value>,
}

/// The escrow the driver runs.
#[derive(Debug, Default)]
pub struct EscrowRun {
    pub escrow: RealmEscrow,
    half: Option<RealmHalf>,
    taken: Option<PackHandle>,
    n: i64,
}

impl EscrowRun {
    /// Whether a half holds the save (no other checkpoint goes meanwhile: the session's transaction).
    pub fn busy(&self) -> bool {
        self.half.is_some()
    }

    /// Each frame: whether a hold may begin now.
    pub fn allow(&self, ready: bool) {
        let mut b = self.escrow.0.lock().unwrap_or_else(|e| e.into_inner());
        b.can_hold = ready && self.half.is_none();
    }

    fn steps(&mut self, steps: Vec<HalfStep>, entity: &mut Option<Value>, out: &mut EscrowOut) {
        for s in steps {
            match s {
                HalfStep::Send(f) => out.home.push(f),
                HalfStep::Call(a) => out.asks.push(*a),
                HalfStep::Outcome(o) => {
                    self.outcome(&o, entity);
                    out.outcome = Some(o);
                }
            }
        }
        if self.half.as_ref().is_some_and(RealmHalf::done) {
            self.half = None;
        }
    }

    /// The TradeBook's calls since the last frame, for the record `id`.
    pub fn drain(&mut self, id: Option<&str>, entity: &mut Option<Value>, now: f64) -> EscrowOut {
        let cmds = std::mem::take(&mut self.escrow.0.lock().unwrap_or_else(|e| e.into_inner()).cmds);
        let mut out = EscrowOut::default();
        for c in cmds {
            match c {
                EscrowCmd::Hold => {
                    let Some(id) = id else { continue };
                    self.n += 1;
                    let (h, lend) = RealmHalf::begin(id, self.n);
                    self.half = Some(h);
                    out.checkpoint = true;
                    out.home.push(lend);
                }
                EscrowCmd::Settle(half) => {
                    self.taken = entity.as_mut().and_then(|e| take(e, &half));
                    // the save could not give what the window offered: a null half, nothing asked
                    let half = self.taken.is_some().then_some(half);
                    let refused = half.is_none();
                    let s = self.half.as_mut().map(|h| h.give(half, now)).unwrap_or_default();
                    self.steps(s, entity, &mut out);
                    if refused {
                        let o = serde_json::json!({ "ok": false, "why": "goods",
                            "text": dfo_net::ui::escrow_open::realm_trade_refusal_text("goods", None) });
                        out.outcome = Some(o);
                    }
                }
                EscrowCmd::Release => {
                    let s = self.half.as_mut().map(|h| h.give(None, now)).unwrap_or_default();
                    self.steps(s, entity, &mut out);
                }
                // realmTradeEscrow.abandon: the session ends; a join reads the realm's copy
                EscrowCmd::Abandon => self.taken = None,
            }
        }
        out
    }

    /// A home frame: Some when it was this half's.
    pub fn heard(&mut self, text: &str, entity: &mut Option<Value>, now: f64) -> Option<EscrowOut> {
        let s = self.half.as_mut()?.heard(text, now)?;
        let mut out = EscrowOut::default();
        self.steps(s, entity, &mut out);
        Some(out)
    }

    /// The service's answer.
    pub fn answered(&mut self, ask: &Ask, v: &Value, entity: &mut Option<Value>, now: f64) -> EscrowOut {
        let mut out = EscrowOut::default();
        let s = self.half.as_mut().map(|h| h.answered(ask, v, now)).unwrap_or_default();
        self.steps(s, entity, &mut out);
        out
    }

    /// The clock.
    pub fn tick(&mut self, entity: &mut Option<Value>, now: f64) -> EscrowOut {
        let mut out = EscrowOut::default();
        let s = self.half.as_mut().map(|h| h.tick(now)).unwrap_or_default();
        self.steps(s, entity, &mut out);
        out
    }

    /// TradeSession._settled on the save itself.
    fn outcome(&mut self, o: &Value, entity: &mut Option<Value>) {
        let taken = self.taken.take();
        let Some(e) = entity.as_mut() else { return };
        let mut pack = EntityPack::new(std::mem::take(e));
        if o["ok"] == Value::Bool(true) {
            let recs = o["items"].as_array().cloned().unwrap_or_default();
            if let Some(items) = if recs.is_empty() { Some(Vec::new()) } else { pack.unwire(&recs) } {
                pack.give(&items, o["gold"].as_i64().unwrap_or(0));
            }
        } else if o["unknown"] != Value::Bool(true) {
            if let Some(h) = taken {
                pack.restore(h);
            }
        }
        *e = pack.entity;
    }
}

/// tradePack.js take over the half's own picks: each offered record from the place its checkpoint held it.
fn take(e: &mut Value, half: &Value) -> Option<PackHandle> {
    let items = e["items"].as_array().cloned().unwrap_or_default();
    let give = half["give"]["items"].as_array().cloned().unwrap_or_default();
    let pick = half["pick"].as_array().cloned().unwrap_or_default();
    if give.len() != pick.len() {
        return None;
    }
    let mut entries = Vec::new();
    for (rec, at) in give.iter().zip(&pick) {
        let i = usize::try_from(at.as_i64()?).ok()?;
        let it = items.get(i)?;
        let n = rec["stackCount"].as_i64().unwrap_or(1).max(1);
        entries.push((key_of(i, it), n));
    }
    let mut pack = EntityPack::new(std::mem::take(e));
    let h = pack.take(&entries, half["give"]["gold"].as_i64().unwrap_or(0));
    *e = pack.entity;
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use dfo_net::ui::trade_open::TradeEscrow;
    use serde_json::json;

    #[test]
    fn a_settle_takes_from_the_save_and_a_refusal_gives_it_back() {
        let mut r = EscrowRun::default();
        r.allow(true);
        let mut e = Some(json!({ "items": [{ "id": 7, "group": "Gems", "templateIndex": 0 }], "goldPieces": 50 }));
        let mut esc = r.escrow.clone();
        assert!(esc.hold());
        let o = r.drain(Some("c1"), &mut e, 0.0);
        assert!(o.checkpoint && o.home.len() == 1);
        let half = json!({ "sid": "s", "give": { "items": [{ "id": 7 }], "gold": 10 }, "get": { "items": [], "gold": 0 }, "pick": [0] });
        esc.settle(half);
        r.drain(Some("c1"), &mut e, 0.0);
        assert_eq!(e.as_ref().unwrap()["items"], json!([]));
        assert_eq!(e.as_ref().unwrap()["goldPieces"], json!(40));
        let o = r.heard(r#"{"t":"lent","n":2000001,"lease":"L","seq":3}"#, &mut e, 0.0).unwrap();
        let a = o.asks[0].clone();
        let o = r.answered(&a, &json!({ "ok": true, "data": { "state": "refused", "why": "moved" } }), &mut e, 1.0);
        assert!(o.outcome.is_some());
        assert_eq!(e.as_ref().unwrap()["items"].as_array().unwrap().len(), 1);
        assert_eq!(e.as_ref().unwrap()["goldPieces"], json!(50));
    }
}
