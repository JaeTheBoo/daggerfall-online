//! Levels: the cap (src/systems/levelCap.js), the online health floor (src/systems/levelEven.js), the online climb shared out to 45
//! (src/systems/levelClimb.js) and the level-up act's rule (src/systems/levelUpAct.js), which the page runs before it asks and again on
//! the server's yes, and the server's judge runs on its own copy.
//!
//! Full paths of the JS this module ports: `src/systems/levelCap.js`, `src/systems/levelClimb.js`,
//! `src/systems/levelEven.js`.

use crate::advance::{check_for_level_up, earned_level};
use crate::character::{Career, Character, Skills, Stat};
use crate::derived::{hit_points_modifier, hit_points_per_level_up};
use crate::js;
use crate::jsval::JsNum;
use crate::master::{master_capped_skill_key, skill_can_pass_cap_key};
use crate::rolls::SeededRolls;
use crate::skills::{level_up_skill_sum, SKILL_COUNT};
use crate::softcap::{effective_skill_max, SKILL_SOFT_CAP};
use crate::spread::{add_spread, spread_refusal, SpreadRefusal};
use crate::vitals::{max_health, max_health_with, refresh_online_layer, stored_max_health};

/// `LEVEL_CAP`: the highest level a character reaches.
pub const LEVEL_CAP: f64 = 45.0;
/// `ONLINE_BONUS_POOL`: every online level's attribute points.
pub const ONLINE_BONUS_POOL: f64 = 5.0;
/// `HP_MIN` (src/systems/customClass.js): the least health a level a lawful class has.
pub const HP_MIN: f64 = 4.0;
/// `HP_MAX` (src/systems/customClass.js).
pub const HP_MAX: f64 = 30.0;
/// The level formula's head start (`28`) and points a level (`15`).
const HEAD_START: f64 = 28.0;
const PER_LEVEL: f64 = 15.0;
/// `ONLINE_LEVEL_CAP * PER_LEVEL - HEAD_START`.
const CLIMB_SHARE: f64 = LEVEL_CAP * PER_LEVEL - HEAD_START;
/// `ROLLED_START_AVERAGE`.
pub const ROLLED_START_AVERAGE: f64 = 154.0;
/// src/systems/chargen.js `PRIMARY_SKILL_MIN`, `MAJOR_SKILL_MIN`, `MINOR_SKILL_MIN`, `BONUS_POOL_PER_SKILL_GROUP`.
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
    if !e.ready_to_level_up.truthy() || e.oghma_level_up || !at_level_cap(e) {
        return false;
    }
    let_go(e);
    true
}

/// `averageLevelHp(h, endurance)`: the class's average level health roll, before the floor of 1.
pub fn average_level_hp(h: f64, endurance: f64) -> f64 {
    ((h / 2.0).trunc() + h) / 2.0 + hit_points_modifier(endurance)
}

/// `evenHpFloor(entity, endurance)`: the online floor on the maximum health of the class at its level; 0 with no
/// class or level.
pub fn even_hp_floor(career: Option<&Career>, level: &JsNum, endurance: f64) -> f64 {
    let h = career.map_or(f64::NAN, |c| c.hit_points_per_level.num());
    let level = level.num();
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
    js::max(0.0, even_hp_floor(e.career.as_ref(), &e.level, endurance) - stored)
}

/// `skillsWhole(skills)`: 35 finite numbers.
pub fn skills_whole(e: &Character) -> bool {
    e.skill_list().is_some_and(|l| l.len() == SKILL_COUNT && l.iter().all(|v| v.number().is_some_and(f64::is_finite)))
}

fn live_sum(e: &Character) -> f64 {
    if !e.has_career() || !skills_whole(e) {
        return f64::NAN;
    }
    level_up_skill_sum(e).unwrap_or(f64::NAN)
}

/// `heldSum(entity)`: the sum the character holds (never below its live sum); the stored value as it stands
/// where the live sum cannot be read.
pub fn held_sum(e: &Character) -> JsNum {
    let held = &e.current_level_up_skill_sum;
    let sum = live_sum(e);
    if !sum.is_finite() {
        return held.clone();
    }
    if held.num() >= sum {
        held.clone()
    } else {
        JsNum::Num(sum)
    }
}

