//! A skill use's gain (src/systems/skills.js skillUseGain, with src/systems/skillSoftcap.js's real-use and movement weights): the whole
//! uses `amount` adds under the page's rule. Below 100 the use counts as it comes (a pupil's faster); past 100 on a
//! mastered skill only real use counts (a tough foe, no spam, the ground covered), nothing at 200. The fractions and
//! counters ride [`UseTally`], the entity's own `skillUseFrac`, `_skillSpam`, `_skillChallenge`, `_pupilFrac`,
//! `_odometer` and `_moveMark`.

use std::collections::BTreeMap;

use dfo_sheet::softcap::{skill_category, SkillCategory, SKILL_HARD_CAP, SKILL_SOFT_CAP};
use dfo_sheet::{master, mentor, Character, Skills};

/// The skills a character has (`SKILL_COUNT`).
pub const SKILL_COUNT: usize = 35;
/// How long a foe's challenge teaches (`CHALLENGE_TTL_MS`).
pub const CHALLENGE_TTL_MS: f64 = 6000.0;
/// A spell's least weight past 100 (`UNCHALLENGED_MAGIC_WEIGHT`).
pub const UNCHALLENGED_MAGIC_WEIGHT: f64 = 0.25;
/// The spam counter's half life (`SPAM_HALF_LIFE_MS`).
pub const SPAM_HALF_LIFE_MS: f64 = 60000.0;
/// The most a movement skill's unspent motion is worth, in uses (`MOVE_CREDIT_CAP`).
pub const MOVE_CREDIT_CAP: f64 = 2.0;
/// A pupil's training speed below 100 (src/systems/mentorMode.js `MENTOR_PUPIL_TALLY`).
pub const MENTOR_PUPIL_TALLY: f64 = 1.2;

/// A skill's leaky spam counter (`_skillSpam[id]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spam {
    pub v: f64,
    pub at: f64,
}

/// A movement skill's mark on the odometer (`_moveMark[id]`): which odometer, where, and the uses banked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveMark {
    pub src: u64,
    pub at: f64,
    pub credit: f64,
}

/// The motor's odometer the host hands the entity (`_odometer`): its identity, and the metres across and up or down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Odometer {
    pub id: u64,
    pub h: f64,
    pub v: f64,
}

/// What a skill use reads and moves besides the character.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UseTally {
    /// `skillUseFrac`: None while the entity has none (made 35 zeroes on first use); a hole reads 0.
    pub frac: Option<Vec<Option<f64>>>,
    /// `_skillSpam`, by skill id.
    pub spam: BTreeMap<usize, Spam>,
    /// `_skillChallenge`: the last foe's tier and when.
    pub challenge: Option<(f64, f64)>,
    /// `_pupilFrac`.
    pub pupil_frac: Option<Vec<f64>>,
    /// `_odometer`.
    pub odometer: Option<Odometer>,
    /// `_moveMark`, by skill id.
    pub marks: BTreeMap<usize, MoveMark>,
}

/// `challengeTier(foe)`: a foe's level x5 + 30, 0 for none.
pub fn challenge_tier(level: f64) -> f64 {
    if level.is_finite() && level > 0.0 {
        level * 5.0 + 30.0
    } else {
        0.0
    }
}

/// `challengeQuality(tier, skill)`.
pub fn challenge_quality(tier: f64, skill: f64) -> f64 {
    if !(tier > 0.0) || !(skill > 0.0) {
        return 0.0;
    }
    let r = tier / skill;
    if r < 0.75 {
        0.0
    } else if r < 1.0 {
        let x = (r - 0.75) / 0.25;
        x * x
    } else {
        1.0 + 0.5 * f64::min(1.0, (r - 1.0) / 0.5)
    }
}

fn spam_weight(t: &mut UseTally, skill: usize, cat: SkillCategory, amount: f64, now: f64) -> f64 {
    let s = t.spam.entry(skill).or_insert(Spam { v: 0.0, at: now });
    let dt = f64::max(0.0, now - s.at);
    s.v = s.v * dfo_sheet::jspow::pow(0.5, dt / SPAM_HALF_LIFE_MS) + amount;
    s.at = now;
    let free = match cat {
        SkillCategory::Combat => 40.0,
        SkillCategory::Magic => 10.0,
        SkillCategory::Utility => 6.0,
    };
    if s.v <= free {
        1.0
    } else {
        free / s.v
    }
}

