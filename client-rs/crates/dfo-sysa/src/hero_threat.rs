//! `src/systems/heroThreat.js`: past level 10 and Renown 15 the foes answer the hero. Each level to 30 a foe's blows land
//! 7% harder and it stands 4% tougher; each Renown to 50, 1% and 0.5% more, compounding. Not a DFU member.

use crate::js::jsmath;

/// One track of the tuning table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub from: f64,
    pub to: f64,
    pub damage: f64,
    pub health: f64,
}

/// `HERO_THREAT.level`.
pub const LEVEL: Track = Track { from: 10.0, to: 30.0, damage: 1.07, health: 1.04 };
/// `HERO_THREAT.renown`.
pub const RENOWN: Track = Track { from: 15.0, to: 50.0, damage: 1.01, health: 1.005 };

/// The factors a foe is stood at, and the steps paid on each track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threat {
    pub damage: f64,
    pub health: f64,
    pub level: f64,
    pub renown: f64,
}

fn steps_of(v: Option<f64>, t: Track) -> f64 {
    match v {
        Some(v) if v.is_finite() => jsmath::max(0.0, jsmath::min(t.to, v.trunc()) - t.from),
        _ => 0.0,
    }
}

/// `heroThreat(level, renown)`: `renown` `None` offline.
pub fn hero_threat(level: f64, renown: Option<f64>) -> Threat {
    let l = steps_of(Some(level), LEVEL);
    let r = steps_of(renown, RENOWN);
    Threat {
        damage: crate::js::pow(LEVEL.damage, l) * crate::js::pow(RENOWN.damage, r),
        health: crate::js::pow(LEVEL.health, l) * crate::js::pow(RENOWN.health, r),
        level: l,
        renown: r,
    }
}

/// `heroThreatOf(player, { puppet })` over what it reads: the loot ladder's switch, the player's effective level, its
/// Renown (`None` offline or while mentoring). `None` where nothing stands; a puppet's health is its owner's word.
pub fn hero_threat_of(ladder_on: bool, level: f64, renown: Option<f64>, puppet: bool) -> Option<Threat> {
    if !ladder_on {
        return None;
    }
    let t = hero_threat(level, renown);
    if !(t.damage > 1.0 || t.health > 1.0) {
        return None;
    }
    Some(if puppet { Threat { health: 1.0, ..t } } else { t })
}
