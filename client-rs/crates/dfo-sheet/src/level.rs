//! Levels: the cap (levelCap.js), the online health floor (levelEven.js), the online climb shared out to 45
//! (levelClimb.js) and the level-up act's rule (levelUpAct.js), which the page runs before it asks and again on
//! the server's yes, and the server's judge runs on its own copy.

use crate::advance::{check_for_level_up, earned_level};
use crate::character::{Career, Character, Skills, Stat};
use crate::derived::{hit_points_modifier, hit_points_per_level_up};
use crate::js;
use crate::master::{master_capped_skill, skill_can_pass_cap};
use crate::rolls::SeededRolls;
use crate::skills::{js_number, level_up_skill_sum, SKILL_COUNT};
use crate::softcap::{effective_skill_max, SKILL_SOFT_CAP};
use crate::spread::{add_spread, spread_refusal, SpreadRefusal};
use crate::vitals::{max_health, max_health_with, raw_max_health, refresh_online_layer};

/// `LEVEL_CAP`: the highest level a character reaches.
pub const LEVEL_CAP: f64 = 45.0;
/// `ONLINE_BONUS_POOL`: every online level's attribute points.
pub const ONLINE_BONUS_POOL: f64 = 5.0;
/// `HP_MIN` (customClass.js): the least health a level a lawful class has.
pub const HP_MIN: f64 = 4.0;
/// `HP_MAX` (customClass.js).
pub const HP_MAX: f64 = 30.0;
/// The level formula's head start (`28`) and points a level (`15`).
const HEAD_START: f64 = 28.0;
const PER_LEVEL: f64 = 15.0;
/// `ONLINE_LEVEL_CAP * PER_LEVEL - HEAD_START`.
const CLIMB_SHARE: f64 = LEVEL_CAP * PER_LEVEL - HEAD_START;
/// `ROLLED_START_AVERAGE`.
pub const ROLLED_START_AVERAGE: f64 = 154.0;
/// chargen.js `PRIMARY_SKILL_MIN`, `MAJOR_SKILL_MIN`, `MINOR_SKILL_MIN`, `BONUS_POOL_PER_SKILL_GROUP`.
pub const PRIMARY_SKILL_MIN: f64 = 28.0;
/// See `PRIMARY_SKILL_MIN`.
pub const MAJOR_SKILL_MIN: f64 = 18.0;
/// See `PRIMARY_SKILL_MIN`.
pub const MINOR_SKILL_MIN: f64 = 13.0;
/// See `PRIMARY_SKILL_MIN`.
pub const BONUS_POOL_PER_SKILL_GROUP: f64 = 6.0;

/// `ROLLED_START_MIN`: the least starting skill sum chargen can roll.
pub fn rolled_start_min() -> f64 {
    3.0 * PRIMARY_SKILL_MIN
        + BONUS_POOL_PER_SKILL_GROUP
        + 2.0 * MAJOR_SKILL_MIN
        + ((2.0 * BONUS_POOL_PER_SKILL_GROUP) / 3.0).ceil()
        + MINOR_SKILL_MIN
        + (BONUS_POOL_PER_SKILL_GROUP / 6.0).ceil()
}

/// `ROLLED_START_MAX`.
pub fn rolled_start_max() -> f64 {
    3.0 * (PRIMARY_SKILL_MIN + 3.0)
        + BONUS_POOL_PER_SKILL_GROUP
        + 2.0 * (MAJOR_SKILL_MIN + 3.0)
        + BONUS_POOL_PER_SKILL_GROUP
        + MINOR_SKILL_MIN
        + 3.0
        + BONUS_POOL_PER_SKILL_GROUP
}

/// `LEGACY_START_MAX`.
pub fn legacy_start_max() -> f64 {
    rolled_start_max() + 6.0 * 3.0
}

/// `LEVEL_SUM_TOP`: the highest level-up sum (six counted skills at their top).
pub fn level_sum_top() -> f64 {
    5.0 * effective_skill_max() + SKILL_SOFT_CAP
}

