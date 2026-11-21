//! Mentor mode's own law: `src/systems/mentorMode.js` `groupReferenceLevel`, `mentorEngages`, `mentorTargetLevel`,
//! `mentorWorldLevel`, `mentorProfile`, `refreshMentor`, `pupilMentorLevel`, `refreshPupil` and
//! `createMentorPresence`. What a mentored character's skills, attributes and level read as once the profile stands is
//! PORTED ELSEWHERE (dfo-sheet `mentor`); this is who mentors, at what level, and the profile itself.

use dfo_js::{max, min, round};

pub const MENTOR_MIN_GAP: f64 = 5.0;
pub const MENTOR_MIN_RATIO: f64 = 1.5;
pub const MENTOR_WORLD_ALLOWANCE: f64 = 1.0;
pub const MENTOR_LEVEL_ALLOWANCE: f64 = 3.0;
pub const MENTOR_LEVEL_SHARE: f64 = 0.25;
pub const MENTOR_SKILL_CEILING_SLACK: f64 = 10.0;
pub const MENTOR_STAT_BASELINE: f64 = 40.0;
pub const AVERAGE_LEVEL_UP_POOL: f64 = 5.0;
pub const MENTOR_HP_BASE: f64 = 25.0;
pub const MENTOR_MAX_DAMAGE_MULT: f64 = 2.0;
pub const MENTOR_JOIN_MS: f64 = 3000.0;
pub const MENTOR_LEAVE_MS: f64 = 30000.0;
pub const MENTOR_FIGHT_HOLD_MS: f64 = 30000.0;
/// The attributes in the profile's order.
pub const STAT_KEYS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `expectedSkillAt(level)`: SetEnemyCareer's 5L + 30, unclamped.
pub fn expected_skill_at(level: f64) -> f64 {
    5.0 * max(1.0, level) + 30.0
}

/// `groupReferenceLevel(levels)`: the harmonic mean of the partners' levels (each the JS `Number()` of the level),
/// none when none counts.
pub fn group_reference_level(levels: &[f64]) -> Option<f64> {
    let ls: Vec<f64> = levels.iter().copied().filter(|l| l.is_finite() && *l >= 1.0).collect();
    if ls.is_empty() {
        return None;
    }
    Some(ls.len() as f64 / ls.iter().fold(0.0, |a, l| a + 1.0 / l))
}

/// `mentorEngages(realLevel, ref)`.
pub fn mentor_engages(real_level: f64, r: f64) -> bool {
    real_level >= 1.0 && r >= 1.0 && real_level - round(r) >= MENTOR_MIN_GAP && real_level >= r * MENTOR_MIN_RATIO
}

/// `mentorTargetLevel(realLevel, partnerLevels)`: the level a mentor fights at.
pub fn mentor_target_level(real_level: f64, partners: &[f64]) -> Option<f64> {
    let r = group_reference_level(partners).filter(|r| mentor_engages(real_level, *r))?;
    let lift = max(MENTOR_LEVEL_ALLOWANCE, round(r * MENTOR_LEVEL_SHARE));
    Some(max(1.0, min(real_level - 1.0, round(r) + lift)))
}

/// `mentorWorldLevel(realLevel, partnerLevels)`: the level the world is built at around a mentor.
pub fn mentor_world_level(real_level: f64, partners: &[f64]) -> Option<f64> {
    let r = group_reference_level(partners).filter(|r| mentor_engages(real_level, *r))?;
    Some(max(1.0, min(real_level, round(r) + MENTOR_WORLD_ALLOWANCE)))
}

/// What the profile reads of the character: `level` (none reads 1), each attribute (`stats[k] ?? 0`, in
/// [`STAT_KEYS`] order), the stored maximum health (`rawMaxHealth ?? maxHealth ?? 0`) and the online floor's share
/// (`evenHp`, none where unset).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MentorBody {
    pub level: Option<f64>,
    pub stats: [f64; 8],
    pub raw_max_health: f64,
    pub even_hp: Option<f64>,
}

/// `entity._mentor`: the profile mentoring lays on (never saved).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MentorProfile {
    pub level: f64,
    pub world_level: f64,
    pub real_level: f64,
    pub skill_factor: f64,
    pub skill_ceiling: f64,
    /// Each attribute's cut, in [`STAT_KEYS`] order.
    pub stat_cut: [f64; 8],
    pub mentored_max_health: f64,
    pub damage_taken_mult: f64,
    pub gear_scale: f64,
    pub power_scale: f64,
    pub reference: f64,
}

