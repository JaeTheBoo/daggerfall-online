//! Skill advancement and the level a character has earned (src/systems/advancement.js): the uses a raise costs,
//! the raise wait, each skill's progress as the sheet shows it, the raise pass and the level-up check.
//!
//! Online the character's home runs the raise and the level-up (the page asks); offline the page runs them. The
//! raise pass is ported so a page can predict what the home will answer.

use crate::character::{Bank, Character, Skills};
use crate::js;
use crate::jsval::JsNum;
use crate::level::{held_sum, online_level_for, release_cap_latch, LEVEL_CAP};
use crate::master::{
    master_skills_active, mastery_refusal, skill_can_pass_cap, skill_can_pass_cap_key,
};
use crate::skills::{level_up_skill_sum, set_skill_recently_increased, SKILL_COUNT};
use crate::softcap::{
    milestone_at, softcap_cost_multiplier, Milestone, SKILL_HARD_CAP, SKILL_SOFT_CAP,
};

/// `SKILL_ADVANCEMENT_MULTIPLIER`: each skill's uses multiplier (DFU's SkillAdvancementMultiplier).
pub const SKILL_ADVANCEMENT_MULTIPLIER: [f64; SKILL_COUNT] = [
    12.0, 1.0, 1.0, 5.0, 15.0, 15.0, 15.0, 15.0, 15.0, 15.0, 15.0, 15.0, 15.0, 2.0, 1.0, 2.0, 2.0,
    1.0, 2.0, 1.0, 4.0, 50.0, 1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 2.0, 2.0, 2.0, 2.0, 2.0, 1.0, 8.0,
];

/// `SKILL_RAISE_CHECK_INTERVAL`: the raise wait, in classic minutes.
pub const SKILL_RAISE_CHECK_INTERVAL: f64 = 360.0;
/// `LEVELUP_BONUS_POOL_MIN`.
pub const LEVELUP_BONUS_POOL_MIN: f64 = 4.0;
/// `LEVELUP_BONUS_POOL_MAX`.
pub const LEVELUP_BONUS_POOL_MAX: f64 = 6.0;
/// `LEVELUP_SKILL_SUM_PER_LEVEL`.
pub const LEVELUP_SKILL_SUM_PER_LEVEL: f64 = 15.0;

fn mult_of(i: usize) -> f64 {
    SKILL_ADVANCEMENT_MULTIPLIER
        .get(i)
        .copied()
        .unwrap_or(f64::NAN)
}

/// `SKILL_ADVANCEMENT_MULTIPLIER[key]` for a key as a save holds it.
fn mult_at(key: &JsNum) -> f64 {
    key.as_index().map_or(f64::NAN, mult_of)
}

/// `skillUsesForAdvancement(value, skillMult, careerAdvMult, level)`: the uses the next point costs.
pub fn skill_uses_for_advancement(
    value: f64,
    skill_mult: f64,
    career_mult: f64,
    level: f64,
) -> f64 {
    let level_mod = crate::jspow::pow(1.04, level);
    ((value * skill_mult * career_mult * level_mod * 2.0) / 5.0).floor() + 1.0
}

/// `softcapUsesForAdvancement(...)`: the same, times the softcap's ladder.
pub fn softcap_uses_for_advancement(
    value: f64,
    skill_mult: f64,
    career_mult: f64,
    level: f64,
) -> f64 {
    skill_uses_for_advancement(value, skill_mult, career_mult, level)
        * softcap_cost_multiplier(value)
}

/// `calculatePlayerLevel(startingSum, currentSum)`: DFU's level from the skill sums.
pub fn calculate_player_level(starting_sum: f64, current_sum: f64) -> f64 {
    ((current_sum - starting_sum + 28.0) / LEVELUP_SKILL_SUM_PER_LEVEL).floor()
}

/// `levelUpSkillSumAnchor(currentSum, level)`: the starting sum that makes `currentSum` read `level`.
pub fn level_up_skill_sum_anchor(current_sum: f64, level: f64) -> f64 {
    current_sum + 28.0 - level * LEVELUP_SKILL_SUM_PER_LEVEL
}

