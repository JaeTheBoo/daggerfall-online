//! The duel behind the social menu's duel rows (src/net/duel/duelSession.js createDuelManager, wired as world.js wires
//! it): dfo-arena's [`DuelManager`] over this book's host. Frames leave on `send_duel`; the peer's frames come from
//! `onDuel` and the referee's word from `onDuelRef`. The manager holds the ring, the count, the end and the let-go.
//!
//! shortcut: the ring is not walled on the player's motor (world.js clampToRing each frame), and blows are not
//! numbered through `blow`; upgrade when the combat host reads [`DuelBook::ring`].

use std::collections::HashMap;

use dfo_arena::duel::session::{
    ring_centre, world_ground_metres, Duel, DuelEnd, DuelFrame, DuelHost, DuelIn, DuelManager, DuelRefIn, DUEL_RANGE_M,
};
use serde_json::Value;

use super::UiRoute;

/// A duel row: its label, its key, whether it is enabled and why not.
pub type DuelAction = (String, String, bool, Option<String>);

/// The game's side of the duel: what the client measured this frame, and what the manager said and sent.
#[derive(Debug, Default)]
pub struct DuelEnv {
    pub now: f64,
    pub me: String,
    pub names: HashMap<String, String>,
    /// The peers' feet and mine, world frame in natives (NATIVES_PER_M; the client sets them each frame).
    pub feet: HashMap<String, [f64; 3]>,
    pub my_feet: Option<[f64; 3]>,
    /// duelCan: None when I can duel now, else 'outdoors', 'dead' or 'busy'.
    pub can: Option<String>,
    /// online.duelOk.
    pub relay_ok: bool,
    pub said: Vec<String>,
    out: Vec<DuelFrame>,
    seed: u64,
}

impl DuelHost for DuelEnv {
    fn send(&mut self, frame: &DuelFrame) -> bool {
        if !self.relay_ok {
            return false;
        }
        self.out.push(frame.clone());
        true
    }
    fn now(&self) -> f64 {
        self.now
    }
    // CLIENT-DECIDES: a splitmix draw off the clock stands for Math.random (a duel's id only).
    fn rand(&mut self) -> f64 {
        self.seed = self.seed.wrapping_add(0x9E37_79B9_7F4A_7C15) ^ self.now.to_bits();
        let mut z = self.seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn say(&mut self, text: &str) {
        self.said.push(text.to_string());
    }
    fn peer_name(&self, id: &str) -> Option<String> {
        self.names.get(id).cloned()
    }
    fn self_id(&self) -> String {
        self.me.clone()
    }
    // world.js duelNear: both bodies within DUEL_RANGE_M on the ground
    fn near(&self, peer: &str) -> bool {
        match (self.my_feet, self.feet.get(peer)) {
            (Some(a), Some(b)) => world_ground_metres(&a, b) <= DUEL_RANGE_M,
            _ => false,
        }
    }
    fn can(&self) -> Option<String> {
        if !self.relay_ok {
            return Some("busy".into());
        }
        self.can.clone()
    }
    fn ring_for(&self, peer: &str) -> Option<[f64; 3]> {
        ring_centre(&self.my_feet?, self.feet.get(peer)?)
    }
    fn reaches(&self, peer: &str) -> bool {
        self.feet.contains_key(peer)
    }
    fn my_pos(&self) -> Option<[f64; 3]> {
        self.my_feet
    }
    fn peer_pos(&self, peer: &str) -> Option<[f64; 3]> {
        self.feet.get(peer).copied()
    }
    fn on_end(&mut self, _duel: &Duel, _end: &DuelEnd) {}
}

/// The manager and its host.
#[derive(Debug, Default)]
pub struct DuelBook {
    pub mgr: DuelManager,
    pub env: DuelEnv,
}

impl DuelBook {
    /// The frames the manager sent since the last call, as routes.
    pub fn take_routes(&mut self) -> Vec<UiRoute> {
        std::mem::take(&mut self.env.out)
            .into_iter()
            .map(|f| UiRoute::RelaySend { send: "send_duel", arg: serde_json::to_value(f).unwrap_or(Value::Null) })
            .collect()
    }

