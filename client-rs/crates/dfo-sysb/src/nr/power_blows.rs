//! What each blow power adds at its best moment (src/systems/powerBlows.js): a set tier's and a Legendary or Gilded
//! power's most onto one blow, and the weapon and potency numbers the powers and the ceiling read.

pub use dfo_loot::powers::{POTENCY_CAP, SPELL_POWER_MOST};
pub use dfo_magic::power::SCHOOL_POTENCY_PER_POINT;

/// src/systems/sigil/sigilSets.js `RAMPAGE_STACKS`, `BLOOD_STACKS`, `COIL_STACKS`.
pub const RAMPAGE_STACKS: f64 = 3.0;
pub const BLOOD_STACKS: f64 = 5.0;
pub const COIL_STACKS: f64 = 5.0;

/// A set tier's numbers, as `SET_TIER_BLOW` reads them (`more`, `stack`, `armed`; an absent one reads NaN).
#[derive(Clone, Copy, Debug, Default)]
pub struct TierNumbers {
    pub more: f64,
    pub stack: f64,
    pub armed: f64,
}

/// `SET_TIER_BLOW[set](v)`: a set tier's most onto one blow (per cent), or None for a set with no blow.
pub fn set_tier_blow(set: &str, v: TierNumbers) -> Option<f64> {
    Some(match set {
        "bloodfury" => v.more * 2.0,
        "rampage" => v.stack * RAMPAGE_STACKS,
        "blood-for-blood" => v.stack * BLOOD_STACKS,
        "constrict" => v.stack * COIL_STACKS,
        "battlemages-discipline" => v.armed,
        "nightfall" | "wrath" | "riposte" | "run-them-down" | "no-escape" | "tallow-ward" | "bound-in-silk"
        | "undertow" => v.more,
        _ => return None,
    })
}

/// A power's numbers, as `POWER_BLOW` reads them (`pct`, `max`, `beast`).
#[derive(Clone, Copy, Debug, Default)]
pub struct PowerNumbers {
    pub pct: f64,
    pub max: f64,
    pub beast: f64,
}

/// `POWER_BLOW[power]`: its most onto one blow and the moment it needs (`any`, `fresh`, `struck`), or None.
pub fn power_blow(power: &str, p: PowerNumbers) -> Option<(f64, &'static str)> {
    Some(match power {
        "bane" | "unaware" | "sanctified" | "rage" | "execute" | "toll" => (p.pct, "any"),
        "flow" => (p.pct * p.max, "any"),
        "moon" => (p.pct + p.beast, "any"),
        "firstblood" => (p.pct, "fresh"),
        "undertow" => (p.pct * p.max, "struck"),
        "broadside" => (p.pct, "struck"),
        _ => return None,
    })
}

/// Each effective point of a weapon's climb past 100 is this much more of what it does.
pub const WEAPON_POTENCY_PER_POINT: f64 = SCHOOL_POTENCY_PER_POINT;
/// The Axe's and the Blunt Weapon's: twice that, on their half of a foe's health.
pub const WEAPON_HALF_PER_POINT: f64 = 2.0 * WEAPON_POTENCY_PER_POINT;
/// The percent each point of gear on a weapon skill adds to its blow.
pub const WEAPON_GEAR_PER_POINT: f64 = 0.44;
/// The most percent gear adds.
pub const WEAPON_GEAR_PCT_MOST: f64 = 320.0;