/// `raisePriceLevel(entity)`: the level a raise is priced at. Online, the level the skills earned.
pub fn raise_price_level(e: &Character) -> f64 {
    let level = e.level_or1();
    if !e.online || !e.has_career() || e.skill_list().is_none() {
        return level;
    }
    // `startingLevelUpSkillSum ?? levelUpSkillSum(entity)`, read by `Number.isFinite`: only a number counts
    let start = if e.starting_level_up_skill_sum.nullish() {
        level_up_skill_sum(e).unwrap_or(f64::NAN)
    } else {
        e.starting_level_up_skill_sum.number().unwrap_or(f64::NAN)
    };
    let held = held_sum(e).number().unwrap_or(f64::NAN);
    js::max(level, online_level_for(start, held))
}

/// `alreadyMasteredASkill(entity)`: a primary skill at 100 or more. `None` where the JS throws (no class or no
/// skills).
pub fn already_mastered_a_skill(e: &Character) -> Option<bool> {
    let list = e.career.as_ref()?.primary_skills.as_ref()?;
    for id in list {
        // `entity.skills[id]` throws only on a missing skill list
        e.skills.as_ref()?;
        if e.skill_at(id).num() >= SKILL_SOFT_CAP {
            return Some(true);
        }
    }
    Some(false)
}

/// `0x10000 - ((reflexes - 2) << 13)`: the reflexes setting's share of the tallies, in 16.16.
fn reflexes_mod(reflexes: f64) -> f64 {
    // the shift is int32, the subtraction a double's
    65536.0 - js::to_int32(reflexes - 2.0).wrapping_shl(13) as f64
}

/// `(uses * reflexesMod) >> 16`.
fn calc_uses(uses: f64, rm: f64) -> f64 {
    (js::to_int32(uses * rm) >> 16) as f64
}

/// Why a skill's raise is held, as the sheet marks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RaiseHeld {
    /// At its cap.
    Cap,
    /// At 100 and may be mastered.
    Master,
    /// Held at 95 by Daggerfall's mastery lock.
    Lock,
}

impl RaiseHeld {
    /// The JS string.
    pub fn as_str(self) -> &'static str {
        match self {
            RaiseHeld::Cap => "cap",
            RaiseHeld::Master => "master",
            RaiseHeld::Lock => "lock",
        }
    }
}

/// `skillAdvanceProgress(entity, i)`: a skill's tally against the next point, as the skills screen shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkillProgress {
    /// The uses counted.
    pub have: f64,
    /// The uses the next point costs.
    pub need: f64,
    /// The next point is ready at the next raise.
    pub ready: bool,
    /// Why the raise is held, if it is.
    pub held: Option<RaiseHeld>,
    /// Classic minutes until the raise wait is over.
    pub wait: f64,
}

/// `skillCheckWait(entity, now)`: classic minutes until the next raise check (0 with no clock).
pub fn skill_check_wait(e: &Character, now: Option<f64>) -> f64 {
    let Some(now) = now.filter(|n| n.is_finite()) else {
        return 0.0;
    };
    js::max(
        0.0,
        e.last_skill_check_time.or(0.0).floor() + SKILL_RAISE_CHECK_INTERVAL + 1.0 - now.floor(),
    )
}

fn career_mult(e: &Character) -> f64 {
    e.career
        .as_ref()
        .map_or(1.0, |c| c.advancement_multiplier.or(1.0))
}

/// `entity.skillUses?.[key] ?? 0`.
fn tally_at(e: &Character, key: &JsNum) -> f64 {
    key.as_index()
        .and_then(|i| e.skill_uses.as_ref()?.get(i))
        .map_or(0.0, |v| v.or(0.0))
}

fn tally(e: &Character, i: usize) -> f64 {
    tally_at(e, &JsNum::Num(i as f64))
}

/// `(entity.reflexes ?? 2)`'s share.
fn reflexes_mod_or2(e: &Character) -> f64 {
    reflexes_mod(e.reflexes.or(2.0))
}

