//! The weapon past 100: src/systems/weaponMastery.js (`blowSkillOf`, `weaponClimb`, `weaponGearPct`,
//! `weaponPastPct`, `weaponMasteryBlow`, `weaponMasteryPace`).
//!
//! Online, a player's own blow at a foe pays for the weapon skill's climb past 100 (by the weapon's family) and for
//! the gear on the skill. The JS's module state (the fraction carried per weapon, the open blow ceiling, the sigil's
//! duel) is passed in: [`MasteryCarry`] keeps the fractions, keyed by the host's id for the weapon (or the attacker).

use std::collections::HashMap;

use dfo_combat::technique::roster::{technique_family, Family, PieceRef};
use dfo_loot::powers::ceiling::Ceiling;
use dfo_magic::power::{fighting_climb, own_powers, Who, SCHOOL_POTENCY_PER_POINT};
use dfo_sheet::character::Character;
use dfo_sheet::skills::skill_mod_of;
use dfo_sheet::softcap::SKILL_SOFT_CAP;

/// Each effective point of the climb past 100: 1% (src/systems/powerBlows.js).
pub const WEAPON_POTENCY_PER_POINT: f64 = SCHOOL_POTENCY_PER_POINT;
/// The halves' rate (the Axe's and the Blunt's), twice the sword's.
pub const WEAPON_HALF_PER_POINT: f64 = 2.0 * WEAPON_POTENCY_PER_POINT;
/// Each point of gear on a weapon skill: per cent of the blow.
pub const WEAPON_GEAR_PER_POINT: f64 = 0.44;
/// The gear's most, per cent.
pub const WEAPON_GEAR_PCT_MOST: f64 = 320.0;
/// The line between the two halves: a share of the foe's health.
pub const WEAPON_HALF_LINE: f64 = 0.5;
/// The registry's name (the blow and pace mods' key).
pub const WEAPON_MASTERY: &str = "weaponMastery";

/// The skill ids (src/systems/skills.js SKILLS).
const SHORT_BLADE: usize = 28;
const LONG_BLADE: usize = 29;
const HAND_TO_HAND: usize = 30;
const AXE: usize = 31;
const BLUNT_WEAPON: usize = 32;
const ARCHERY: usize = 33;

/// The striking character: its sheet, who it is, and whether it is in beast form.
#[derive(Debug, Clone, Copy)]
pub struct Striker<'a> {
    /// The sheet.
    pub e: &'a Character,
    /// Player, peer, served.
    pub who: Who,
    /// `isInBeastForm`.
    pub beast: bool,
}

/// `blowSkillOf`: the skill a blow is struck with, by the weapon's family; the bare hand Hand-to-Hand.
pub fn blow_skill_of(weapon: Option<&PieceRef<'_>>) -> Option<usize> {
    let Some(w) = weapon else { return Some(HAND_TO_HAND) };
    Some(match technique_family(Some(w))? {
        Family::LongBlade => LONG_BLADE,
        Family::ShortBlade => SHORT_BLADE,
        Family::Axe => AXE,
        Family::Blunt => BLUNT_WEAPON,
        Family::Archery | Family::Thunderlock => ARCHERY,
        Family::HandToHand => HAND_TO_HAND,
    })
}

/// A skill id as `Number.isInteger` admits it (and the sheet holds).
fn skill_id(skill: Option<f64>) -> Option<usize> {
    skill.filter(|s| s.fract() == 0.0 && *s >= 0.0 && *s < 64.0).map(|s| s as usize)
}

/// `weaponClimb`: the effective points of the skill's climb past 100 that pay now (0 to 40). `online` is the page's
/// lane or a served record.
pub fn weapon_climb(s: Striker<'_>, skill: Option<f64>, online: bool) -> f64 {
    if !online || !own_powers(s.who) || s.beast {
        return 0.0;
    }
    let Some(id) = skill_id(skill) else { return 0.0 };
    let c = fighting_climb(s.e, id);
    if c > SKILL_SOFT_CAP {
        c - SKILL_SOFT_CAP
    } else {
        0.0
    }
}

/// `weaponGearPct`: the percent the gear on a weapon skill adds to its blow, 0 to 320 (never the fists').
pub fn weapon_gear_pct(s: Striker<'_>, skill: Option<f64>, online: bool) -> f64 {
    if !online || !own_powers(s.who) || s.e.mentor.is_some() || s.beast {
        return 0.0;
    }
    let Some(id) = skill_id(skill).filter(|&id| id != HAND_TO_HAND) else { return 0.0 };
    let gear = skill_mod_of(s.e, id);
    if gear > 0.0 {
        WEAPON_GEAR_PCT_MOST.min(gear * WEAPON_GEAR_PER_POINT)
    } else {
        0.0
    }
}