/// `mentorProfile(entity, partnerLevels)`: the whole profile, or none when not mentoring.
pub fn mentor_profile(e: &MentorBody, partners: &[f64]) -> Option<MentorProfile> {
    let r = e.level.unwrap_or(1.0);
    let t = mentor_target_level(r, partners)?;
    let pool = AVERAGE_LEVEL_UP_POOL * (r - t);
    let over = |v: f64| max(0.0, v - MENTOR_STAT_BASELINE);
    let excess = e.stats.iter().fold(0.0, |a, v| a + over(*v));
    let stat_cut = e.stats.map(|v| if excess > 0.0 { min(over(v), round(pool * over(v) / excess)) } else { 0.0 });
    let even = e.even_hp.filter(|h| h.is_finite() && *h > 0.0).unwrap_or(0.0);
    let raw_max = e.raw_max_health + even;
    let per_level = if r > 1.0 { max(1.0, (raw_max - MENTOR_HP_BASE) / (r - 1.0)) } else { 0.0 };
    let mentored_max = max(1.0, raw_max - per_level * (r - t));
    let damage_taken_mult =
        if raw_max > 0.0 { min(MENTOR_MAX_DAMAGE_MULT, max(1.0, raw_max / mentored_max)) } else { 1.0 };
    let gear_scale = min(1.0, max(0.5, (expected_skill_at(t) / expected_skill_at(r)).sqrt()));
    Some(MentorProfile {
        level: t,
        world_level: mentor_world_level(r, partners)?,
        real_level: r,
        skill_factor: (t / r).sqrt(),
        skill_ceiling: expected_skill_at(t) + MENTOR_SKILL_CEILING_SLACK,
        stat_cut,
        mentored_max_health: round(mentored_max),
        damage_taken_mult,
        gear_scale,
        power_scale: gear_scale,
        reference: group_reference_level(partners)?,
    })
}

/// What a refresh says: mentoring began, ended, or moved its level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MentorChange {
    On,
    Off,
    Moved,
}

/// `refreshMentor(entity, partnerLevels, enabled)`: the profile laid on `slot` (`entity._mentor`) and what changed.
pub fn refresh_mentor(
    slot: &mut Option<MentorProfile>,
    e: &MentorBody,
    partners: &[f64],
    enabled: bool,
) -> Option<MentorChange> {
    let next = if enabled { mentor_profile(e, partners) } else { None };
    let was = std::mem::replace(slot, next);
    match (was, slot.as_ref()) {
        (None, Some(_)) => Some(MentorChange::On),
        (Some(_), None) => Some(MentorChange::Off),
        (Some(w), Some(n)) if w.level != n.level || w.world_level != n.world_level => Some(MentorChange::Moved),
        _ => None,
    }
}

/// `pupilMentorLevel(myLevel, partnerLevels)`: the highest partner level that mentors me, or none.
pub fn pupil_mentor_level(my_level: f64, partners: &[f64]) -> Option<f64> {
    let mut best: Option<f64> = None;
    for &l in partners {
        if mentor_engages(l, my_level) && best.is_none_or(|b| l > b) {
            best = Some(l);
        }
    }
    best
}

/// `refreshPupil(entity, partnerLevels)`: `slot` (`entity._pupil`'s mentor level) set, and on/off said. `my_level`
/// is `entity.level ?? 1`.
pub fn refresh_pupil(slot: &mut Option<f64>, my_level: f64, partners: &[f64]) -> Option<MentorChange> {
    let lv = pupil_mentor_level(my_level, partners);
    let was = std::mem::replace(slot, lv);
    match (was, lv) {
        (None, Some(_)) => Some(MentorChange::On),
        (Some(_), None) => Some(MentorChange::Off),
        _ => None,
    }
}

/// A partner near this frame: `{ acct, level }` (`level` the JS value, counted only when a whole number of 1 or more).
#[derive(Clone, Debug, PartialEq)]
pub struct Near<A> {
    pub acct: A,
    pub level: f64,
}

#[derive(Clone, Debug)]
struct Seen<A> {
    acct: A,
    since: f64,
    last: f64,
    level: f64,
}

/// `createMentorPresence()`: who stands beside me, steadied.
#[derive(Clone, Debug)]
pub struct MentorPresence<A> {
    seen: Vec<Seen<A>>,
    held: Vec<f64>,
    hold_from: Option<f64>,
}

impl<A> Default for MentorPresence<A> {
    fn default() -> Self {
        MentorPresence { seen: Vec::new(), held: Vec::new(), hold_from: None }
    }
}

impl<A: PartialEq + Clone> MentorPresence<A> {
    /// `levels(near, now, { fighting, member })`: the levels mentoring reads this frame. `fighting` is asked only while
    /// a change waits; `member(acct)` false drops a partner who left the party.
    pub fn levels(
        &mut self,
        near: &[Near<A>],
        now: f64,
        fighting: &mut dyn FnMut() -> bool,
        member: Option<&dyn Fn(&A) -> bool>,
    ) -> Vec<f64> {
        if let Some(m) = member {
            self.seen.retain(|s| m(&s.acct));
        }
        for n in near {
            if n.level.fract() != 0.0 || !n.level.is_finite() || n.level < 1.0 {
                continue;
            }
            match self.seen.iter_mut().find(|s| s.acct == n.acct) {
                Some(s) => {
                    s.last = now;
                    s.level = n.level;
                }
                None => self.seen.push(Seen { acct: n.acct.clone(), since: now, last: now, level: n.level }),
            }
        }
        self.seen.retain(|s| now - s.last <= MENTOR_LEAVE_MS);
        let live: Vec<f64> = self.seen.iter().filter(|s| now - s.since >= MENTOR_JOIN_MS).map(|s| s.level).collect();
        if live == self.held {
            self.hold_from = None;
            return self.held.clone();
        }
        if fighting() {
            let from = *self.hold_from.get_or_insert(now);
            if now - from < MENTOR_FIGHT_HOLD_MS {
                return self.held.clone();
            }
        }
        self.hold_from = None;
        self.held = live.clone();
        live
    }

    /// `reset()`.
    pub fn reset(&mut self) {
        self.seen.clear();
        self.held.clear();
        self.hold_from = None;
    }
}
