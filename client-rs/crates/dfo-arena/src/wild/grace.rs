//! Safe passage in the zone, ported from `src/systems/wild/wildGrace.js` `createWildGrace`: the relay's word of who
//! may not be harmed, and for how long; mine said as it starts and ends.

use std::collections::HashMap;

use dfo_motor::jsmath as m;

use super::text;

/// `WILD_GRACE_SAY_MS`: another's safe passage is said at most this often.
pub const WILD_GRACE_SAY_MS: f64 = 3_000.0;

/// The relay's grace word (`{ id, ms, n }`).
#[derive(Clone, Debug, PartialEq)]
pub struct GraceWord {
    pub id: String,
    pub ms: f64,
    /// 1 when the word answers my blow on a graced player.
    pub n: Option<f64>,
}

/// The graces heard (`createWildGrace`'s state). Each call answers the lines to say.
#[derive(Clone, Debug)]
pub struct WildGrace {
    until: HashMap<String, f64>,
    mine: f64,
    kept_said: f64,
}

impl Default for WildGrace {
    fn default() -> Self {
        WildGrace { until: HashMap::new(), mine: 0.0, kept_said: f64::NEG_INFINITY }
    }
}

fn secs(ms: f64) -> f64 {
    m::max(1.0, m::ceil(ms / 1000.0))
}

impl WildGrace {
    /// `heard(g)`: `me` is my id, `now` the clock.
    pub fn heard(&mut self, g: &GraceWord, me: &str, now: f64) -> Vec<String> {
        let mut say = Vec::new();
        if g.ms > 0.0 {
            self.until.insert(g.id.clone(), now + g.ms);
        } else {
            self.until.remove(&g.id);
        }
        if g.n == Some(1.0) {
            if now - self.kept_said >= WILD_GRACE_SAY_MS {
                self.kept_said = now;
                say.push(text::grace_kept(secs(g.ms)));
            }
            return say;
        }
        if g.id != me {
            return say;
        }
        if g.ms > 0.0 {
            let fresh = self.mine <= now;
            self.mine = now + g.ms;
            if fresh {
                say.push(text::grace_on(secs(g.ms)));
            }
        } else if self.mine > now {
            self.mine = 0.0;
            say.push(text::grace_off());
        }
        say
    }
    /// `frame(inZone)`: my passage run out is said; out of the zone, everything heard is dropped.
    pub fn frame(&mut self, in_zone: bool, now: f64) -> Vec<String> {
        if !in_zone {
            if self.mine != 0.0 || !self.until.is_empty() {
                self.clear();
            }
            return vec![];
        }
        self.until.retain(|_, end| *end > now);
        if self.mine != 0.0 && self.mine <= now {
            self.mine = 0.0;
            return vec![text::grace_off()];
        }
        vec![]
    }
    /// `mine()`: ms of my passage left.
    pub fn mine(&self, now: f64) -> f64 {
        m::max(0.0, self.mine - now)
    }
    /// `graced(id)`.
    pub fn graced(&self, id: &str, now: f64) -> bool {
        self.until.get(id).copied().unwrap_or(0.0) > now
    }
    /// `clear()`.
    pub fn clear(&mut self) {
        self.until.clear();
        self.mine = 0.0;
    }
}