/// `sumsFinite(entity)`: both stored sums and the live one are finite numbers.
pub fn sums_finite(e: &Character) -> bool {
    let finite = |v: &JsNum| v.number().is_some_and(f64::is_finite);
    finite(&e.starting_level_up_skill_sum) && finite(&e.current_level_up_skill_sum) && live_sum(e).is_finite()
}

/// `birthSkillOk(save, { legacy })`: a new character's skills as chargen could have made them.
pub fn birth_skill_ok(e: &Character, legacy: bool) -> bool {
    let max = if legacy { legacy_start_max() } else { rolled_start_max() };
    let Some(start) = e.starting_level_up_skill_sum.number() else {
        return false;
    };
    if !(start.trunc() == start && start.is_finite() && start >= rolled_start_min() && start <= max) {
        return false;
    }
    if !e.current_level_up_skill_sum.is(start) || e.skill_list().is_none_or(|l| l.len() != SKILL_COUNT) {
        return false;
    }
    let Some(c) = e.career.as_ref().filter(|_| e.has_career()) else {
        return false;
    };
    let (Some(p), Some(m), Some(n)) = (&c.primary_skills, &c.major_skills, &c.minor_skills) else {
        return false;
    };
    if p.len() != 3 || m.len() != 3 || n.len() != 6 {
        return false;
    }
    let mut ids = Vec::new();
    for v in p.iter().chain(m).chain(n) {
        match v.number() {
            Some(id) if id.trunc() == id && (0.0..SKILL_COUNT as f64).contains(&id) => ids.push(id as usize),
            _ => return false,
        }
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
    let exact = (HEAD_START + (CLIMB_SHARE * js::min(current_sum - starting_sum, room)) / room) / PER_LEVEL;
    if exact >= LEVEL_CAP {
        1.0
    } else {
        exact - exact.floor()
    }
}

fn level_start(level: f64, room: f64) -> f64 {
    js::max(0.0, (((PER_LEVEL * level - HEAD_START) * room) / CLIMB_SHARE).ceil())
}

/// `onlineLevelPoints(startingSum, currentSum)`: `(now, max)`, the sum's points into the level and the level's
/// size.
pub fn online_level_points(starting_sum: f64, current_sum: f64) -> (f64, f64) {
    points_at(starting_sum, current_sum, online_level_for(starting_sum, current_sum))
}

/// `onlineLevelPoints` on the sums as a save holds them: the level reads them by `Number.isFinite` (only numbers
/// count), the arithmetic by `Number()`.
fn online_level_points_js(starting_sum: &JsNum, current_sum: &JsNum) -> (f64, f64) {
    let strict = |v: &JsNum| v.number().unwrap_or(f64::NAN);
    points_at(starting_sum.num(), current_sum.num(), online_level_for(strict(starting_sum), strict(current_sum)))
}

fn points_at(starting_sum: f64, current_sum: f64, level: f64) -> (f64, f64) {
    let room = level_sum_top() - starting_sum;
    if !(room > 0.0) || level >= LEVEL_CAP {
        let max = if room > 0.0 { level_start(LEVEL_CAP, room) - level_start(LEVEL_CAP - 1.0, room) } else { 1.0 };
        return (max, max);
    }
    let climbed = js::max(0.0, js::min(current_sum - starting_sum, room));
    let from = level_start(level, room);
    (climbed - from, level_start(level + 1.0, room) - from)
}

fn counted_rate(e: &Character) -> f64 {
    let truthy_skills = match &e.skills {
        Some(Skills::List(_) | Skills::Map(_)) => true,
        Some(Skills::Flat(v)) => v.truthy(),
        None => false,
    };
    let Some(c) = e.career.as_ref().filter(|_| e.has_career() && truthy_skills) else {
        return 1.0;
    };
    let at = |id: &JsNum| {
        let v = master_capped_skill_key(e, e.skill_at(id).or(0.0), Some(id));
        (id.clone(), v)
    };
    let by_value_desc = |list: &[JsNum], keep: usize| {
        let mut v: Vec<(JsNum, f64)> = list.iter().map(at).collect();
        dfo_js::sort_by(&mut v, |x, y| y.1 - x.1);
        v.truncate(keep);
        v
    };
    let mut six: Vec<(JsNum, f64)> = Career::group(&c.primary_skills).iter().map(at).collect();
    six.extend(by_value_desc(Career::group(&c.major_skills), 2));
    six.extend(by_value_desc(Career::group(&c.minor_skills), 1));
    let past = raw_per_point_past();
    let climbing: Vec<&(JsNum, f64)> = six
        .iter()
        .filter(|(id, v)| *v < SKILL_SOFT_CAP || (*v < 2.0 * SKILL_SOFT_CAP && skill_can_pass_cap_key(e, id)))
        .collect();
    if climbing.is_empty() {
        return if six.iter().any(|(_, v)| *v >= SKILL_SOFT_CAP) { past } else { 1.0 };
    }
    let total = climbing.iter().fold(0.0, |t, (_, v)| t + if *v < SKILL_SOFT_CAP { 1.0 } else { past });
    total / climbing.len() as f64
}

/// `onlineLevelRawPoints(entity)`: the level's progress in raw skill points, `(now, max)`.
pub fn online_level_raw_points(e: &Character) -> (f64, f64) {
    let or0 = |v: JsNum| if v.nullish() { JsNum::Num(0.0) } else { v };
    let (now, max) = online_level_points_js(&or0(e.starting_level_up_skill_sum.clone()), &or0(held_sum(e)));
    let rate = counted_rate(e);
    (js::round(now * rate), js::max(1.0, js::round(max * rate)))
}

/// `levelRolls(entity)`: the dice of the next level's health roll, one stream for each character and level.
pub fn level_rolls(e: &Character) -> SeededRolls {
    let id = e.character_id.to_js_string();
    SeededRolls::new(&format!("lvl:{id}:{}", js::number_to_string(e.level_or1() + 1.0)))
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
    let raw = stored_max_health(e) + level_health_gain(e);
    let points = spread.and_then(|s| s.get(Stat::Endurance as usize).copied()).filter(|p| p.is_finite()).unwrap_or(0.0);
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
            LevelUpRefusal::Class => "Your class does not follow the class rules, so it cannot level up.".into(),
            LevelUpRefusal::Sums => "Your skills cannot be read. Load your character again first.".into(),
            LevelUpRefusal::None => "No level is owed yet.".into(),
            LevelUpRefusal::To(next) => {
                format!("Your next level is {}.", JsNum::Num(*next).number_arg())
            }
            LevelUpRefusal::Spread(r) => r.text(),
        }
    }
}