/// `RAW_PER_POINT_PAST`: raw skill points per point of the sum past 100.
pub fn raw_per_point_past() -> f64 {
    (2.0 * SKILL_SOFT_CAP - SKILL_SOFT_CAP) / (effective_skill_max() - SKILL_SOFT_CAP)
}

/// `atLevelCap(entity)`.
pub fn at_level_cap(e: &Character) -> bool {
    e.level_or1() >= LEVEL_CAP
}

/// `releaseCapLatch(entity)`: a level latched before the cap is let go at it. Answers whether one was.
pub fn release_cap_latch(e: &mut Character) -> bool {
    if e.ready_to_level_up != Some(true) || e.oghma_level_up || !at_level_cap(e) {
        return false;
    }
    e.ready_to_level_up = Some(false);
    e.pending_level = None;
    e.pending_bonus_pool = None;
    true
}

/// `averageLevelHp(h, endurance)`: the class's average level health roll, before the floor of 1.
pub fn average_level_hp(h: f64, endurance: f64) -> f64 {
    ((h / 2.0).trunc() + h) / 2.0 + hit_points_modifier(endurance)
}

/// `evenHpFloor(entity, endurance)`: the online floor on the maximum health of the class at its level; 0 with no
/// class or level.
pub fn even_hp_floor(career: Option<&Career>, level: Option<f64>, endurance: f64) -> f64 {
    let h = career
        .and_then(|c| c.hit_points_per_level)
        .unwrap_or(f64::NAN);
    let level = level.unwrap_or(f64::NAN);
    if !(h > 0.0) || !(level >= 1.0) || !endurance.is_finite() {
        return 0.0;
    }
    (25.0 + h + (level.trunc() - 1.0) * js::max(1.0, average_level_hp(h, endurance))).floor()
}

/// `evenHpOf(entity, endurance)`: the health the floor lays over the stored maximum `stored`.
pub fn even_hp_of(e: &Character, stored: Option<f64>, endurance: f64) -> f64 {
    let Some(stored) = stored.filter(|s| s.is_finite()) else {
        return 0.0;
    };
    js::max(
        0.0,
        even_hp_floor(e.career.as_ref(), e.level, endurance) - stored,
    )
}

/// `skillsWhole(skills)`: 35 finite numbers.
pub fn skills_whole(e: &Character) -> bool {
    e.skill_list()
        .is_some_and(|l| l.len() == SKILL_COUNT && l.iter().all(|v| v.is_some_and(f64::is_finite)))
}

fn live_sum(e: &Character) -> f64 {
    if e.career.is_none() || !skills_whole(e) {
        return f64::NAN;
    }
    level_up_skill_sum(e).unwrap_or(f64::NAN)
}

/// `heldSum(entity)`: the sum the character holds (never below its live sum). `None` where the JS answers
/// `undefined`.
pub fn held_sum(e: &Character) -> Option<f64> {
    let held = e.current_level_up_skill_sum;
    let sum = live_sum(e);
    if !sum.is_finite() {
        return held;
    }
    Some(match held {
        Some(h) if h >= sum => h,
        _ => sum,
    })
}

/// `sumsFinite(entity)`.
pub fn sums_finite(e: &Character) -> bool {
    e.starting_level_up_skill_sum.is_some_and(f64::is_finite)
        && e.current_level_up_skill_sum.is_some_and(f64::is_finite)
        && live_sum(e).is_finite()
}