/// `overcapTallyWeight(entity, skillId, amount, skill, now)`: the real-use weight of `amount` uses past 100.
pub fn overcap_tally_weight(t: &mut UseTally, skill_id: usize, amount: f64, skill: f64, now: f64) -> f64 {
    if !(amount > 0.0) || skill >= SKILL_HARD_CAP {
        return 0.0;
    }
    let cat = skill_category(skill_id);
    let ch = t.challenge.filter(|&(_, at)| now - at <= CHALLENGE_TTL_MS);
    let cq = ch.map_or(0.0, |(tier, _)| challenge_quality(tier, skill));
    let q = match cat {
        SkillCategory::Combat => cq,
        SkillCategory::Magic => f64::max(UNCHALLENGED_MAGIC_WEIGHT, cq),
        SkillCategory::Utility => 1.0,
    };
    if q <= 0.0 {
        return 0.0;
    }
    amount * q * spam_weight(t, skill_id, cat, amount * q, now)
}

/// `MOVEMENT_SKILLS`: a movement skill's odometer axis and the metres one use needs.
pub fn movement_law(skill_id: usize) -> Option<(&'static str, f64)> {
    match skill_id {
        3 => Some(("h", 1.0)),
        17 => Some(("hv", 3.0)),
        18 => Some(("v", 0.5)),
        21 => Some(("h", 1.0)),
        _ => None,
    }
}

/// `movementTallyWeight(entity, skillId, amount, skill)`: the ground covered since the skill's last use, in uses.
pub fn movement_tally_weight(t: &mut UseTally, skill_id: usize, amount: f64, skill: f64) -> f64 {
    let Some((axis, stride)) = movement_law(skill_id) else { return 0.0 };
    if !(amount > 0.0) || skill >= SKILL_HARD_CAP {
        return 0.0;
    }
    let Some(odo) = t.odometer else { return 0.0 };
    let read = match axis {
        "h" => odo.h,
        "v" => odo.v,
        _ => odo.h + odo.v,
    };
    if !read.is_finite() {
        return 0.0;
    }
    match t.marks.get_mut(&skill_id) {
        Some(m) if m.src == odo.id && read >= m.at => {
            m.credit = f64::min(MOVE_CREDIT_CAP, m.credit + (read - m.at) / stride);
            m.at = read;
            let w = f64::min(amount, m.credit);
            m.credit -= w;
            w
        }
        _ => {
            t.marks.insert(skill_id, MoveMark { src: odo.id, at: read, credit: 0.0 });
            0.0
        }
    }
}

/// `realSkill(entity, id)`: the permanent value where the skills are a list, else 0.
pub fn real_skill(e: &Character, skill_id: usize) -> f64 {
    match &e.skills {
        Some(Skills::List(l)) => l.get(skill_id).map_or(0.0, |v| v.or(0.0)),
        _ => 0.0,
    }
}

/// `skillUseGain(entity, skillId, amount, movement, now)`: the whole uses `amount` adds.
pub fn skill_use_gain(e: &Character, t: &mut UseTally, skill_id: usize, amount: f64, movement: bool, now: f64) -> f64 {
    let real = real_skill(e, skill_id);
    if real >= SKILL_SOFT_CAP && master::skill_can_pass_cap(e, skill_id) {
        if real >= SKILL_HARD_CAP {
            return 0.0;
        }
        let w = if movement {
            movement_tally_weight(t, skill_id, amount, real)
        } else {
            overcap_tally_weight(t, skill_id, amount, mentor::mentored_skill(e, real), now)
        };
        if !(w > 0.0) {
            return 0.0;
        }
        let frac = t.frac.get_or_insert_with(|| vec![Some(0.0); SKILL_COUNT]);
        if frac.len() <= skill_id {
            frac.resize(skill_id + 1, None);
        }
        let total = frac[skill_id].unwrap_or(0.0) + w;
        let whole = total.floor();
        frac[skill_id] = Some(total - whole);
        return whole;
    }
    if e.pupil {
        let frac = t.pupil_frac.get_or_insert_with(|| vec![0.0; SKILL_COUNT]);
        if frac.len() <= skill_id {
            frac.resize(skill_id + 1, 0.0);
        }
        let total = frac[skill_id] + amount * MENTOR_PUPIL_TALLY;
        let whole = (total + 1e-9).floor();
        frac[skill_id] = total - whole;
        return whole;
    }
    amount
}
