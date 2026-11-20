//! `src/systems/courtRules.js`: the made level's court rules on regeneration. While they hold, every regen tick gives
//! half (the fraction carried per source, and per body for a foe), and the player's regen stops for five seconds
//! after a hurt.

use std::collections::HashMap;

/// The share of each regen tick that is given.
pub const REGEN_HELD_SHARE: f64 = 0.5;
/// How long a hurt pauses the player's regen (ms).
pub const REGEN_HELD_HURT_MS: f64 = 5000.0;

/// The rules' state (the JS module's).
#[derive(Debug, Clone)]
pub struct CourtRules {
    on: bool,
    now: f64,
    hurt_at: f64,
    carry: HashMap<String, f64>,
    /// A body's carries, by the host's body key (the JS keys a WeakMap by the body object).
    body_carry: HashMap<String, HashMap<String, f64>>,
}

impl Default for CourtRules {
    fn default() -> Self {
        Self { on: false, now: 0.0, hurt_at: f64::NEG_INFINITY, carry: HashMap::new(), body_carry: HashMap::new() }
    }
}

impl CourtRules {
    /// `setCourtRules(on, nowMs)`: turning them off forgets every carry.
    pub fn set(&mut self, on: bool, now_ms: f64) {
        self.on = on;
        self.now = now_ms;
        if !on {
            self.carry.clear();
            self.body_carry.clear();
        }
    }
    /// `courtRulesHurt(hurt)`: a hurt that took health marks the pause's start.
    pub fn hurt(&mut self, before: f64, after: f64) {
        if self.on && after < before {
            self.hurt_at = self.now;
        }
    }
    /// `regenHeldNow`.
    pub fn held_now(&self) -> bool {
        self.on
    }
    /// `regenPausedMs`.
    pub fn paused_ms(&self) -> f64 {
        if self.on {
            dfo_motor::jsmath::max(0.0, REGEN_HELD_HURT_MS - (self.now - self.hurt_at))
        } else {
            0.0
        }
    }
    /// `regenShare(n, source, body)`: `body` is None for the player, else a foe's key (`is_player` for a body that
    /// is the player's).
    pub fn share(&mut self, n: f64, source: &str, body: Option<(&str, bool)>) -> f64 {
        if !self.on || !(n > 0.0) {
            return n;
        }
        let on_player = body.is_none_or(|(_, p)| p);
        if on_player && self.paused_ms() > 0.0 {
            return 0.0;
        }
        let carry = match body {
            Some((key, false)) => self.body_carry.entry(key.to_string()).or_default(),
            _ => &mut self.carry,
        };
        let c = carry.get(source).copied().unwrap_or(0.0) + n * REGEN_HELD_SHARE;
        let out = (c + 1e-9).floor();
        carry.insert(source.to_string(), c - out);
        out
    }
}