/// `birthSkillOk(save, { legacy })`: a new character's skills as chargen could have made them.
pub fn birth_skill_ok(e: &Character, legacy: bool) -> bool {
    let max = if legacy {
        legacy_start_max()
    } else {
        rolled_start_max()
    };
    let Some(start) = e.starting_level_up_skill_sum else {
        return false;
    };
    if !(start.trunc() == start && start.is_finite() && start >= rolled_start_min() && start <= max)
    {
        return false;
    }
    if e.current_level_up_skill_sum != Some(start)
        || e.skill_list().is_none_or(|l| l.len() != SKILL_COUNT)
    {
        return false;
    }
    let Some(c) = &e.career else { return false };
    if c.primary_skills.len() != 3 || c.major_skills.len() != 3 || c.minor_skills.len() != 6 {
        return false;
    }
    let mut ids: Vec<usize> = [
        &c.primary_skills[..],
        &c.major_skills[..],
        &c.minor_skills[..],
    ]
    .concat();
    if ids.iter().any(|&id| id >= SKILL_COUNT) {
        return false;
    }
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != 12 {
        return false;
    }
    level_up_skill_sum(e) == Some(start)
}

/// `onlineLevelFor(startingSum, currentSum)`: the online level, the climb from the start to the top shared out
/// to exactly 45.
pub fn online_level_for(starting_sum: f64, current_sum: f64) -> f64 {
    if !starting_sum.is_finite() || !current_sum.is_finite() {
        return 1.0;
    }
    let room = level_sum_top() - starting_sum;
    if !(room > 0.0) {
        return LEVEL_CAP;
    }
    let climbed = js::min(current_sum - starting_sum, room);
    let level = ((HEAD_START * room + CLIMB_SHARE * climbed) / (PER_LEVEL * room)).floor();
    js::max(1.0, js::min(LEVEL_CAP, level))
}

/// `onlineLevelFraction(startingSum, currentSum)`: how far into its level the character is (1 at the cap).
pub fn online_level_fraction(starting_sum: f64, current_sum: f64) -> f64 {
    let room = level_sum_top() - starting_sum;
    if !(room > 0.0) {
        return 1.0;
    }
    let exact =
        (HEAD_START + (CLIMB_SHARE * js::min(current_sum - starting_sum, room)) / room) / PER_LEVEL;
    if exact >= LEVEL_CAP {
        1.0
    } else {
        exact - exact.floor()
    }
}

fn level_start(level: f64, room: f64) -> f64 {
    js::max(
        0.0,
        (((PER_LEVEL * level - HEAD_START) * room) / CLIMB_SHARE).ceil(),
    )
}

/// `onlineLevelPoints(startingSum, currentSum)`: `(now, max)`, the sum's points into the level and the level's
/// size.
pub fn online_level_points(starting_sum: f64, current_sum: f64) -> (f64, f64) {
    let room = level_sum_top() - starting_sum;
    let level = online_level_for(starting_sum, current_sum);
    if !(room > 0.0) || level >= LEVEL_CAP {
        let max = if room > 0.0 {
            level_start(LEVEL_CAP, room) - level_start(LEVEL_CAP - 1.0, room)
        } else {
            1.0
        };
        return (max, max);
    }
    let climbed = js::max(0.0, js::min(current_sum - starting_sum, room));
    let from = level_start(level, room);
    (climbed - from, level_start(level + 1.0, room) - from)
}

fn counted_rate(e: &Character) -> f64 {
    let (Some(c), Some(skills)) = (&e.career, &e.skills) else {
        return 1.0;
    };
    // `!skills`: a flat 0 (or NaN) is falsy in the JS
    if matches!(skills, Skills::Flat(v) if *v == 0.0 || v.is_nan()) {
        return 1.0;
    }
    let at = |id: usize| (id, master_capped_skill(e, e.skill_or0(id), Some(id)));
    let by_value_desc = |list: &[usize], keep: usize| {
        let mut v: Vec<(usize, f64)> = list.iter().map(|&id| at(id)).collect();
        v.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap_or(std::cmp::Ordering::Equal));
        v.truncate(keep);
        v
    };
    let mut six: Vec<(usize, f64)> = c.primary_skills.iter().map(|&id| at(id)).collect();
    six.extend(by_value_desc(&c.major_skills, 2));
    six.extend(by_value_desc(&c.minor_skills, 1));
    let past = raw_per_point_past();
    let climbing: Vec<&(usize, f64)> = six
        .iter()
        .filter(|(id, v)| {
            *v < SKILL_SOFT_CAP || (*v < 2.0 * SKILL_SOFT_CAP && skill_can_pass_cap(e, *id))
        })
        .collect();
    if climbing.is_empty() {
        return if six.iter().any(|(_, v)| *v >= SKILL_SOFT_CAP) {
            past
        } else {
            1.0
        };
    }
    let total = climbing.iter().fold(0.0, |t, (_, v)| {
        t + if *v < SKILL_SOFT_CAP { 1.0 } else { past }
    });
    total / climbing.len() as f64
}