fn class_lawful(e: &Character) -> bool {
    let hp = e.career.as_ref().and_then(|c| c.hit_points_per_level.number());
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
    spread_refusal(e.stats.as_ref(), a.and_then(|a| a.s.as_deref()), ONLINE_BONUS_POOL).map(LevelUpRefusal::Spread)
}

/// The act's answer: whether it took and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct ActAnswer {
    /// The act took.
    pub ok: bool,
    /// What the page shows.
    pub text: String,
}

/// `letGoLatches(entity)`: the owed level, its pool and the book's latch let go.
fn let_go(e: &mut Character) {
    e.ready_to_level_up = JsNum::Bool(false);
    e.pending_level = JsNum::Null;
    e.pending_bonus_pool = JsNum::Null;
}

/// `applyLevelUp(entity, (stats) => addSpread(stats, spread), rolls)`: the owed level taken, with a spread already
/// chosen. On the Oghma Infinium's latch the spread is the book's and no level is taken; otherwise one level, the
/// seeded health roll on the stored maximum, the points added. Answers whether anything was applied.
pub fn apply_level_up(e: &mut Character, spread: &[f64], mut rolls: SeededRolls) -> bool {
    if !e.ready_to_level_up.truthy() {
        return false;
    }
    if e.oghma_level_up {
        add_spread(e.stats.get_or_insert_with(Default::default), spread);
        refresh_online_layer(e, true);
        let_go(e);
        e.oghma_level_up = false;
        return true;
    }
    if at_level_cap(e) {
        let_go(e);
        return false;
    }
    e.level = JsNum::Num(e.level.num() + 1.0);
    let career = e.career.clone().unwrap_or_default();
    let endurance = e.stats.as_ref().map_or(f64::NAN, |s| s.arith(Stat::Endurance));
    // `rawMaxHealth ?? maxHealth`: a null stored maximum reads the live one
    let stored = match &e.max_health {
        JsNum::Null => max_health(e),
        _ => stored_raw(e),
    };
    e.max_health = JsNum::Num(stored + hit_points_per_level_up(&career, endurance, rolls.next_roll()));
    e.health = JsNum::Num(js::min(e.health.num(), max_health(e)));
    add_spread(e.stats.get_or_insert_with(Default::default), spread);
    refresh_online_layer(e, true);
    let_go(e);
    if e.online {
        check_for_level_up(e);
    }
    true
}

