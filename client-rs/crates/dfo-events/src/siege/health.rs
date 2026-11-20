//! The PvP health share's law the client reads, ported from `src/net/siege/refereeHealthShare.js` (and the report's
//! pace from `src/net/siege/refereeHealthMirror.js`): the share's whole, the heal window's share, and what armour,
//! resistance, a Shield and evasion do to a player's blow.
//!
//! The referee's share state (`newHealthShare`, `noteRefereeChange`, `resetHealthShare`, `inPvpFight`, `healRoom`,
//! `spendHeal`, `setPoolMax`, `takeHealthReport`, `poolWord`, `poolUnheard`) runs on the relay, and the mirror
//! (`createRefereeHealthMirror`, `createPlayerHealthMirror`) is the host's wiring over the player; they are not here.

use crate::js::JsMath;

/// A share's whole, in parts.
pub const HEALTH_SHARE_WHOLE: f64 = 10_000.0;
/// How long after a player's blow a fighter is in the fight and its heals are capped, ms.
pub const PVP_HEAL_BLOCK_MS: f64 = 30_000.0;
/// A report's real maximum, at most.
pub const PVP_HEALTH_MAX: f64 = 3000.0;
/// The heal window: its span, its base and top shares, the step for each `per` points of Restoration past `from`.
pub struct PvpHeal {
    pub window_ms: f64,
    pub base: f64,
    pub top: f64,
    pub step: f64,
    pub per: f64,
    pub from: f64,
}
pub const PVP_HEAL: PvpHeal =
    PvpHeal { window_ms: 15_000.0, base: 0.25, top: 0.35, step: 0.01, per: 20.0, from: 100.0 };
/// The share of the whole a fight's heals may restore per window at `restoration`.
pub fn pvp_heal_share(restoration: f64) -> f64 {
    let r = if restoration.is_finite() { restoration } else { 0.0 };
    PVP_HEAL.top.js_min(PVP_HEAL.base + PVP_HEAL.step * 0f64.js_max(((r - PVP_HEAL.from) / PVP_HEAL.per).floor()))
}
/// The most Restoration a report may claim.
pub const PVP_RESTORATION_MAX: f64 = 1000.0;
/// Armour's share of a blow let through, per cent: its least, its most, and a bare body's.
pub const PVP_GUARD: (f64, f64, f64) = (10.0, 150.0, 100.0);
pub const PVP_GUARD_KINDS: [&str; 3] = ["edged", "blunt", "unarmed"];
/// Resistance's share of a spell let through, per cent: its least, its most, and the elements.
pub const PVP_WARD: (f64, f64, f64) = (15.0, 100.0, 5.0);
/// A Shield: what of a swing and of a shaft the strongest lets through, per cent, and a report's least and most.
pub const PVP_SHIELD: (f64, f64, f64, f64) = (75.0, 65.0, 10.0, 25.0);
/// Evasion: per point of Dodging and its most, per level over the striker and its most, the whole's most, and
/// Dodging's top as a report may claim it.
pub const PVP_EVADE: (f64, f64, f64, f64, f64, f64) = (0.05, 25.0, 2.0, 20.0, 40.0, 1000.0);
/// How many referee changes a pool remembers.
pub const HEALTH_SHARE_LOG_MAX: f64 = 32.0;
/// The fewest milliseconds between two reports.
pub const HEALTH_REPORT_MS: f64 = 250.0;

/// What a fighter reported of its body, as the referee keeps it: armour by kind, resistance by element, a Shield's
/// share, Dodging and a gear power's evade. None: not reported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShareReport {
    pub guard: Option<Vec<f64>>,
    pub ward: Option<Vec<f64>>,
    pub shield: f64,
    pub dodge: f64,
    pub evade: f64,
}
/// A blow of `kind` on a fighter, after its armour: never under 1 where it was over 0.
pub fn guarded_blow(share: Option<&ShareReport>, kind: &str, want: f64) -> f64 {
    let i = PVP_GUARD_KINDS.iter().position(|k| *k == kind);
    let kept = match (share.and_then(|s| s.guard.as_ref()), i) {
        (Some(g), Some(i)) => g.get(i).copied().unwrap_or(f64::NAN),
        _ => PVP_GUARD.2,
    };
    if want > 0.0 {
        1f64.js_max(crate::js::round((want * kept) / 100.0))
    } else {
        0.0
    }
}
/// A cast of element `el` (0-4; unnamed, magic) on a fighter, after its resistance.
pub fn warded_cast(share: Option<&ShareReport>, el: Option<f64>, want: f64) -> f64 {
    let kept = match share.and_then(|s| s.ward.as_ref()) {
        Some(w) => {
            let i = el.filter(|&e| crate::js::is_integer(e) && e >= 0.0 && e < PVP_WARD.2).unwrap_or(PVP_WARD.2 - 1.0);
            w.get(i as usize).copied().unwrap_or(PVP_WARD.1)
        }
        None => PVP_WARD.1,
    };
    if want > 0.0 {
        1f64.js_max(crate::js::round((want * kept) / 100.0))
    } else {
        0.0
    }
}
/// A blow on a fighter past its reported Shield (`shaft` an arrow's).
pub fn shielded_blow(share: Option<&ShareReport>, shaft: bool, want: f64) -> f64 {
    let sh = share.map_or(0.0, |s| if s.shield.is_nan() { 0.0 } else { s.shield });
    if sh.is_nan() || sh <= 0.0 || want.is_nan() || want <= 0.0 {
        return if want > 0.0 { want } else { 0.0 };
    }
    let through = if shaft { PVP_SHIELD.1 } else { PVP_SHIELD.0 };
    let off = ((100.0 - through) * sh.js_min(PVP_SHIELD.3)) / PVP_SHIELD.3;
    1f64.js_max(crate::js::round((want * (100.0 - off)) / 100.0))
}
/// The chance, per cent, that a fighter evades a blow from a striker of signed level `by` (None unsigned), itself
/// at `to`.
pub fn pvp_evade_chance(share: Option<&ShareReport>, by: Option<f64>, to: Option<f64>) -> f64 {
    let pos = |v: f64| 0f64.js_max(if v.is_nan() { 0.0 } else { v });
    let dodge = PVP_EVADE.1.js_min(PVP_EVADE.0 * pos(share.map_or(0.0, |s| s.dodge)));
    let over = match (by, to) {
        (Some(b), Some(t)) if crate::js::is_safe_integer(b) && crate::js::is_safe_integer(t) => 0f64.js_max(t - b),
        _ => 0.0,
    };
    let level = PVP_EVADE.3.js_min(PVP_EVADE.2 * over);
    PVP_EVADE.4.js_min(dodge + level + pos(share.map_or(0.0, |s| s.evade)))
}