/// `onlineLevelRawPoints(entity)`: the level's progress in raw skill points, `(now, max)`.
pub fn online_level_raw_points(e: &Character) -> (f64, f64) {
    let (now, max) = online_level_points(
        e.starting_level_up_skill_sum.unwrap_or(0.0),
        held_sum(e).unwrap_or(0.0),
    );
    let rate = counted_rate(e);
    (js::round(now * rate), js::max(1.0, js::round(max * rate)))
}

/// `levelRolls(entity)`: the dice of the next level's health roll, one stream for each character and level.
pub fn level_rolls(e: &Character) -> SeededRolls {
    let id = e.character_id.as_deref().unwrap_or("undefined");
    SeededRolls::new(&format!("lvl:{id}:{}", js_number(e.level_or1() + 1.0)))
}

/// `levelHealthGain(entity)`: the stored maximum health the next level's roll adds.
pub fn level_health_gain(e: &Character) -> f64 {
    let career = e.career.clone().unwrap_or_default();
    hit_points_per_level_up(&career, e.stat(Stat::Endurance), level_rolls(e).next_roll())
}

/// `levelHealthPreview(entity, spread)`: `(level, maxHealth, gain)` the level-up would land at, with the points
/// as placed in `spread` (STAT_KEYS_ORDER).
pub fn level_health_preview(e: &Character, spread: Option<&[f64]>) -> (f64, f64, f64) {
    let level = e.level_or1() + 1.0;
    let raw = raw_max_health(e) + level_health_gain(e);
    let points = spread
        .and_then(|s| s.get(Stat::Endurance as usize).copied())
        .filter(|p| p.is_finite())
        .unwrap_or(0.0);
    let max = max_health_with(e, raw, level, e.stat(Stat::Endurance) + points);
    (level, max, max - max_health(e))
}

/// `levelOwed(entity)`: the sums owe a level, below the cap.
pub fn level_owed(e: &Character) -> bool {
    !at_level_cap(e) && e.level_or1() < earned_level(e)
}

/// A level-up act as the page sends it: the level it asks for and the points spread.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelUpAsk {
    /// `a.to`.
    pub to: Option<f64>,
    /// `a.s`, `None` when it is not a list.
    pub s: Option<Vec<f64>>,
}

/// Why the level-up act refuses (`levelUpRefusal`).
#[derive(Clone, Debug, PartialEq)]
pub enum LevelUpRefusal {
    /// The Oblivion leveling.
    Virtue,
    /// The class breaks the class rules.
    Class,
    /// The skill sums cannot be read.
    Sums,
    /// No level is owed.
    None,
    /// The ask names another level.
    To(f64),
    /// The spread does not fit the pool.
    Spread(SpreadRefusal),
}

impl LevelUpRefusal {
    /// The words the page shows (English).
    pub fn text(&self) -> String {
        match self {
            LevelUpRefusal::Virtue => "This character levels up another way.".into(),
            LevelUpRefusal::Class => {
                "Your class does not follow the class rules, so it cannot level up.".into()
            }
            LevelUpRefusal::Sums => {
                "Your skills cannot be read. Load your character again first.".into()
            }
            LevelUpRefusal::None => "No level is owed yet.".into(),
            LevelUpRefusal::To(next) => format!("Your next level is {}.", js_number(*next)),
            LevelUpRefusal::Spread(r) => r.text(),
        }
    }
}