/// `skillAdvanceProgress(entity, i, { now })`. `None` where the JS throws.
pub fn skill_advance_progress(e: &Character, i: usize, now: Option<f64>) -> Option<SkillProgress> {
    let wait = skill_check_wait(e, now);
    let value = e.skill_or0(i);
    let needed =
        skill_uses_for_advancement(value, mult_of(i), career_mult(e), raise_price_level(e));
    let rm = reflexes_mod_or2(e);
    let t = tally(e, i);
    if value >= SKILL_SOFT_CAP && skill_can_pass_cap(e, i) {
        if value >= SKILL_HARD_CAP {
            return Some(SkillProgress {
                have: 0.0,
                need: 0.0,
                ready: false,
                held: Some(RaiseHeld::Cap),
                wait,
            });
        }
        let cost = needed * softcap_cost_multiplier(value);
        let uses = ((t * rm) / 65536.0).floor();
        let banked = e.skill_progress.at(i).or(0.0);
        return Some(SkillProgress {
            have: (banked * cost).floor() + uses,
            need: cost,
            ready: banked + uses / cost >= 1.0,
            held: None,
            wait,
        });
    }
    let have = calc_uses(t, rm);
    let held = if value >= 100.0 {
        Some(if mastery_refusal(e, i).is_none() {
            RaiseHeld::Master
        } else {
            RaiseHeld::Cap
        })
    } else if value >= 95.0 && !master_skills_active(e) && locked_by(e, i as f64)? {
        Some(RaiseHeld::Lock)
    } else {
        None
    };
    Some(SkillProgress {
        have,
        need: needed,
        ready: held.is_none() && have >= needed,
        held,
        wait,
    })
}

fn meets_below_cap(e: &Character, j: &JsNum) -> bool {
    calc_uses(tally_at(e, j), reflexes_mod_or2(e))
        >= skill_uses_for_advancement(
            e.skill_at(j).or(0.0),
            mult_at(j),
            career_mult(e),
            raise_price_level(e),
        )
}

/// Daggerfall's 95 lock: a skill at 95..99 is held while a primary skill has reached 100, or one at 99 is about to.
fn locked_by(e: &Character, i: f64) -> Option<bool> {
    if already_mastered_a_skill(e)? {
        return Some(true);
    }
    let primaries = e
        .career
        .as_ref()
        .and_then(|c| c.primary_skills.clone())
        .unwrap_or_default();
    for j in &primaries {
        // `j >= i` and `skills?.[j] !== 99` keep the walk to lower ids, so it ends
        if j.num() >= i || !e.skill_at(j).is(99.0) || skill_can_pass_cap_key(e, j) {
            continue;
        }
        if meets_below_cap(e, j) && !locked_by(e, j.num())? {
            return Some(true);
        }
    }
    Some(false)
}

/// `skillsReadyToImprove(entity)`: the skills whose next point is ready.
pub fn skills_ready_to_improve(e: &Character) -> Option<Vec<usize>> {
    let Some(uses) = e.skill_uses.as_ref().filter(|_| e.chargen_done) else {
        return Some(Vec::new());
    };
    let mut out = Vec::new();
    for i in 0..uses.len() {
        if skill_advance_progress(e, i, None)?.ready {
            out.push(i);
        }
    }
    Some(out)
}

/// `countReadyToImprove(entity, { now })`: how many skills the next raise will raise; 0 while the raise wait
/// runs, the character's own or the home's (`held_wait_ms`, heldWaits.js's `heldWaitMs('raise')`).
pub fn count_ready_to_improve(e: &Character, now: Option<f64>, held_wait_ms: f64) -> Option<usize> {
    if !e.chargen_done || e.skill_uses.is_none() || skill_check_wait(e, now) > 0.0 {
        return Some(0);
    }
    if held_wait_ms > 0.0 {
        return Some(0);
    }
    Some(skills_ready_to_improve(e)?.len())
}

/// `earnedLevel(entity)`: the level the skill sums have earned (online, shared out to 45).
pub fn earned_level(e: &Character) -> f64 {
    if e.online {
        // `onlineLevelFor` reads its sums with `Number.isFinite`: only numbers count
        online_level_for(
            e.starting_level_up_skill_sum.number().unwrap_or(f64::NAN),
            held_sum(e).number().unwrap_or(f64::NAN),
        )
    } else {
        js::min(
            LEVEL_CAP,
            calculate_player_level(
                e.starting_level_up_skill_sum.num(),
                e.current_level_up_skill_sum.num(),
            ),
        )
    }
}

/// `checkForLevelUp(entity)`: latch a level-up when the sums owe one. Answers whether one is owed.
pub fn check_for_level_up(e: &mut Character) -> bool {
    release_cap_latch(e);
    let calculated = earned_level(e);
    let level = e.level.num();
    let up = level < calculated;
    if up {
        e.ready_to_level_up = JsNum::Bool(true);
        e.pending_level = JsNum::Num(level + 1.0);
    }
    up
}

