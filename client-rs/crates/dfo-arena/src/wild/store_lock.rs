//! The combat lock on storing in the zone, ported from `src/systems/wild/wildStoreLock.js`: a minute after a blow
//! between players, nothing may be stored.

use dfo_motor::jsmath as m;

use super::text::store_locked;

/// `WILD_STORE_LOCK_MS`.
pub const WILD_STORE_LOCK_MS: f64 = 60_000.0;

/// The lock's clock (`src/systems/wild/wildStoreLock.js`'s module state).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WildStoreLock {
    blow_at: f64,
}

impl Default for WildStoreLock {
    fn default() -> Self {
        WildStoreLock { blow_at: f64::NEG_INFINITY }
    }
}

impl WildStoreLock {
    /// `noteWildBlow(at)`: a player's blow landed at `at`.
    pub fn note_blow(&mut self, at: f64) {
        self.blow_at = m::max(self.blow_at, at);
    }
    /// `wildStoreRefusal(now)`: the refusal's words while the lock holds, else `None`.
    pub fn refusal(&self, now: f64) -> Option<String> {
        let left = WILD_STORE_LOCK_MS - (now - self.blow_at);
        (left > 0.0).then(|| store_locked(m::ceil(left / 1000.0)))
    }
}
