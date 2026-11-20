//! A zone foe noticing the player, ported from `src/systems/wild/wildAlert.js`: within its reach a foe rolls every
//! `WILD_ROLL_S` seconds against the player's Stealth, and once it notices it stays alerted.
//!
//! CLIENT-DECIDES: the notice roll is the client's own (`notice_roll`, `WildAlert::step`).

use std::collections::HashMap;
use std::hash::Hash;

use dfo_motor::jsmath as m;

use super::js::to_int32;

/// `WILD_ROLL_S`: seconds between a foe's notice rolls.
pub const WILD_ROLL_S: f64 = 5.0;
/// `WILD_MARK_S`: seconds the noticed mark shows.
pub const WILD_MARK_S: f64 = 3.0;
/// `WILD_MARK`.
pub const WILD_MARK: &str = "!";

// shortcut: private copy of src/world/meshReader.js:GLOBAL_SCALE (owned by the world crate), dedupe at merge.
const GLOBAL_SCALE: f64 = 0.025;
/// `src/characters/enemy/enemyMotor.js` `STEALTH_MAX_DISTANCE`.
pub const STEALTH_MAX_DISTANCE: f64 = 1024.0 * GLOBAL_SCALE;

/// FormulaHelper.CalculateStealthChance: `2 * ((distance units * stealth) >> 10)`, C# int math.
// shortcut: private copy of src/characters/enemy/enemyMotor.js:stealthChance (owned by the foes' crate), dedupe at merge.
pub fn stealth_chance(distance: f64, live_stealth: f64) -> f64 {
    let p = (distance / GLOBAL_SCALE).trunc() * live_stealth;
    f64::from(2 * (to_int32(p) >> 10))
}

/// A target's concealment (`{ invisible, blending, shade }`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Concealment {
    pub invisible: bool,
    pub blending: bool,
    pub shade: bool,
}

/// EnemySenses.BlockedByIllusionEffect: rolls only for a blending or shaded target.
// shortcut: private copy of src/characters/enemy/enemyMotor.js:blockedByIllusionEffect (owned by the foes' crate), dedupe at merge.
pub fn blocked_by_illusion_effect(sees_through: bool, c: Concealment, rolls: &mut impl FnMut() -> f64) -> bool {
    if sees_through {
        return false;
    }
    if c.invisible {
        return true;
    }
    if !c.blending && !c.shade {
        return false;
    }
    let chance = if c.blending { 8.0 } else { 4.0 };
    !(m::floor(rolls() * 100.0) < chance)
}

/// `noticeChance(distM, reachM, stealth)`: percent, 0 past the reach. The zone's reach is scaled onto DFU's stealth
/// distance.
pub fn notice_chance(dist_m: f64, reach_m: f64, stealth: f64) -> f64 {
    if !(reach_m > 0.0) || !(dist_m <= reach_m) {
        return 0.0;
    }
    let d = m::max(0.0, dist_m) * (STEALTH_MAX_DISTANCE / reach_m);
    100.0 - m::min(100.0, stealth_chance(d, m::max(0.0, f64::from(to_int32(stealth)))))
}

/// `noticeRoll`: does the foe notice the player this roll.
/// CLIENT-DECIDES: the roll.
pub fn notice_roll(
    dist_m: f64,
    reach_m: f64,
    stealth: f64,
    sees_through: bool,
    concealment: Option<Concealment>,
    rng: &mut impl FnMut() -> f64,
) -> bool {
    if let Some(c) = concealment {
        if blocked_by_illusion_effect(sees_through, c, rng) {
            return false;
        }
    }
    rng() * 100.0 < notice_chance(dist_m, reach_m, stealth)
}

#[derive(Clone, Copy, Debug)]
struct AlertState {
    alerted: bool,
    clock: f64,
    at: f64,
}

/// One frame's input to `WildAlert::step`.
#[derive(Clone, Copy, Debug, Default)]
pub struct AlertStep {
    pub dist_m: f64,
    pub reach_m: f64,
    pub stealth: f64,
    pub scaled_dt: f64,
    pub now: f64,
    pub sees_through: bool,
    pub concealment: Option<Concealment>,
}

/// A step's answer: is the foe alerted, and did it notice just now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlertSeen {
    pub alerted: bool,
    pub noticed: bool,
}

/// The foes' notice clocks (`createWildAlert`), keyed by foe.
#[derive(Clone, Debug)]
pub struct WildAlert<K: Hash + Eq> {
    st: HashMap<K, AlertState>,
}

impl<K: Hash + Eq> Default for WildAlert<K> {
    fn default() -> Self {
        WildAlert { st: HashMap::new() }
    }
}

impl<K: Hash + Eq + Clone> WildAlert<K> {
    /// `alerted(k)`.
    pub fn alerted(&self, k: &K) -> bool {
        self.st.get(k).is_some_and(|s| s.alerted)
    }
    /// `alertedAt(k)`.
    pub fn alerted_at(&self, k: &K) -> Option<f64> {
        self.st.get(k).map(|s| s.at)
    }
    /// `unaware(k)`: checked, and not alerted.
    pub fn unaware(&self, k: &K) -> bool {
        self.st.get(k).is_some_and(|s| !s.alerted)
    }
    /// `step(k, frame)`: the foe's clock runs within its reach and rolls every `WILD_ROLL_S`.
    /// CLIENT-DECIDES: the roll.
    pub fn step(&mut self, k: &K, f: AlertStep, rng: &mut impl FnMut() -> f64) -> AlertSeen {
        let none = AlertSeen { alerted: false, noticed: false };
        if self.alerted(k) {
            return AlertSeen { alerted: true, noticed: false };
        }
        if !(f.dist_m <= f.reach_m) {
            if let Some(s) = self.st.get_mut(k) {
                s.clock = WILD_ROLL_S;
            }
            return none;
        }
        let s = self.st.entry(k.clone()).or_insert(AlertState { alerted: false, clock: WILD_ROLL_S, at: 0.0 });
        s.clock += m::max(0.0, f.scaled_dt);
        if s.clock < WILD_ROLL_S {
            return none;
        }
        s.clock = 0.0;
        if notice_roll(f.dist_m, f.reach_m, f.stealth, f.sees_through, f.concealment, rng) {
            s.alerted = true;
            s.at = f.now;
            return AlertSeen { alerted: true, noticed: true };
        }
        none
    }
    /// `checked(k)`: the foe seen once, unaware.
    pub fn checked(&mut self, k: &K) {
        self.st.entry(k.clone()).or_insert(AlertState { alerted: false, clock: 0.0, at: 0.0 });
    }
    /// `alert(k, now)`.
    pub fn alert(&mut self, k: &K, now: f64) {
        let s = self.st.entry(k.clone()).or_insert(AlertState { alerted: false, clock: 0.0, at: now });
        if !s.alerted {
            s.alerted = true;
            s.at = now;
        }
    }
    /// `forget(k)`.
    pub fn forget(&mut self, k: &K) {
        self.st.remove(k);
    }
    /// `prune(keep)`.
    pub fn prune(&mut self, keep: impl Fn(&K) -> bool) {
        self.st.retain(|k, _| keep(k));
    }
}
