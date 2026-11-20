//! Roleplay & Realism's install rules (`src/systems/roleplayRealism/rrInstall.js`): what the registered arms decide
//! past the rules they call. The registrations themselves (formula overrides, the hooks, the art, the quest list) are
//! the host's seams, not ported.
//!
//! Each override answers its rule only while its module is on: advancedArchery, weaponMaterials, equipDamage,
//! classicStrengthDamageBonus, climbingRestriction, enemyAppearance, purificationPotion (`ModSwitches::module`).
//!
//! CLIENT-DECIDES: the encumbrance round's fatigue (src/systems/roleplayRealism/rrInstall.js:77) is drained on the page each magic round.

use super::riding::{rr_can_run_riding, rr_riding_input_limits, rr_riding_on, rr_riding_setting};
use super::rr::Underworld;
use super::ModSwitches;
use serde_json::Value;

/// `RR_SQUAD_PLACE_ATTEMPTS`: the death squad's placement budget per foe.
pub const RR_SQUAD_PLACE_ATTEMPTS: f64 = 600.0;
// shortcut: private copy of src/systems/statMods.js:FATIGUE_DRAIN_SCALE, dedupe at merge.
const FATIGUE_DRAIN_SCALE: f64 = 0.75;

/// The expelled hook's spawns: each wave's foe, `count` times, as (mobileType, minDistance, maxDistance).
pub fn rr_squad_spawns(rule: &Underworld, level: Option<f64>) -> Vec<(i64, f64, f64)> {
    let mut out = Vec::new();
    for w in rule.squad(level.unwrap_or(1.0)) {
        let mut i = 0.0;
        while i < w.count {
            out.push((w.mobile_type, w.min_distance, w.max_distance));
            i += 1.0;
        }
    }
    out
}

/// `encumbranceOf(entity)`'s guards: the module on, the player, with stats, not resting, alive, no synthetic time.
pub fn rr_encumbrance_applies(
    rr: &ModSwitches,
    is_player: bool,
    has_stats: bool,
    resting: bool,
    health: f64,
    synthetic: bool,
) -> bool {
    rr.module("encumbranceEffects") && is_player && has_stats && !resting && health > 0.0 && !synthetic
}

/// The encumbrance round's drain: a positive cost is scaled by FATIGUE_DRAIN_SCALE with the carried fraction, the
/// epsilon keeping a scale that is not a binary fraction from losing a point. Answers (cost, carry after).
pub fn rr_encumbrance_drain(fatigue_effect: f64, carry: Option<f64>) -> (f64, Option<f64>) {
    if !(fatigue_effect > 0.0) {
        return (fatigue_effect, carry);
    }
    let owed = fatigue_effect * FATIGUE_DRAIN_SCALE + carry.unwrap_or(0.0);
    let cost = (owed + 1e-9).floor();
    (cost, Some(0f64.max(owed - cost)))
}

/// The round's fatigue with no drain sink: SetFatigue's two clamps.
pub fn rr_fatigue_after(fatigue: f64, max_fatigue: f64, cost: f64) -> f64 {
    max_fatigue.min(0f64.max(fatigue - cost))
}

/// The can-run override: riding's rule while EnhancedRiding is on, else `None` (DFU's).
pub fn rr_can_run_override(rr: &ModSwitches, mode: &str, riding: bool, in_town: bool) -> Option<bool> {
    let gallop = rr_riding_setting(rr, "GallopingInTowns") == Some(&Value::Bool(true));
    rr_riding_on(rr).then(|| rr_can_run_riding(mode, riding, in_town, gallop))
}

/// The axis limits provider: riding's limits under RealisticMovement, else `None` (1 / 1 / 1).
pub fn rr_axis_limits(rr: &ModSwitches, riding: bool, mode: Option<&str>) -> Option<[f64; 3]> {
    let on = rr_riding_on(rr) && rr_riding_setting(rr, "RealisticMovement") == Some(&Value::Bool(true));
    on.then(|| rr_riding_input_limits(riding, mode.unwrap_or("Foot")))
}
