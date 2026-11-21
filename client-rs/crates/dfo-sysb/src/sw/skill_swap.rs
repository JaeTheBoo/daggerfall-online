//! Changing a class skill: src/systems/skillSwap.js (`swapOutChoices`, `swapInChoices`, `swapTradeChoices`,
//! `skillSwapRefusal`, `swappedCareer`, `swapOpens`, `swapShortfall`, `startAfterRise`, `swapSkill`).
//!
//! A character gives up an unmastered class skill for one outside the class (or trades it with a class skill of
//! another group), for SKILL_SWAP_GOLD. The JS pays the gold and writes the career and the two level sums onto the
//! character; here [`swap_skill`] answers them as a [`SwapDone`] and the host applies them (the gold through src/systems/court.js
//! `payUndoable`, the given-up lists through `skill_swap_kept::kept_after_swap`). The purse (`have`) is
//! src/systems/specReset.js `resetGold`, read by the host.

use dfo_sheet::character::{Career, Character};
use dfo_sheet::js::intl_number;
use dfo_sheet::jsval::JsNum;
use dfo_sheet::level::{held_sum, level_sum_top, online_level_for, sums_finite};
use dfo_sheet::master::{career_group_of, career_group_of_key, is_mastered_key, is_mastered_skill, CareerGroup};
use dfo_sheet::skills::{level_up_skill_sum, SKILL_COUNT, SKILL_NAMES_EN};

/// The price of one swap.
pub const SKILL_SWAP_GOLD: f64 = 100_000.0;

/// `swapOutChoices`: the class skills the character may give up: in a group and not mastered, primary first.
pub fn swap_out_choices(e: &Character) -> Vec<JsNum> {
    let Some(c) = e.career.as_ref() else { return Vec::new() };
    [&c.primary_skills, &c.major_skills, &c.minor_skills]
        .into_iter()
        .flat_map(|l| l.as_deref().unwrap_or(&[]).iter())
        .filter(|id| !is_mastered_key(e, id))
        .cloned()
        .collect()
}

/// `swapInChoices`: every skill outside the class.
pub fn swap_in_choices(e: &Character) -> Vec<usize> {
    if e.career.is_none() {
        return Vec::new();
    }
    (0..SKILL_COUNT).filter(|&id| career_group_of(e, id).is_none()).collect()
}

/// `swapTradeChoices`: the class skills of another group that may take `out`'s place.
pub fn swap_trade_choices(e: &Character, out: usize) -> Vec<JsNum> {
    let Some(group) = career_group_of(e, out) else { return Vec::new() };
    swap_out_choices(e).into_iter().filter(|id| career_group_of_key(e, id) != Some(group)).collect()
}

/// `skillSwapRefusal`: why giving up `out` for `inn` cannot be done now, or None. `have` is the purse
/// (src/systems/specReset.js `resetGold`).
pub fn skill_swap_refusal(e: &Character, out: usize, inn: usize, have: f64) -> Option<String> {
    if e.career.is_none() {
        return Some("You have no class to change.".into());
    }
    if career_group_of(e, out).is_none() {
        return Some("Choose one of your class skills to give up.".into());
    }
    if is_mastered_skill(e, out) {
        return Some("A mastered skill stays in your class.".into());
    }
    let inn_key = JsNum::Num(inn as f64);
    if !swap_in_choices(e).contains(&inn) && !swap_trade_choices(e, out).iter().any(|id| id.strict_eq(&inn_key)) {
        return Some(if is_mastered_skill(e, inn) {
            "A mastered skill stays in its group.".into()
        } else {
            "Choose a skill outside your class, or one from another group, to take its place.".into()
        });
    }
    if have.is_nan() || have < SKILL_SWAP_GOLD {
        let (g, h) = (intl_number(SKILL_SWAP_GOLD), intl_number(have));
        return Some(if e.online {
            format!("Changing a class skill costs {g} gold. You have {h}.")
        } else {
            format!("Changing a class skill costs {g} gold, paid in coins or letters of credit. You have {h}.")
        });
    }
    if !sums_finite(e) {
        return Some("Your skills cannot be read. Load your character again first.".into());
    }
    None
}

/// The group's word in a sentence.
fn group_word(g: Option<CareerGroup>) -> &'static str {
    match g {
        Some(CareerGroup::Primary) => "primary",
        Some(CareerGroup::Major) => "major",
        _ => "minor",
    }
}

/// A group's list on a career.
fn list_mut(c: &mut Career, g: CareerGroup) -> &mut Option<Vec<JsNum>> {
    match g {
        CareerGroup::Primary => &mut c.primary_skills,
        CareerGroup::Major => &mut c.major_skills,
        CareerGroup::Minor => &mut c.minor_skills,
    }
}