/// oblivionLeveling.js `commitVirtueLevelUp(entity, deltas, purse, s, rolls)`: the virtue lane's level, taken with the
/// purse spent. Daggerfall's health roll first, on the endurance the character came in with, onto the raw maximum;
/// then the points, the level, the online layer over it (health as it stands) and the latches let go. The level
/// bar's rollover (`rollOverLevelProgress`) is the save's (`levelProgress`, `levelRollUp`) and its caller's.
/// Answers whether the level was taken.
pub fn commit_virtue_level_up(e: &mut Character, deltas: &[f64; 8], purse: f64, mut rolls: SeededRolls) -> bool {
    if !e.ready_to_level_up.truthy() {
        return false;
    }
    // LEVEL-45: a level latched before the cap is no level at the cap
    if at_level_cap(e) {
        e.ready_to_level_up = JsNum::Bool(false);
        e.pending_level = JsNum::Null;
        return false;
    }
    if purse != 0.0 {
        return false;
    }
    let career = e.career.clone().unwrap_or_default();
    let endurance = e.stats.as_ref().map_or(f64::NAN, |s| s.arith(Stat::Endurance));
    // `rawMaxHealth ?? maxHealth`
    let stored = match &e.max_health {
        JsNum::Null => max_health(e),
        _ => stored_raw(e),
    };
    e.max_health = JsNum::Num(stored + hit_points_per_level_up(&career, endurance, rolls.next_roll()));
    e.health = JsNum::Num(js::min(e.health.num(), max_health(e)));
    let stats = e.stats.get_or_insert_with(Default::default);
    for (k, st) in Stat::ALL.iter().enumerate() {
        if deltas[k] > 0.0 {
            stats.set(*st, stats.or0(*st) + deltas[k]);
        }
    }
    e.level = JsNum::Num(e.level.num() + 1.0);
    refresh_online_layer(e, true);
    e.ready_to_level_up = JsNum::Bool(false);
    e.pending_level = JsNum::Null;
    true
}

/// oblivionLeveling.js `rollOverLevelProgress(entity)` on the save's fields.
pub fn roll_over_level_progress(save: &mut serde_json::Value) {
    let roll_up = save["levelRollUp"].as_f64().unwrap_or(0.0);
    // oblivionLeveling.js LEVELUP_TOTAL
    let total = 100.0;
    let (p, r) = if roll_up >= total { (total, roll_up - total) } else { (roll_up, 0.0) };
    save["levelProgress"] = serde_json::json!(p);
    save["levelRollUp"] = serde_json::json!(r);
}

/// The stored maximum as the live getter keeps it: 0 when the save held none.
fn stored_raw(e: &Character) -> f64 {
    crate::vitals::raw_max_health(e)
}

/// `levelUpAct(entity, a)`: the level-up act, run on the server's yes (and by the judge on its copy).
pub fn level_up_act(e: &mut Character, a: &LevelUpAsk) -> ActAnswer {
    if let Some(why) = level_up_refusal(e, Some(a)) {
        return ActAnswer { ok: false, text: why.text() };
    }
    let_go(e);
    e.oghma_level_up = false;
    check_for_level_up(e);
    let rolls = level_rolls(e);
    let spread = a.s.clone().unwrap_or_default();
    apply_level_up(e, &spread, rolls);
    e.current_level_up_skill_sum = held_sum(e);
    ActAnswer { ok: true, text: format!("You are now level {}.", e.level.number_arg()) }
}
