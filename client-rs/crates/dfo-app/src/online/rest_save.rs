//! The join's save with no home holding the character (src/systems/realmSaves.js createRealmSession over the
//! service's `/v1/realm/:id` put): the driver hands it the save as the page holds it, on onlineCheckpoint.js's clock
//! and on a door's ask, and sends the put it answers; the put's answer is told on to the world.

use dfo_net::intent::NetWorld;
use dfo_net::realm_saves::{Answer, Outcome, PutAsk, RealmSession, Ticket, Told};
use serde_json::Value;
use std::sync::Arc;

/// onlineCheckpoint.js ONLINE_CHECKPOINT_MS: the periodic checkpoint.
pub const ONLINE_CHECKPOINT_MS: f64 = 300_000.0;

/// What a save window or a play-as reads of the session (realmSaves.js's `savedAt`, `lost`, `busy`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SaveStatus {
    /// When the last checkpoint landed (the driver's clock, ms).
    pub saved_at: f64,
    /// Why the session ended, once it has.
    pub lost: Option<String>,
    /// A put is out or a save waits for one.
    pub busy: bool,
    /// The last checkpoint's outcome, once settled.
    pub last: Option<Outcome>,
}

/// The session, the put out and the clock.
pub struct RestSave {
    pub session: RealmSession,
    out: bool,
    next_at: f64,
    last: Option<Outcome>,
}

impl RestSave {
    /// The join's answer (`{ id, lease, seq, gzip }`), or None when it names no lease.
    pub fn joined(data: &Value, store: Arc<dyn dfo_net::identity::Storage>, now: f64) -> Option<RestSave> {
        let id = data["id"].as_str()?;
        let lease = data["lease"].as_str()?;
        let seq = data["seq"].as_i64().unwrap_or(0);
        let gzip = data["gzip"].as_bool().unwrap_or(false);
        let session = RealmSession::new(id, lease, seq, gzip, None, Some(store), None, now);
        Some(RestSave { session, out: false, next_at: now + ONLINE_CHECKPOINT_MS, last: None })
    }

    /// realmCheckpoint: the save's text handed to the session; `idle` the clock's, which a save saying nothing new
    /// answers without a put.
    pub fn checkpoint(&mut self, save: &Value, idle: bool, now: f64) {
        self.next_at = now + ONLINE_CHECKPOINT_MS;
        if let Ticket::Now(o) = self.session.checkpoint(&save.to_string(), None, idle, false, now) {
            self.last = Some(o);
        }
    }

    /// The clock's checkpoint is due.
    pub fn due(&self, now: f64) -> bool {
        now >= self.next_at
    }

    /// The put to send now, once none is out.
    pub fn take_put(&mut self) -> Option<PutAsk> {
        if self.out {
            return None;
        }
        let p = self.session.next_put()?;
        self.out = true;
        Some(p)
    }

    /// The put's answer, in the account call's shape.
    pub fn answered(&mut self, v: &Value, now: f64) -> Vec<Told> {
        self.out = false;
        let told = self.session.answered(answer_of(v), now);
        for t in &told {
            if let Told::Settled(_, o) = t {
                self.last = Some(o.clone());
            }
        }
        told
    }

    pub fn status(&self) -> SaveStatus {
        SaveStatus {
            saved_at: self.session.saved_at(),
            lost: self.session.lost().map(str::to_string),
            busy: self.out || self.session.busy() || self.session.waiting(),
            last: self.last.clone(),
        }
    }
}

/// `realmAsk`'s answer from the account call's `{ ok, data }` or `{ ok: false, error, status, seq }`.
pub fn answer_of(v: &Value) -> Answer {
    if v["ok"] == Value::Bool(true) {
        return Answer::landed(v["data"].clone());
    }
    let status = v["status"].as_u64().unwrap_or(0) as u16;
    Answer::refused(v["error"].as_str().unwrap_or("server"), status, v["seq"].as_i64())
}

/// realmSaves.js's host callbacks: a loss said, the locks and the trade hold on the world's rows.
pub fn tell(world: &mut NetWorld, told: Vec<Told>, said: &mut Vec<String>) {
    for t in told {
        match t {
            Told::Lost(why) => said.push(dfo_net::account::account_refusal_text(&why).to_string()),
            Told::LockedKeys(k) => world.pieces_locked = Some(k),
            Told::TradeHeld { now, why, .. } => {
                world.trade_held = now;
                world.trade_held_why = why;
            }
            Told::Settled(..) | Told::PiecesLocked(_) | Told::Answered => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_checkpoint_puts_and_its_answer_lands() {
        let store: Arc<dyn dfo_net::identity::Storage> = Arc::new(dfo_net::identity::MemStorage::new());
        let mut r = RestSave::joined(&json!({ "id": "rA", "lease": "L", "seq": 3 }), store, 0.0).unwrap();
        r.checkpoint(&json!({ "v": 1, "level": 2 }), false, 10.0);
        let p = r.take_put().expect("a put");
        assert!(p.headers.iter().any(|(k, v)| *k == "x-realm-seq" && v == "4"));
        assert!(r.take_put().is_none(), "one out at a time");
        assert!(r.status().busy);
        let told = r.answered(&json!({ "ok": true, "data": { "seq": 4 } }), 20.0);
        assert!(told.iter().any(|t| matches!(t, Told::Settled(_, Outcome::Saved { seq: 4, .. }))));
        assert_eq!(r.status().saved_at, 20.0);
        assert!(!r.status().busy);
        r.checkpoint(&json!({ "v": 1 }), false, 30.0);
        r.take_put();
        let told = r.answered(&json!({ "ok": false, "error": "lease", "status": 409 }), 40.0);
        assert!(told.iter().any(|t| matches!(t, Told::Lost(w) if w == "lease")));
        assert_eq!(r.status().lost.as_deref(), Some("lease"));
    }
}