/// `swappedCareer`: the career with `inn` in `out`'s place in its group, and `out` in `inn`'s where `inn` is a class
/// skill of another group; the original when `out` is in no group. The second answer is the JS's `swapped` mark
/// (the career is no longer the class file its index names).
pub fn swapped_career(e: &Character, out: usize, inn: usize) -> (Option<Career>, bool) {
    let Some(group) = career_group_of(e, out) else { return (e.career.clone(), false) };
    let Some(mut c) = e.career.clone() else { return (None, false) };
    let (o, i) = (JsNum::Num(out as f64), JsNum::Num(inn as f64));
    if let Some(other) = career_group_of(e, inn).filter(|&g| g != group) {
        if let Some(l) = list_mut(&mut c, other).as_mut() {
            l.iter_mut().filter(|id| id.strict_eq(&i)).for_each(|id| *id = o.clone());
        }
    }
    if let Some(l) = list_mut(&mut c, group).as_mut() {
        l.iter_mut().filter(|id| id.strict_eq(&o)).for_each(|id| *id = i.clone());
    }
    (Some(c), true)
}

/// The character with the swapped career.
fn with_swap(e: &Character, out: usize, inn: usize) -> Character {
    Character { career: swapped_career(e, out, inn).0, ..e.clone() }
}

/// `swapOpens`: whether one swap of `out` for `inn` lets `possible` (a family's law) answer yes.
pub fn swap_opens(e: &Character, out: usize, inn: usize, possible: impl Fn(&Character) -> bool) -> bool {
    e.career.is_some() && possible(&with_swap(e, out, inn))
}

/// `swapShortfall`: the points the class's sum would sit under the sum the level stands on after the swap; 0 when
/// none. NaN where the swapped sum cannot be read (the JS throws).
pub fn swap_shortfall(e: &Character, out: usize, inn: usize) -> f64 {
    if e.career.is_none() {
        return 0.0;
    }
    let sum = level_up_skill_sum(&with_swap(e, out, inn)).unwrap_or(f64::NAN);
    crate::js::max(0.0, held_sum(e).num() - sum)
}

/// `startAfterRise`: the starting sum that keeps the level when the stored sum rises from `held` to `now`. `start`
/// is the stored starting sum (`startingLevelUpSkillSum ?? 0`).
pub fn start_after_rise(online: bool, start: f64, held: f64, now: f64) -> f64 {
    let top = level_sum_top();
    let room = top - start;
    if !online || room.is_nan() || room <= 0.0 || now >= top || now == held {
        return start + (now - held);
    }
    let share = (held - start) / room;
    let level = online_level_for(start, held);
    let mut s = (now - top * share) / (1.0 - share);
    for _ in 0..8 {
        let l = online_level_for(s, now);
        if l == level {
            break;
        }
        s += if l > level { 1e-9 } else { -1e-9 };
    }
    s
}

/// What a swap writes onto the character.
#[derive(Debug, Clone, PartialEq)]
pub struct SwapDone {
    /// The new career (marked swapped).
    pub career: Option<Career>,
    /// `startingLevelUpSkillSum`.
    pub starting_sum: f64,
    /// `currentLevelUpSkillSum`.
    pub current_sum: f64,
    /// The words said.
    pub text: String,
}

/// `swapSkill`: the swap's refusal, or what it writes: `inn` in `out`'s place (and `out` in `inn`'s, a trade), and
/// both level sums moved by what the swap takes the class's sum above the held one (nothing for a swap that lowers
/// it). The gold is the host's to take.
pub fn swap_skill(e: &Character, out: usize, inn: usize, have: f64) -> Result<SwapDone, String> {
    if let Some(why) = skill_swap_refusal(e, out, inn, have) {
        return Err(why);
    }
    let group = career_group_of(e, out);
    let other = career_group_of(e, inn);
    let held = held_sum(e).num();
    let swapped = with_swap(e, out, inn);
    let rise = crate::js::max(0.0, level_up_skill_sum(&swapped).unwrap_or(f64::NAN) - held);
    let start = e.starting_level_up_skill_sum.number().unwrap_or(0.0);
    let name = |id: usize| SKILL_NAMES_EN.get(id).copied().unwrap_or("undefined");
    let text = if other.is_some() {
        format!(
            "{} is now one of your {} skills, and {} one of your {} skills.",
            name(inn),
            group_word(group),
            name(out),
            group_word(other)
        )
    } else {
        format!("{} is now one of your {} skills, in place of {}.", name(inn), group_word(group), name(out))
    };
    Ok(SwapDone {
        career: swapped.career,
        starting_sum: start_after_rise(e.online, start, held, held + rise),
        current_sum: held + rise,
        text,
    })
}