    /// world.js duelActionsFor: `(label, k, enabled, why)` and whether a Decline row shows.
    pub fn actions_for(&self, peer: &str) -> (Option<DuelAction>, bool) {
        match self.mgr.state_for(peer) {
            "incoming" => {
                let can = self.env.can();
                let why = if can.as_deref() == Some("outdoors") {
                    Some("a duel is fought outdoors".to_string())
                } else if !self.env.near(peer) {
                    Some(format!("too far away (max {DUEL_RANGE_M} m)"))
                } else {
                    None
                };
                let ok = why.is_none() && can.is_none();
                let row =
                    ("Accept duel".into(), "duel.accept".into(), ok, Some(why.unwrap_or_else(|| "not now".into())));
                (Some(row), true)
            }
            "live" => (Some(("Yield the duel".into(), "duel.yield".into(), true, None)), false),
            _ => (None, false),
        }
    }

    /// A peer act on the duel: challenge, accept, decline, yield (duelSession.js request/accept/decline/yieldDuel).
    pub fn act(&mut self, k: &str, peer: &str, now: f64) -> UiRoute {
        self.env.now = now;
        let a = match k {
            "duel.request" => self.mgr.request(&mut self.env, peer),
            "duel.accept" => self.mgr.accept(&mut self.env, peer),
            "duel.decline" => self.mgr.decline(&mut self.env, peer),
            _ => self.mgr.yield_duel(&mut self.env),
        };
        if let (false, Some(why)) = (a.ok, a.why) {
            self.env.said.push(format!("Cannot duel: {why}."));
        }
        UiRoute::Many(self.take_routes())
    }

    /// onDuel `(id, d, sub)` and onDuelRef `(g, room)`.
    pub fn heard(&mut self, on: &str, args: &[Value], now: f64) {
        self.env.now = now;
        match on {
            "onDuel" => {
                let (Some(from), Some(d)) = (args.first().and_then(Value::as_str), args.get(1)) else { return };
                let Ok(d) = serde_json::from_value::<DuelIn>(d.clone()) else { return };
                let sub = args.get(2).and_then(Value::as_str);
                self.mgr.on_frame(&mut self.env, from, &d, sub);
            }
            "onDuelRef" => {
                let Some(Ok(g)) = args.first().map(|g| serde_json::from_value::<DuelRefIn>(g.clone())) else { return };
                self.mgr.on_ref(&mut self.env, &g);
            }
            _ => {}
        }
    }

    /// duelMgr.tick, once a frame: the count, the ring, the timeouts and the outbox.
    pub fn tick(&mut self, now: f64) -> Vec<UiRoute> {
        self.env.now = now;
        self.mgr.tick(&mut self.env);
        self.take_routes()
    }

    /// The live duel's ring centre and its opponent (for the combat host's wall and the HUD).
    pub fn ring(&self) -> Option<([f64; 3], String)> {
        self.mgr.live().map(|d| (d.c, d.peer.clone()))
    }
}

/// A route's sent frame for a test.
pub fn frame_k(r: &UiRoute) -> Option<String> {
    match r {
        UiRoute::RelaySend { arg, .. } => arg.get("k").and_then(Value::as_str).map(str::to_string),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_challenge_heard_is_accepted_in_range_and_refused_far() {
        let mut b = DuelBook::default();
        b.env.relay_ok = true;
        b.env.can = None;
        b.env.my_feet = Some([0.0, 0.0, 0.0]);
        b.env.feet.insert("p".into(), [1200.0, 0.0, 0.0]);
        b.heard("onDuel", &[json!("p"), json!({"k": "ask", "s": "0123456789"}), Value::Null], 1.0);
        assert_eq!(b.actions_for("p").0, None);
        assert_eq!(b.take_routes().iter().filter_map(frame_k).collect::<Vec<_>>(), ["cancel"]);
        b.env.feet.insert("p".into(), [120.0, 0.0, 0.0]);
        b.heard("onDuel", &[json!("p"), json!({"k": "ask", "s": "0123456789"}), Value::Null], 1.5);
        let (row, decline) = b.actions_for("p");
        assert!(decline && row.unwrap().2);
        let UiRoute::Many(v) = b.act("duel.accept", "p", 2.0) else { panic!() };
        assert_eq!(frame_k(&v[0]).as_deref(), Some("yes"));
    }
}
