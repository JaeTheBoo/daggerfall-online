//! The attribute layer (src/systems/statMods.js): an attribute's live value, the fatigue and breath maxima, and
//! the drain's clamp.

use crate::character::{Character, Stat};
use crate::js;
use crate::mentor::mentored_stat;

/// `MAX_STAT_VALUE`: an attribute's ceiling before the max mods.
pub const MAX_STAT_VALUE: f64 = 100.0;
/// `FATIGUE_MULTIPLIER`: fatigue is stored x64.
pub const FATIGUE_MULTIPLIER: f64 = 64.0;
/// `REFRESH_MODS_DELAY`: real seconds between the zero-attribute death checks.
pub const REFRESH_MODS_DELAY: f64 = 0.2;
/// `FATIGUE_DRAIN_SCALE`: exertion's fatigue cost, scaled.
pub const FATIGUE_DRAIN_SCALE: f64 = 0.75;

/// `FATIGUE_LOSS`: the raw fatigue each exertion costs a minute (or a jump).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FatigueLoss {
    /// Standing or walking.
    pub default: f64,
    /// Climbing.
    pub climbing: f64,
    /// Running.
    pub running: f64,
    /// A failed swim roll.
    pub swimming: f64,
    /// One jump.
    pub jumping: f64,
}

/// `FATIGUE_LOSS`, verbatim.
pub const FATIGUE_LOSS: FatigueLoss = FatigueLoss {
    default: 11.0,
    climbing: 22.0,
    running: 88.0,
    swimming: 44.0,
    jumping: 11.0,
};

/// `liveStat(entity, stat)`: the permanent attribute (mentored) plus every live mod, clamped to 0..100 plus the
/// max mods. `skip_kind` leaves one entry kind out, as the survival law reads it.
pub fn live_stat(e: &Character, stat: Stat) -> f64 {
    live_stat_skipping(e, stat, None)
}

/// `liveStat(entity, stat, skipKind)`.
pub fn live_stat_skipping(e: &Character, stat: Stat, skip_kind: Option<&str>) -> f64 {
    let base = mentored_stat(e, stat, e.stat(stat));
    let mut m = 0.0;
    let mut max_mod = 0.0;
    let mut survival = 0.0;
    let mut curse = 0.0;
    let of = |map: &Option<crate::character::PerStat>| map.as_ref().map_or(0.0, |s| s.or0(stat));
    for a in e.effects() {
        if skip_kind.is_some() && a.kind.as_deref() == skip_kind {
            continue;
        }
        if a.stat_max_mods.is_some() && !a.ended {
            max_mod += of(&a.stat_max_mods);
        }
        match a.kind.as_deref() {
            Some("disease") | Some("poison") => {
                m += of(&a.stat_mods);
                continue;
            }
            Some("racialOverride") => {
                let v = if a.ended { 0.0 } else { of(&a.stat_mods) };
                if v < 0.0 {
                    curse += v;
                } else {
                    m += v;
                }
                continue;
            }
            Some("artifact") => {
                if !a.ended {
                    m += of(&a.stat_mods);
                }
                continue;
            }
            Some("survival") => {
                survival += of(&a.stat_mods);
                continue;
            }
            _ => {}
        }
        if a.stat.as_deref() != Some(stat.key()) {
            continue;
        }
        let magnitude = a.magnitude.num();
        match a.kind.as_deref() {
            Some("fortifyAttribute") => m += magnitude,
            Some("drainAttribute") | Some("transferAttribute") => m -= magnitude,
            _ => {}
        }
    }
    if let Some(mods) = &e.mods {
        m += of(&mods.stats);
        max_mod += of(&mods.stat_max);
    }
    let clamp100 = |v: f64| js::min(js::max(v, 0.0), MAX_STAT_VALUE);
    if curse < 0.0 {
        curse = -js::min(-curse, js::max(0.0, clamp100(base + m) - 1.0));
    }
    m += curse;
    if survival < 0.0 {
        survival = -js::min(
            -survival,
            js::max(0.0, js::min(base, clamp100(base + m)) - 5.0),
        );
    }
    m += survival;
    js::min(js::max(base + m, 0.0), MAX_STAT_VALUE + max_mod)
}

/// `maxFatigue(entity)`: (live Strength + live Endurance) x 64.
pub fn max_fatigue(e: &Character) -> f64 {
    (live_stat(e, Stat::Strength) + live_stat(e, Stat::Endurance)) * FATIGUE_MULTIPLIER
}

/// `clampFatigue(entity, v)`: a fatigue write's bound, 0..max.
pub fn clamp_fatigue(e: &Character, v: f64) -> f64 {
    js::max(0.0, js::min(max_fatigue(e), v))
}

/// `maxBreath(entity)`: live Endurance / 2, truncated.
pub fn max_breath(e: &Character) -> f64 {
    (live_stat(e, Stat::Endurance) / 2.0).trunc()
}

/// `increaseDrainMagnitude(target, entry, amount)`: a drain never takes the permanent attribute below 1. Answers
/// the entry's new magnitude.
pub fn increase_drain_magnitude(permanent: Option<f64>, magnitude: f64, amount: f64) -> f64 {
    let permanent = permanent.unwrap_or(0.0);
    if permanent - (magnitude + amount) < 1.0 {
        permanent - 1.0
    } else {
        magnitude + amount
    }
}

/// `killIfAnyLiveStatZero`'s test once its timer has run: a living host (health above 0) with any recorded
/// attribute at 0 live, which DFU kills. An attribute never recorded is not one at zero.
pub fn any_live_stat_zero(e: &Character) -> bool {
    if e.health.or(0.0) <= 0.0 {
        return false;
    }
    Stat::ALL
        .iter()
        .any(|&s| e.stats.as_ref().and_then(|m| m.get(s)).is_some() && live_stat(e, s) == 0.0)
}