/// The percent the trained climb past 100 makes a blow, by the weapon's family. `share` is the foe's health share
/// (dfo-combat `health_share`; None where the relay has said nothing).
fn climb_past_pct(skill: Option<usize>, s: Striker<'_>, share: Option<f64>, online: bool) -> f64 {
    let climb = weapon_climb(s, skill.map(|v| v as f64), online);
    if climb.is_nan() || climb <= 0.0 {
        return 0.0;
    }
    match skill {
        Some(LONG_BLADE | ARCHERY) => climb * (WEAPON_POTENCY_PER_POINT * 100.0),
        Some(k @ (AXE | BLUNT_WEAPON)) => match share {
            None => climb * (WEAPON_POTENCY_PER_POINT * 100.0),
            Some(sh) if (if k == AXE { sh < WEAPON_HALF_LINE } else { sh >= WEAPON_HALF_LINE }) => {
                climb * (WEAPON_HALF_PER_POINT * 100.0)
            }
            Some(_) => 0.0,
        },
        _ => 0.0,
    }
}

/// `weaponPastPct`: the percent this blow lands harder for its skill: the climb's and the gear's, added.
pub fn weapon_past_pct(weapon: Option<&PieceRef<'_>>, s: Striker<'_>, share: Option<f64>, online: bool) -> f64 {
    let skill = blow_skill_of(weapon);
    climb_past_pct(skill, s, share, online) + weapon_gear_pct(s, skill.map(|v| v as f64), online)
}

/// The struck foe as the blow reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Struck {
    /// `isPlayer`.
    pub is_player: bool,
    /// `warded` (the Warden's ward).
    pub warded: bool,
    /// Its health share (dfo-combat `health_share`).
    pub share: Option<f64>,
}

/// The fraction of a percent carried to the next blow, by weapon (or by the attacker's fists): the JS's WeakMap.
#[derive(Debug, Clone, Default)]
pub struct MasteryCarry {
    carry: HashMap<u64, f64>,
}

impl MasteryCarry {
    /// `weaponMasteryBlow`: my blow at a foe, its skill past 100, the fraction carried. `key` is the host's id for
    /// the weapon, or for the attacker when bare-handed; `target` None is no target; `dueling` the sigil's refereed
    /// fight; `estimate` the Stats page's estimate (it keeps nothing).
    #[allow(clippy::too_many_arguments)]
    pub fn blow(
        &mut self,
        key: u64,
        weapon: Option<&PieceRef<'_>>,
        damage: f64,
        s: Striker<'_>,
        target: Option<Struck>,
        dueling: bool,
        online: bool,
        ceiling: &mut Ceiling,
        estimate: bool,
    ) -> f64 {
        let Some(t) = target else { return damage };
        if damage.is_nan() || damage <= 0.0 || !own_powers(s.who) || t.is_player || t.warded || dueling {
            return damage;
        }
        let pct = ceiling.blow_room(weapon_past_pct(weapon, s, t.share, online), Some("mastery"));
        if pct.is_nan() || pct <= 0.0 {
            return damage;
        }
        let exact = (damage * pct) / 100.0 + self.carry.get(&key).copied().unwrap_or(0.0);
        let more = (exact + 1e-9).floor();
        if !estimate {
            self.carry.insert(key, crate::js::max(0.0, exact - more));
        }
        damage + more
    }

    /// Tests only: no fraction carried.
    pub fn reset(&mut self) {
        self.carry.clear();
    }
}

/// `weaponMasteryPace`: a short blade's swing, its skill past 100, 1% quicker a point. `short_blade` is whether the
/// swing's family is the short blade's (src/combat/swingLaw.js).
pub fn weapon_mastery_pace(s: Option<Striker<'_>>, short_blade: bool, dueling: bool, online: bool) -> f64 {
    if dueling {
        return 0.0;
    }
    let Some(s) = s else { return 0.0 };
    let climb = weapon_climb(s, Some(SHORT_BLADE as f64), online);
    if climb.is_nan() || climb <= 0.0 || !short_blade {
        return 0.0;
    }
    climb * (WEAPON_POTENCY_PER_POINT * 100.0)
}
