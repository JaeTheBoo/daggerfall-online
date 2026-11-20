//! The skill softcap (src/systems/skillSoftcap.js): past 100 a skill's point is worth a quarter of one in a
//! formula, plus the milestones, and each point costs more uses.

use crate::js;

/// `SKILL_SOFT_CAP`.
pub const SKILL_SOFT_CAP: f64 = 100.0;
/// `SKILL_HARD_CAP`.
pub const SKILL_HARD_CAP: f64 = 200.0;
/// `OVERCAP_POINT_WEIGHT`: a point above the soft cap in a formula.
pub const OVERCAP_POINT_WEIGHT: f64 = 0.25;
/// `CLIMB_OVERCAP_SPEED_PER_POINT`.
pub const CLIMB_OVERCAP_SPEED_PER_POINT: f64 = 0.01;

/// One step of the cost ladder: the uses multiplier while the skill reads `from..to`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftcapTier {
    /// The first value of the step.
    pub from: f64,
    /// The value after the last of the step.
    pub to: f64,
    /// The uses multiplier.
    pub mult: f64,
}

/// `SOFTCAP_TIERS`.
pub const SOFTCAP_TIERS: [SoftcapTier; 3] = [
    SoftcapTier {
        from: 100.0,
        to: 125.0,
        mult: 1.5,
    },
    SoftcapTier {
        from: 125.0,
        to: 150.0,
        mult: 2.0,
    },
    SoftcapTier {
        from: 150.0,
        to: 200.0,
        mult: 4.0,
    },
];

/// A milestone: effective points granted once a skill reaches `at`, and the title the notice prints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Milestone {
    /// The skill value.
    pub at: f64,
    /// The effective points it adds.
    pub bonus: f64,
    /// The title.
    pub title: &'static str,
}

/// `SKILL_MILESTONES`.
pub const SKILL_MILESTONES: [Milestone; 4] = [
    Milestone {
        at: 125.0,
        bonus: 2.0,
        title: "Expert",
    },
    Milestone {
        at: 150.0,
        bonus: 3.0,
        title: "Master",
    },
    Milestone {
        at: 175.0,
        bonus: 4.0,
        title: "Grandmaster",
    },
    Milestone {
        at: 200.0,
        bonus: 6.0,
        title: "Legend",
    },
];

/// `clampSkill(v)`: 0..200, a non-number reading 0.
pub fn clamp_skill(v: f64) -> f64 {
    js::max(
        0.0,
        js::min(SKILL_HARD_CAP, if v.is_finite() { v } else { 0.0 }),
    )
}

/// `softcapCostMultiplier(v)`: the uses multiplier for raising a skill that reads `v`; infinite at the hard cap.
pub fn softcap_cost_multiplier(v: f64) -> f64 {
    if !(v >= SKILL_SOFT_CAP) {
        return 1.0;
    }
    SOFTCAP_TIERS
        .iter()
        .find(|t| v < t.to)
        .map_or(f64::INFINITY, |t| t.mult)
}

/// `milestoneAt(v)`: the milestone a skill reaching exactly `v` has just passed.
pub fn milestone_at(v: f64) -> Option<&'static Milestone> {
    SKILL_MILESTONES.iter().find(|m| m.at == v)
}

/// `milestoneBonus(v)`: every milestone bonus at or below `v`.
pub fn milestone_bonus(v: f64) -> f64 {
    SKILL_MILESTONES
        .iter()
        .filter(|m| v >= m.at)
        .fold(0.0, |b, m| b + m.bonus)
}

/// `effectiveSkill(v)`: what a formula sees. 1..100 verbatim; above it a quarter a point plus the milestones.
pub fn effective_skill(v: f64) -> f64 {
    if !(v > SKILL_SOFT_CAP) {
        return v;
    }
    let c = clamp_skill(v);
    (SKILL_SOFT_CAP + (c - SKILL_SOFT_CAP) * OVERCAP_POINT_WEIGHT + milestone_bonus(c)).floor()
}

/// `EFFECTIVE_SKILL_MAX`: `effectiveSkill(200)`.
pub fn effective_skill_max() -> f64 {
    effective_skill(SKILL_HARD_CAP)
}

/// `overcapClimbSpeed(liveClimbing)`: the climb speed's multiplier for a live Climbing value.
pub fn overcap_climb_speed(live_climbing: f64) -> f64 {
    let gain = js::min(effective_skill_max(), live_climbing) - SKILL_SOFT_CAP;
    if gain > 0.0 {
        1.0 + gain * CLIMB_OVERCAP_SPEED_PER_POINT
    } else {
        1.0
    }
}

/// `SKILL_CATEGORY`: how the real-use law weighs a skill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkillCategory {
    /// Backstabbing, Dodging, the weapons, Hand-to-Hand, Archery, Critical Strike.
    Combat,
    /// The six schools.
    Magic,
    /// Everything else.
    Utility,
}

impl SkillCategory {
    /// The JS string.
    pub fn as_str(self) -> &'static str {
        match self {
            SkillCategory::Combat => "combat",
            SkillCategory::Magic => "magic",
            SkillCategory::Utility => "utility",
        }
    }
}

/// `skillCategory(id)`.
pub fn skill_category(id: usize) -> SkillCategory {
    match id {
        19 | 20 | 28..=34 => SkillCategory::Combat,
        22..=27 => SkillCategory::Magic,
        _ => SkillCategory::Utility,
    }
}
