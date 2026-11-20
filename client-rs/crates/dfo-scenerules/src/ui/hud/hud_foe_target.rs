//! The HUD's foe bar clock (`src/ui/hud/hudFoeTarget.js`): which foe the bar shows and for how long. A foe the player
//! strikes holds it six seconds; a foe that threatens the player takes it unless the struck one was hit under two
//! seconds ago, or is the player's duel opponent. A foe in an unchained bout (another's duel) never takes it. The
//! bar's own words (the foe's title, its boss traits) are read by the host from the foe it names.

pub const FOE_TARGET_SECONDS: f64 = 6.0;
pub const THREAT_YIELD_S: f64 = 2.0;

/// What the clock reads of a foe: the host's id for it and the few flags the JS reads off its record.
#[derive(Clone, Debug, PartialEq)]
pub struct FoeMark {
    pub id: u64,
    /// The foe has an entity (`foe.entity`).
    pub has_entity: bool,
    /// Its entity's bout: None where it has none, else whether that bout is chained to the player.
    pub bout_chained: Option<bool>,
    pub dead: bool,
    /// The foe is the player's duel opponent (`foe.duel`).
    pub duel: bool,
}

impl FoeMark {
    fn takes_bar(&self) -> bool {
        self.has_entity && self.bout_chained != Some(false)
    }
}

/// The clock's state (the JS module's `_foe`, `_left`, `_sinceStruck`).
#[derive(Clone, Debug, PartialEq)]
pub struct FoeTargetClock {
    pub foe: Option<FoeMark>,
    pub left: f64,
    pub since_struck: f64,
}

impl Default for FoeTargetClock {
    fn default() -> Self {
        FoeTargetClock { foe: None, left: 0.0, since_struck: f64::INFINITY }
    }
}

impl FoeTargetClock {
    /// `markFoeStruck(foe, { fromPlayer })`.
    pub fn mark_struck(&mut self, foe: &FoeMark, from_player: bool) {
        if !from_player || !foe.takes_bar() {
            return;
        }
        self.foe = Some(foe.clone());
        self.left = FOE_TARGET_SECONDS;
        self.since_struck = 0.0;
    }

    /// `markFoeThreat(foe)`.
    pub fn mark_threat(&mut self, foe: &FoeMark) {
        if !foe.has_entity || foe.dead || foe.bout_chained == Some(false) {
            return;
        }
        if let Some(held) = &self.foe {
            if held.id != foe.id && !held.dead && (self.since_struck < THREAT_YIELD_S || held.duel) {
                return;
            }
        }
        self.foe = Some(foe.clone());
        self.left = FOE_TARGET_SECONDS;
    }

    /// `tickFoeTarget(dt)`: time passes; the bar lets go when its time runs out or its foe dies. A held foe's death is
    /// told by the host updating `foe.dead` (the JS reads the live record).
    pub fn tick(&mut self, dt: f64) {
        self.since_struck += dt;
        if self.foe.is_none() {
            return;
        }
        self.left -= dt;
        if self.left <= 0.0 || self.foe.as_ref().is_some_and(|f| f.dead) {
            self.foe = None;
            self.left = 0.0;
        }
    }

    /// `foeTarget()`'s fade: the bar fades over its last second and a half.
    pub fn fade(&self) -> f64 {
        crate::js::min(1.0, self.left / 1.5)
    }

    /// `clearFoeTarget()`.
    pub fn clear(&mut self) {
        *self = FoeTargetClock::default();
    }
}

/// `foeTarget()`'s health: the relay's share of the foe's maximum where the relay owns its health (None when that
/// share is not above zero: a fallen relay body is no target), else its own health, never below zero.
pub fn foe_bar_health(
    relay_health: bool,
    relay_share: Option<f64>,
    health: Option<f64>,
    max_health: Option<f64>,
) -> Option<(f64, f64)> {
    let share = if relay_health { relay_share.filter(|s| s.is_finite()).map(|s| s.clamp(0.0, 1.0)) } else { None };
    if relay_health && !share.is_some_and(|s| s > 0.0) {
        return None;
    }
    let truthy = |v: Option<f64>| v.filter(|x| *x != 0.0 && !x.is_nan());
    let max = truthy(max_health).or(truthy(health)).unwrap_or(1.0);
    let hp = match share {
        Some(s) => s * max,
        None => crate::js::max(0.0, health.unwrap_or(0.0)),
    };
    Some((hp, max))
}
