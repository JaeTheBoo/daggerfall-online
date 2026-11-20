//! Master Skills (src/systems/masterSkills.js): which skills may climb past 100, and what a player's skill reads
//! with the switch as it stands.

use crate::character::Character;
use crate::jsval::JsNum;

/// A career skill group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CareerGroup {
    /// The three primary skills.
    Primary,
    /// The three major skills.
    Major,
    /// The six minor skills.
    Minor,
}

impl CareerGroup {
    /// The JS string (`'primary'`, ...).
    pub fn as_str(self) -> &'static str {
        match self {
            CareerGroup::Primary => "primary",
            CareerGroup::Major => "major",
            CareerGroup::Minor => "minor",
        }
    }

    /// `MASTERY_SLOTS[group]`: how many skills of the group may pass 100.
    pub fn slots(self) -> usize {
        match self {
            CareerGroup::Primary => 3,
            CareerGroup::Major => 2,
            CareerGroup::Minor => 1,
        }
    }

    /// The three groups, in order.
    pub const ALL: [CareerGroup; 3] =
        [CareerGroup::Primary, CareerGroup::Major, CareerGroup::Minor];
}

/// `masterSkillsActive(entity)`: always on online; offline only when switched on.
pub fn master_skills_active(e: &Character) -> bool {
    e.online || e.master_skills
}

/// `careerGroupOf(entity, id)`: the skill's career group, `None` for a miscellaneous skill.
pub fn career_group_of(e: &Character, id: usize) -> Option<CareerGroup> {
    career_group_of_key(e, &JsNum::Num(id as f64))
}

/// `careerGroupOf(entity, id)` for an id as a save holds it (`includes` is strict).
pub fn career_group_of_key(e: &Character, id: &JsNum) -> Option<CareerGroup> {
    let c = e.career.as_ref()?;
    let has = |l: &Option<Vec<JsNum>>| l.as_deref().unwrap_or(&[]).iter().any(|v| v.strict_eq(id));
    if has(&c.primary_skills) {
        Some(CareerGroup::Primary)
    } else if has(&c.major_skills) {
        Some(CareerGroup::Major)
    } else if has(&c.minor_skills) {
        Some(CareerGroup::Minor)
    } else {
        None
    }
}

/// `masteredSkills(entity)`: the list, empty where the save holds none.
pub fn mastered_skills(e: &Character) -> &[JsNum] {
    e.mastered_skills.as_deref().unwrap_or(&[])
}

/// `isMasteredSkill(entity, id)`.
pub fn is_mastered_skill(e: &Character, id: usize) -> bool {
    is_mastered_key(e, &JsNum::Num(id as f64))
}

/// `isMasteredSkill(entity, id)` for an id as a save holds it.
pub fn is_mastered_key(e: &Character, id: &JsNum) -> bool {
    mastered_skills(e).iter().any(|v| v.strict_eq(id))
}

/// A group's slots: `{ used, max, left }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MasterySlots {
    /// Masteries chosen in the group.
    pub used: usize,
    /// The group's slots.
    pub max: usize,
    /// Slots still open.
    pub left: usize,
}

/// `masterySlots(entity, group)`.
pub fn mastery_slots(e: &Character, group: CareerGroup) -> MasterySlots {
    let max = group.slots();
    let used = mastered_skills(e)
        .iter()
        .filter(|id| career_group_of_key(e, id) == Some(group))
        .count();
    MasterySlots {
        used,
        max,
        left: max.saturating_sub(used),
    }
}

/// `masterableCount(entity, ids)`: how many of `ids` are mastered or can still be.
pub fn masterable_count(e: &Character, ids: &[usize]) -> usize {
    let mut n = 0;
    for g in CareerGroup::ALL {
        let mine: Vec<usize> = ids
            .iter()
            .copied()
            .filter(|&id| career_group_of(e, id) == Some(g))
            .collect();
        let have = mine.iter().filter(|&&id| is_mastered_skill(e, id)).count();
        n += have + mastery_slots(e, g).left.min(mine.len() - have);
    }
    n
}

/// `skillCanPassCap(entity, id)`: Master Skills in force and the skill mastered.
pub fn skill_can_pass_cap(e: &Character, id: usize) -> bool {
    master_skills_active(e) && is_mastered_skill(e, id)
}

/// `skillCanPassCap(entity, id)` for an id as a save holds it.
pub fn skill_can_pass_cap_key(e: &Character, id: &JsNum) -> bool {
    master_skills_active(e) && is_mastered_key(e, id)
}

/// Why a skill cannot be mastered now (`masteryRefusal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasteryRefusal {
    /// Master Skills is off.
    Off,
    /// A miscellaneous skill.
    NotCareer,
    /// Mastered already.
    Already,
    /// Below 100.
    Below100,
    /// The group's slots are taken.
    SlotsTaken(CareerGroup),
}

impl MasteryRefusal {
    /// The words the page shows.
    pub fn text(self) -> String {
        match self {
            MasteryRefusal::Off => "Master Skills is off.".into(),
            MasteryRefusal::NotCareer => {
                "Only primary, major and minor skills can be mastered.".into()
            }
            MasteryRefusal::Already => "Already mastered.".into(),
            MasteryRefusal::Below100 => "A skill can be mastered once it reaches 100.".into(),
            MasteryRefusal::SlotsTaken(g) => {
                format!("All {} {} masteries are chosen.", g.slots(), g.as_str())
            }
        }
    }
}

/// `masteryRefusal(entity, id)`: why the skill cannot be mastered now, `None` when it can.
pub fn mastery_refusal(e: &Character, id: usize) -> Option<MasteryRefusal> {
    if !master_skills_active(e) {
        return Some(MasteryRefusal::Off);
    }
    let Some(g) = career_group_of(e, id) else {
        return Some(MasteryRefusal::NotCareer);
    };
    if is_mastered_skill(e, id) {
        return Some(MasteryRefusal::Already);
    }
    if !(e.skill_or0(id) >= 100.0) {
        return Some(MasteryRefusal::Below100);
    }
    if mastery_slots(e, g).left == 0 {
        return Some(MasteryRefusal::SlotsTaken(g));
    }
    None
}

/// `masterCappedSkill(entity, raw, id)`: a player's permanent skill above 100 reads 100 unless Master Skills is in
/// force and (with an id) the skill mastered. Foes are never capped.
pub fn master_capped_skill(e: &Character, raw: f64, id: Option<usize>) -> f64 {
    master_capped_skill_key(e, raw, id.map(|i| JsNum::Num(i as f64)).as_ref())
}

/// `masterCappedSkill(entity, raw, id)` for an id as a save holds it.
pub fn master_capped_skill_key(e: &Character, raw: f64, id: Option<&JsNum>) -> f64 {
    if !e.is_player || !(raw > 100.0) {
        return raw;
    }
    if master_skills_active(e) && id.is_none_or(|id| id.nullish() || is_mastered_key(e, id)) {
        return raw;
    }
    100.0
}
