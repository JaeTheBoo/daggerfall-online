//! The foe the HUD's target bar follows (`src/ui/hud/hudFoeTarget.js`): the last foe the player struck, for six seconds,
//! fading over the last one and a half; a foe that threatens the player takes the bar too, except within two seconds of
//! a strike or while a duel's opponent holds it. A bout's foe out of the chain is never a target.
//!
//! The foe is the host's key; its title, health and traits are read at draw time ([`FoeView`], from src/systems/foeTitle.js and
//! src/systems/bossTraits.js, the rules crate's).

pub const FOE_TARGET_SECONDS: f64 = 6.0;
pub const THREAT_YIELD_S: f64 = 2.0;

/// A foe as the tracker sees it when marked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Foe<K> {
    pub key: K,
    pub dead: bool,
    /// In a bout that is not chained: never a target.
    pub unchained_bout: bool,
    /// A duel's opponent (only the duel's word moves its health).
    pub duel: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FoeTarget<K: Copy + Eq> {
    foe: Option<Foe<K>>,
    left: f64,
    since_struck: f64,
}

impl<K: Copy + Eq> Default for FoeTarget<K> {
    fn default() -> Self {
        FoeTarget { foe: None, left: 0.0, since_struck: f64::INFINITY }
    }
}

impl<K: Copy + Eq> FoeTarget<K> {
    /// `markFoeStruck`: only the player's own blows.
    pub fn struck(&mut self, foe: Foe<K>, from_player: bool) {
        if !from_player || foe.unchained_bout {
            return;
        }
        self.foe = Some(foe);
        self.left = FOE_TARGET_SECONDS;
        self.since_struck = 0.0;
    }

    /// `markFoeThreat`.
    pub fn threat(&mut self, foe: Foe<K>) {
        if foe.dead || foe.unchained_bout {
            return;
        }
        if let Some(f) = self.foe {
            if f.key != foe.key && !f.dead && (self.since_struck < THREAT_YIELD_S || f.duel) {
                return;
            }
        }
        self.foe = Some(foe);
        self.left = FOE_TARGET_SECONDS;
    }

    /// The held foe died.
    pub fn died(&mut self, key: K) {
        if let Some(f) = self.foe.as_mut().filter(|f| f.key == key) {
            f.dead = true;
        }
    }

    pub fn tick(&mut self, dt: f64) {
        self.since_struck += dt;
        let Some(f) = self.foe else { return };
        self.left -= dt;
        if self.left <= 0.0 || f.dead {
            self.foe = None;
            self.left = 0.0;
        }
    }

    /// `foeTargetRef`: the foe the bar shows, if any. `relay_share`: the relay's health share for a relayed body
    /// (none fallen); a relayed body at zero is no target.
    pub fn target(&self, relay_share: Option<f64>) -> Option<K> {
        let f = self.foe.filter(|f| !f.dead)?;
        if relay_share.is_some_and(|s| s.is_nan() || s <= 0.0) {
            return None;
        }
        Some(f.key)
    }

    /// The bar's fade: whole until the last 1.5 s.
    pub fn fade(&self) -> f64 {
        (self.left / 1.5).min(1.0)
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// What the bar draws for the target.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FoeView {
    pub name: String,
    pub health: f64,
    pub max_health: f64,
    pub fade: f64,
    pub poise: Option<f64>,
    pub traits: Vec<String>,
    pub rules: Vec<String>,
    pub ward: f64,
}

/// `foeTarget()`'s health: a relayed body's share of its max, else its own health.
pub fn shown_health(health: f64, max_health: f64, relay_share: Option<f64>) -> (f64, f64) {
    let max = if max_health > 0.0 {
        max_health
    } else if health > 0.0 {
        health
    } else {
        1.0
    };
    match relay_share {
        Some(s) => (s.clamp(0.0, 1.0) * max, max),
        None => (health.max(0.0), max),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn foe(key: u32) -> Foe<u32> {
        Foe { key, dead: false, unchained_bout: false, duel: false }
    }

    #[test]
    fn a_strike_holds_the_bar_and_a_threat_waits_two_seconds() {
        let mut t = FoeTarget::default();
        t.struck(foe(1), true);
        t.threat(foe(2));
        assert_eq!(t.target(None), Some(1));
        t.tick(2.5);
        t.threat(foe(2));
        assert_eq!(t.target(None), Some(2));
        t.tick(5.0);
        assert!((t.fade() - 1.0 / 1.5).abs() < 1e-9);
        t.tick(1.0);
        assert_eq!(t.target(None), None);
        t.struck(Foe { unchained_bout: true, ..foe(3) }, true);
        assert_eq!(t.target(None), None);
        t.struck(foe(4), true);
        assert_eq!(t.target(Some(0.0)), None, "a relayed body at zero");
        assert_eq!(shown_health(50.0, 200.0, Some(0.5)), (100.0, 200.0));
    }
}
