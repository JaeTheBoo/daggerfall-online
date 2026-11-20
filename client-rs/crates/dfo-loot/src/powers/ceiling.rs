//! The two composite ceilings (`src/systems/powerCeiling.js`): the room a blow power has under its registry's top and
//! the blow's one product, and the room a guard has over its registry's least and the hurt's one share.
//!
//! The JS keeps the running products as module state, opened and closed by the blow and hurt runners; here they are a
//! [`Ceiling`] the runner owns and hands to every power it asks.

use crate::shared::js;

/// Each blow registry's most onto one blow (per cent), in the JS's key order.
pub const BLOW_TOPS: [(&str, f64); 6] =
    [("sigil", 12.0), ("sets", 200.0), ("loot", 240.0), ("firmament", 50.0), ("mastery", 400.0), ("martial", 40.0)];
/// Each guard registry's most off one hurt (per cent), in the JS's key order.
pub const GUARD_TOPS: [(&str, f64); 5] =
    [("loot", 55.0), ("sets", 50.0), ("firmament", 15.0), ("martial", 30.0), ("arcane", 20.0)];
/// Rounding's slack: a product taken in another order differs in its last bits.
const SLACK: f64 = 1e-6;

/// `BLOW_MOST`: a blow is at most this many times what its powers were handed.
pub fn blow_most() -> f64 {
    BLOW_TOPS.iter().fold(1.0, |k, (_, p)| k * (1.0 + p / 100.0))
}

/// `GUARD_LEAST`: a hurt keeps at least this share of what reached the guards.
pub fn guard_least() -> f64 {
    GUARD_TOPS.iter().fold(1.0, |k, (_, p)| k * (1.0 - p / 100.0))
}

fn top(list: &[(&str, f64)], registry: &str) -> f64 {
    list.iter().find(|(k, _)| *k == registry).map_or(0.0, |(_, p)| *p)
}

/// A running product: the whole, and each registry's own.
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub k: f64,
    pub per: Vec<(String, f64)>,
}

impl Held {
    fn fresh() -> Self {
        Held { k: 1.0, per: Vec::new() }
    }
    fn own(&self, registry: &str) -> Option<f64> {
        self.per.iter().find(|(r, _)| r == registry).map(|(_, v)| *v)
    }
    fn set(&mut self, registry: &str, v: f64) {
        match self.per.iter_mut().find(|(r, _)| r == registry) {
            Some(e) => e.1 = v,
            None => self.per.push((registry.to_string(), v)),
        }
    }
}

/// The blow's and the hurt's running products; `None` outside a runner (a power then stands alone at its top).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ceiling {
    pub blow: Option<Held>,
    pub guard: Option<Held>,
}

impl Ceiling {
    /// `openBlowCeiling()`: answers the product it replaced, for [`Ceiling::close_blow`].
    pub fn open_blow(&mut self) -> Option<Held> {
        self.blow.replace(Held::fresh())
    }
    /// `closeBlowCeiling(was)`.
    pub fn close_blow(&mut self, was: Option<Held>) {
        self.blow = was;
    }
    /// `openGuardCeiling()`.
    pub fn open_guard(&mut self) -> Option<Held> {
        self.guard.replace(Held::fresh())
    }
    /// `closeGuardCeiling(was)`.
    pub fn close_guard(&mut self, was: Option<Held>) {
        self.guard = was;
    }

    /// `blowRoom(pct, registry)`: the share of `pct` that keeps `registry` at its own top and the blow under
    /// [`blow_most`]. A price (a negative per cent) is taken whole.
    pub fn blow_room(&mut self, pct: f64, registry: Option<&str>) -> f64 {
        if !pct.is_finite() {
            return 0.0;
        }
        let most = blow_most();
        let k = self.blow.as_ref().map_or(1.0, |h| h.k);
        let own = registry.and_then(|r| self.blow.as_ref().and_then(|h| h.own(r))).unwrap_or(1.0);
        let top = registry.map_or(most, |r| 1.0 + top(&BLOW_TOPS, r) / 100.0);
        let room = js::max(0.0, (js::min(most / k, top / own) - 1.0) * 100.0);
        let take = if pct <= room + SLACK { pct } else { room };
        if let Some(h) = self.blow.as_mut() {
            h.k = k * (1.0 + take / 100.0);
            if let Some(r) = registry {
                h.set(r, own * (1.0 + take / 100.0));
            }
        }
        take
    }

    /// `guardRoom(less, registry)`: the share of `less` that keeps `registry`'s guards at their top and the hurt at
    /// [`guard_least`]. A price (more damage taken) is taken whole.
    pub fn guard_room(&mut self, less: f64, registry: Option<&str>) -> f64 {
        if !less.is_finite() {
            return 0.0;
        }
        let least_all = guard_least();
        let k = self.guard.as_ref().map_or(1.0, |h| h.k);
        let own = registry.and_then(|r| self.guard.as_ref().and_then(|h| h.own(r))).unwrap_or(1.0);
        let least = registry.map_or(least_all, |r| 1.0 - top(&GUARD_TOPS, r) / 100.0);
        let room = js::max(0.0, (1.0 - js::max(least_all / k, least / own)) * 100.0);
        let take = if less <= room + SLACK { less } else { room };
        if let Some(h) = self.guard.as_mut() {
            h.k = k * (1.0 - take / 100.0);
            if let Some(r) = registry {
                h.set(r, own * (1.0 - take / 100.0));
            }
        }
        take
    }
}