fn class_lawful(e: &Character) -> bool {
    let hp = e.career.as_ref().and_then(|c| c.hit_points_per_level);
    hp.is_some_and(|hp| hp.is_finite() && hp.trunc() == hp && (HP_MIN..=HP_MAX).contains(&hp))
}

/// `usesVirtueLeveling(entity)`.
pub fn uses_virtue_leveling(e: &Character) -> bool {
    e.leveling_system.as_deref() == Some("virtue")
}

/// `levelUpRefusal(entity, a)`: why the act would refuse, `None` when it would not. Changes nothing.
pub fn level_up_refusal(e: &Character, a: Option<&LevelUpAsk>) -> Option<LevelUpRefusal> {
    if uses_virtue_leveling(e) {
        return Some(LevelUpRefusal::Virtue);
    }
    if !class_lawful(e) {
        return Some(LevelUpRefusal::Class);
    }
    if !sums_finite(e) {
        return Some(LevelUpRefusal::Sums);
    }
    if !level_owed(e) {
        return Some(LevelUpRefusal::None);
    }
    let next = e.level_or1() + 1.0;
    if a.and_then(|a| a.to) != Some(next) {
        return Some(LevelUpRefusal::To(next));
    }
    spread_refusal(
        e.stats.as_ref(),
        a.and_then(|a| a.s.as_deref()),
        ONLINE_BONUS_POOL,
    )
    .map(LevelUpRefusal::Spread)
}

/// The act's answer: whether it took and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct ActAnswer {
    /// The act took.
    pub ok: bool,
    /// What the page shows.
    pub text: String,
}

/// `applyLevelUp` on the classic leveling with a spread already chosen (Oghma's latch is not handled here): one
/// level, the seeded health roll on the stored maximum, the points added. Answers whether a level was taken.
pub fn apply_level_up(e: &mut Character, spread: &[f64], mut rolls: SeededRolls) -> bool {
    if e.ready_to_level_up != Some(true) {
        return false;
    }
    if at_level_cap(e) {
        e.ready_to_level_up = Some(false);
        e.pending_level = None;
        e.pending_bonus_pool = None;
        return false;
    }
    e.level = Some(e.level.unwrap_or(f64::NAN) + 1.0);
    let career = e.career.clone().unwrap_or_default();
    let endurance = e
        .stats
        .as_ref()
        .map_or(f64::NAN, |s| s.arith(Stat::Endurance));
    e.max_health =
        Some(raw_max_health(e) + hit_points_per_level_up(&career, endurance, rolls.next_roll()));
    e.health = Some(js::min(e.health.unwrap_or(f64::NAN), max_health(e)));
    add_spread(e.stats.get_or_insert_with(Default::default), spread);
    refresh_online_layer(e, true);
    e.ready_to_level_up = Some(false);
    e.pending_level = None;
    e.pending_bonus_pool = None;
    if e.online {
        check_for_level_up(e);
    }
    true
}

/// `levelUpAct(entity, a)`: the level-up act, run on the server's yes (and by the judge on its copy).
pub fn level_up_act(e: &mut Character, a: &LevelUpAsk) -> ActAnswer {
    if let Some(why) = level_up_refusal(e, Some(a)) {
        return ActAnswer {
            ok: false,
            text: why.text(),
        };
    }
    e.ready_to_level_up = Some(false);
    e.pending_level = None;
    e.pending_bonus_pool = None;
    e.oghma_level_up = false;
    check_for_level_up(e);
    let rolls = level_rolls(e);
    let spread = a.s.clone().unwrap_or_default();
    apply_level_up(e, &spread, rolls);
    e.current_level_up_skill_sum = held_sum(e);
    ActAnswer {
        ok: true,
        text: format!(
            "You are now level {}.",
            e.level.map_or("undefined".into(), js_number)
        ),
    }
}