/// What a raise pass did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RaiseOutcome {
    /// The skills raised, in id order.
    pub raised: Vec<usize>,
    /// The milestones reached, with their skill.
    pub milestones: Vec<(usize, &'static Milestone)>,
    /// A primary skill reached 100 (DFU's mastery notice).
    pub mastered: Vec<usize>,
    /// The sums now owe a level-up (the caller opens the level-up; nothing is applied here).
    pub level_up: bool,
}

/// `raiseSkills(entity, classicTimeMinutes)` with an `onLevelUp` handler: the raise pass, once the wait is over.
/// `None` where the JS throws (no skills, no class or no tallies); the Oblivion leveling is not handled here.
pub fn raise_skills(e: &mut Character, classic_minutes: f64) -> Option<RaiseOutcome> {
    let mut out = RaiseOutcome::default();
    if !e.chargen_done {
        return Some(out);
    }
    if classic_minutes - e.last_skill_check_time.or(0.0) <= SKILL_RAISE_CHECK_INTERVAL {
        return Some(out);
    }
    e.last_skill_check_time = JsNum::Num(classic_minutes);
    let n = e.skill_uses.as_ref()?.len();
    // the JS reads the skills and the class only inside the loop, so an empty tally list throws nothing
    let career_adv = if n == 0 {
        f64::NAN
    } else {
        e.skills.as_ref()?;
        e.career.as_ref()?.advancement_multiplier.num()
    };
    let price_level = raise_price_level(e);
    for i in 0..n {
        let value = e.skill_or_nan(i);
        let needed = skill_uses_for_advancement(value, mult_of(i), career_adv, price_level);
        let rm = reflexes_mod(e.reflexes.num());
        let uses_i = e.skill_uses.as_ref().map_or(0.0, |u| u[i].num());
        let calc = calc_uses(uses_i, rm);
        let master = master_skills_active(e);
        if value >= SKILL_SOFT_CAP && skill_can_pass_cap(e, i) {
            if value >= SKILL_HARD_CAP {
                continue;
            }
            let uses = ((uses_i * rm) / 65536.0).floor();
            let cost = needed * softcap_cost_multiplier(value);
            if e.skill_progress == Bank::None {
                e.skill_progress = Bank::List(vec![JsNum::Num(0.0); n]);
            }
            let prog = e.skill_progress.entries_mut()?;
            if prog.len() <= i {
                prog.resize(i + 1, JsNum::Undefined);
            }
            let p = prog[i].or(0.0) + uses / cost;
            prog[i] = JsNum::Num(p);
            if let Some(u) = e.skill_uses.as_mut() {
                u[i] = JsNum::Num(0.0);
            }
            if !(p >= 1.0) {
                continue;
            }
            let next_cost =
                softcap_uses_for_advancement(value + 1.0, mult_of(i), career_adv, price_level);
            if let Some(prog) = e.skill_progress.entries_mut() {
                prog[i] = JsNum::Num(((p - 1.0) * cost) / next_cost);
            }
            set_skill(e, i, value + 1.0);
            set_skill_recently_increased(e, i)?;
            out.raised.push(i);
            if let Some(m) = milestone_at(value + 1.0) {
                out.milestones.push((i, m));
            }
            continue;
        }
        if calc < needed {
            continue;
        }
        if let Some(u) = e.skill_uses.as_mut() {
            u[i] = JsNum::Num(0.0);
        }
        if value < 100.0 && (value < 95.0 || master || !already_mastered_a_skill(e)?) {
            set_skill(e, i, value + 1.0);
            set_skill_recently_increased(e, i)?;
            out.raised.push(i);
            if value + 1.0 == 100.0
                && e.career
                    .as_ref()
                    .is_some_and(|c| crate::character::Career::group_has(&c.primary_skills, i))
            {
                out.mastered.push(i);
            }
        }
    }
    if !out.raised.is_empty() && !e.online {
        let sum = level_up_skill_sum(e)?;
        if !(e.current_level_up_skill_sum.num() >= sum) {
            e.current_level_up_skill_sum = JsNum::Num(sum);
        }
    }
    out.level_up = check_for_level_up(e);
    Some(out)
}

fn set_skill(e: &mut Character, i: usize, v: f64) {
    match e.skills.as_mut() {
        Some(Skills::List(l)) => {
            if let Some(slot) = l.get_mut(i) {
                *slot = JsNum::Num(v);
            }
        }
        Some(Skills::Map(m)) => {
            m.0.insert(i, JsNum::Num(v));
        }
        _ => {}
    }
}
