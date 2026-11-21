//! Survival (src/systems/survival): the needs' stages and boons (src/systems/survival/needs.js), the tiers' rules (src/systems/survival/difficulty.js), food,
//! its rot and the waterskin (src/systems/survival/food.js), and the weather's warmth before clothes (src/systems/survival/temperature.js).
//!
//! The per-minute law (`survivalMinute`) is in [`crate::needs`]; felt temperature and the wardrobe in [`crate::felt`].

use crate::js::JsMath;
use std::collections::BTreeMap;
use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::js;

// ---- the tiers' rules ----

/// What a survival tier turns on (src/systems/survival/difficulty.js SURVIVAL_RULES).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurvivalRules {
    pub id: &'static str,
    /// The lowest share of stamina the needs leave.
    pub stamina_floor: f64,
    pub hot_from: f64,
    pub cold_from: f64,
    pub bare_feet: bool,
    pub during_rest: bool,
    pub repaid: bool,
    pub fire_warms: bool,
    /// Starving, exposure, dehydration, lost sleep and the stiff morning lower the attributes.
    pub attributes: bool,
    /// Dehydration, exposure and bare skin wound.
    pub health: bool,
    /// Wet metal armour loses condition.
    pub rust: bool,
    /// Raw or spoiled food risks a disease.
    pub sickness: bool,
    pub rough_recovery: f64,
    pub rough_encounters: f64,
    pub rough_stiff_hours: f64,
    /// The sleep stage a rough night cannot pay below.
    pub rough_sleep_floor: Option<&'static str>,
    pub rest_gate: bool,
    pub blackout: bool,
    pub wasted_meal: bool,
    /// A need met earns its boon.
    pub boons: bool,
}

pub const BOONS_RULES: SurvivalRules = SurvivalRules {
    id: "boons",
    stamina_floor: 1.0,
    hot_from: 51.0,
    cold_from: -31.0,
    bare_feet: false,
    during_rest: false,
    repaid: true,
    fire_warms: true,
    attributes: false,
    health: false,
    rust: false,
    sickness: false,
    rough_recovery: 1.0,
    rough_encounters: 1.0,
    rough_stiff_hours: 0.0,
    rough_sleep_floor: None,
    rest_gate: false,
    blackout: false,
    wasted_meal: false,
    boons: true,
};
pub const CASUAL_RULES: SurvivalRules = SurvivalRules { id: "casual", stamina_floor: 0.5, boons: false, ..BOONS_RULES };
pub const HARD_RULES: SurvivalRules = SurvivalRules {
    id: "hard",
    stamina_floor: 0.0,
    hot_from: 20.0,
    cold_from: -20.0,
    bare_feet: true,
    during_rest: true,
    repaid: false,
    fire_warms: false,
    attributes: true,
    health: true,
    rust: true,
    sickness: true,
    rough_recovery: 0.5,
    rough_encounters: 2.0,
    rough_stiff_hours: 4.0,
    rough_sleep_floor: Some("tired"),
    rest_gate: true,
    blackout: true,
    wasted_meal: true,
    boons: false,
};
/// A tier's rules by name; `None` for Off and anything else.
pub fn rules_for_tier(tier: &str) -> Option<SurvivalRules> {
    match tier {
        "boons" => Some(BOONS_RULES),
        "casual" => Some(CASUAL_RULES),
        "hard" => Some(HARD_RULES),
        _ => None,
    }
}

// ---- the needs ----

pub const PECKISH_AT: f64 = 240.0;
pub const HUNGRY_AT: f64 = 720.0;
pub const STARVING_AT: f64 = 1440.0;
pub const THIRSTY: f64 = 50.0;
pub const PARCHED: f64 = 80.0;
pub const DEHYDRATED: f64 = 100.0;
pub const THIRST_MAX: f64 = 150.0;
pub const SLEEP_TIRED: f64 = 4.0;
pub const SLEEP_DROWSY: f64 = 8.0;
pub const SLEEP_EXHAUSTED: f64 = 12.0;
pub const SLEEP_DEBT_MAX: f64 = 24.0;
pub const WET_DAMP: f64 = 5.0;
pub const WET_WET: f64 = 30.0;
pub const WET_SOAKED: f64 = 100.0;
pub const WET_DRENCHED: f64 = 200.0;
pub const EXPOSURE_AT: f64 = 30.0;
/// Thirst a minute.
pub const THIRST_PER_MINUTE: f64 = 100.0 / 360.0;
/// A hearty meal holds the thirst off this long.
pub const HEARTY_MEAL_MINUTES: f64 = 360.0;
pub const WELL_RESTED_PER_SLEEP_MINUTE: f64 = 1.5;
pub const WELL_RESTED_MAX_MINUTES: f64 = 720.0;
pub const WAKING_DEBT_HOURS: f64 = 2.0;
/// The minutes away past which a load starts the needs afresh.
pub const ALIGN_GRACE_MINUTES: f64 = 1440.0;
const STIFF_PENALTY: f64 = 5.0;
/// The boons, and the four said aloud.
pub const BOON_IDS: [&str; 5] = ["fed", "quenched", "rested", "thriving", "hearth"];
pub const SAID_BOONS: [&str; 4] = ["fed", "quenched", "rested", "thriving"];

/// A boon's attribute gifts.
pub fn boon_mods(id: &str) -> &'static [(&'static str, f64)] {
    match id {
        "fed" => &[("strength", 5.0), ("endurance", 5.0)],
        "quenched" => &[("agility", 5.0), ("speed", 5.0)],
        "rested" => &[("intelligence", 5.0), ("willpower", 5.0)],
        "thriving" => &[("luck", 5.0)],
        _ => &[],
    }
}

/// A note the needs keep: the minute it was said, or a word ("on", a stage).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Note {
    At(f64),
    Said(String),
}

/// A character's survival record, as the save keeps it.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Survival {
    pub last_ate: f64,
    pub thirst: f64,
    pub wet: f64,
    pub sleep_debt: f64,
    pub awake_since: f64,
    pub exposure: f64,
    pub fed: f64,
    pub drunk: f64,
    pub rot_minutes: f64,
    pub rot_days: f64,
    /// The rough night's stiff morning ends; a record from before it lacks it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stiff_until: Option<f64>,
    pub notes: BTreeMap<String, Note>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meal_until: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waking_until: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub well_rested: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boons: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_minute: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_for: Option<f64>,
    /// The felt temperature at the last paid minute.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub felt: Option<f64>,
    /// Fields other laws keep on the record (the stamina loan, the warmth), carried through untouched.
    #[serde(flatten)]
    pub other: serde_json::Map<String, Value>,
}

/// The numbers a record must hold, which a load repairs from a fresh record when any is not a number.
const RECORD_NUMBERS: [&str; 11] = [
    "lastAte",
    "thirst",
    "wet",
    "sleepDebt",
    "awakeSince",
    "exposure",
    "fed",
    "drunk",
    "rotMinutes",
    "rotDays",
    "stiffUntil",
];

/// A saved record read at `now` (src/systems/survival/needs.js `survivalOf`): anything not a record is a fresh one; a record with a number
/// gone bad has every bad number put back as a fresh record holds it.
pub fn survival_of(v: &Value, now: f64) -> Survival {
    let Some(o) = v.as_object() else { return new_survival(now) };
    let mut o = o.clone();
    let fresh = serde_json::to_value(new_survival(now)).unwrap_or_default();
    let good =
        |o: &serde_json::Map<String, Value>, k: &str| o.get(k).and_then(Value::as_f64).is_some_and(f64::is_finite);
    // stiffUntil is not in the JS's check, only in its repair: a record lacking it alone keeps lacking it.
    if !RECORD_NUMBERS[..10].iter().all(|k| good(&o, k)) {
        for k in RECORD_NUMBERS {
            if !good(&o, k) {
                o.insert(k.into(), fresh[k].clone());
            }
        }
    }
    if !o.get("notes").is_some_and(Value::is_object) {
        o.insert("notes".into(), Value::Object(Default::default()));
    }
    serde_json::from_value(Value::Object(o)).unwrap_or_else(|_| new_survival(now))
}

/// A fresh record at `now`.
pub fn new_survival(now: f64) -> Survival {
    Survival { last_ate: now - 10.0, awake_since: now, stiff_until: Some(0.0), ..Survival::default() }
}

pub fn hunger_minutes(s: &Survival, now: f64) -> f64 {
    (now - s.last_ate).js_max(0.0)
}
pub fn hunger_stage(minutes: f64) -> &'static str {
    if minutes >= STARVING_AT {
        "starving"
    } else if minutes >= HUNGRY_AT {
        "hungry"
    } else if minutes >= PECKISH_AT {
        "peckish"
    } else {
        "fed"
    }
}
pub fn starving_days(minutes: f64) -> f64 {
    (minutes / STARVING_AT).trunc().js_max(0.0)
}
pub fn thirst_stage(t: f64) -> &'static str {
    if t >= DEHYDRATED {
        "dehydrated"
    } else if t >= PARCHED {
        "parched"
    } else if t >= THIRSTY {
        "thirsty"
    } else {
        "fine"
    }
}
pub fn sleep_stage(debt: f64) -> &'static str {
    if debt >= SLEEP_EXHAUSTED {
        "exhausted"
    } else if debt >= SLEEP_DROWSY {
        "drowsy"
    } else if debt >= SLEEP_TIRED {
        "tired"
    } else {
        "rested"
    }
}
pub fn wet_stage(w: f64) -> &'static str {
    if w >= WET_DRENCHED {
        "drenched"
    } else if w >= WET_SOAKED {
        "soaked"
    } else if w >= WET_WET {
        "wet"
    } else if w >= WET_DAMP {
        "damp"
    } else {
        "dry"
    }
}
pub fn awake_hours(s: &Survival, now: f64) -> f64 {
    (now - s.awake_since).js_max(0.0) / 60.0
}

pub fn hearty_meal_held(s: &Survival, now: f64) -> bool {
    s.meal_until.is_some_and(|m| m.is_finite() && m > now)
}
pub fn hearty_meal_left(s: &Survival, now: f64) -> f64 {
    match s.meal_until {
        Some(m) if hearty_meal_held(s, now) => m - now,
        _ => 0.0,
    }
}
/// A hearty meal at `at`: no thirst, and none for six hours.
pub fn hearty_meal(s: &mut Survival, at: f64) {
    s.thirst = 0.0;
    let held = s.meal_until.filter(|m| m.is_finite()).unwrap_or(0.0);
    s.meal_until = Some(held.js_max(at + HEARTY_MEAL_MINUTES));
}

/// Do waking salts still hold the sleep's penalties?
pub fn waking_held(s: &Survival, now: f64) -> bool {
    s.waking_until.is_some_and(|w| w.is_finite() && w > now)
}
/// The salts wore off: their two hours of sleep debt land at once. Answers whether they did.
pub fn land_waking_debt(s: &mut Survival, now: f64) -> bool {
    match s.waking_until {
        Some(w) if w.is_finite() && w > 0.0 && now >= w => {
            s.waking_until = Some(0.0);
            s.sleep_debt = SLEEP_DEBT_MAX.js_min(s.sleep_debt + WAKING_DEBT_HOURS);
            true
        }
        _ => false,
    }
}

/// How a character slept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sleeping {
    /// A bed or a camp.
    Bed,
    /// On the ground.
    Rough,
}

fn sleep_floor_at(stage: Option<&str>) -> f64 {
    match stage {
        Some("tired") => SLEEP_TIRED,
        Some("drowsy") => SLEEP_DROWSY,
        Some("exhausted") => SLEEP_EXHAUSTED,
        _ => 0.0,
    }
}

/// `minutes` asleep pay the sleep debt (a rough night slower, and under Hard never below Tired).
pub fn pay_sleep(s: &mut Survival, sleeping: Sleeping, minutes: f64, now: f64, rules: &SurvivalRules) {
    let rough = sleeping == Sleeping::Rough;
    let rate = if rough { 0.5 } else { 1.5 };
    let floor = if rough { sleep_floor_at(rules.rough_sleep_floor) } else { 0.0 };
    let next = s.sleep_debt - rate * minutes / 60.0;
    s.sleep_debt = if s.sleep_debt >= floor { floor.js_max(next) } else { next.js_max(0.0) };
    s.awake_since = now;
    if rules.boons && !rough && minutes > 0.0 {
        s.well_rested =
            Some(WELL_RESTED_MAX_MINUTES.js_min(s.well_rested.unwrap_or(0.0) + WELL_RESTED_PER_SLEEP_MINUTE * minutes));
    }
}

/// The boons a record earns now.
pub fn survival_boons(s: &Survival, now: f64, vampire: bool, hearth: bool) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !vampire {
        if hunger_stage(hunger_minutes(s, now)) == "fed" {
            out.push("fed");
        }
        if thirst_stage(s.thirst) == "fine" {
            out.push("quenched");
        }
        if s.well_rested.is_some_and(|w| w > 0.0) && sleep_stage(s.sleep_debt) == "rested" {
            out.push("rested");
        }
        if out.len() == 3 {
            out.push("thriving");
        }
    }
    if hearth {
        out.push("hearth");
    }
    out
}

/// What else the attribute law reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatModContext {
    /// The felt temperature's distance from comfort, when there is weather to feel.
    pub temp_abs: Option<f64>,
    pub endurance: f64,
    pub vampire: bool,
    pub beast: bool,
}
impl Default for StatModContext {
    fn default() -> Self {
        StatModContext { temp_abs: None, endurance: 50.0, vampire: false, beast: false }
    }
}

const ALL_STATS: [&str; 7] = ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed"];

/// The attribute changes the needs make now (before the sheet's floor).
pub fn survival_stat_mods(
    s: &Survival,
    now: f64,
    c: &StatModContext,
    rules: &SurvivalRules,
) -> BTreeMap<&'static str, f64> {
    let mut mods: BTreeMap<&'static str, f64> = BTreeMap::new();
    let sub = |mods: &mut BTreeMap<&'static str, f64>, keys: &[&'static str], n: f64| {
        if n > 0.0 {
            for k in keys {
                *mods.entry(k).or_insert(0.0) -= n;
            }
        }
    };
    if rules.attributes {
        let starve = if c.vampire || c.beast { 0.0 } else { starving_days(hunger_minutes(s, now)) };
        if starve > 0.0 {
            sub(&mut mods, &ALL_STATS, (starve * 2.0).js_min(20.0));
        }
        if let Some(abs) = c.temp_abs.filter(|&a| a > EXPOSURE_AT) {
            sub(&mut mods, &ALL_STATS, (s.exposure.js_min(abs - EXPOSURE_AT) / 4.0).trunc());
        }
        if !c.vampire && !c.beast && s.thirst >= DEHYDRATED {
            sub(&mut mods, &ALL_STATS, ((s.thirst - 90.0) / 10.0).trunc());
        }
        let sleep = if c.vampire || waking_held(s, now) { "rested" } else { sleep_stage(s.sleep_debt) };
        match sleep {
            "tired" => sub(&mut mods, &ALL_STATS, 2.0),
            "drowsy" => sub(&mut mods, &ALL_STATS, 5.0),
            "exhausted" => sub(&mut mods, &ALL_STATS, 10.0),
            _ => {}
        }
        if s.stiff_until.is_some_and(|t| t.is_finite() && now < t) {
            sub(&mut mods, &["speed", "agility"], STIFF_PENALTY);
        }
    }
    if rules.boons {
        for id in s.boons.iter().flatten() {
            for &(k, n) in boon_mods(id) {
                *mods.entry(k).or_insert(0.0) += n;
            }
        }
    }
    if s.drunk > c.endurance / 2.0 {
        let d = ((s.drunk - c.endurance / 2.0) / 10.0).trunc();
        sub(&mut mods, &["agility", "intelligence", "willpower", "speed"], d);
        *mods.entry("personality").or_insert(0.0) += 5f64.js_min(d + 1.0);
    }
    mods
}

/// The survival law paused from `from` to `to` (survival off, or the character away): the markers move on so no need
/// grew, and what fades on its own fades. Answers whether anything moved.
pub fn pause_survival(s: &mut Survival, from: f64, to: f64) -> bool {
    let span = to.floor() - from.floor();
    if span.is_nan() || span <= 0.0 {
        return false;
    }
    if s.last_ate.is_finite() {
        s.last_ate += span;
    }
    if s.awake_since.is_finite() {
        s.awake_since += span;
    }
    if let Some(m) = s.meal_until.as_mut().filter(|m| m.is_finite()) {
        *m += span;
    }
    s.last_minute = Some(to.floor());
    if s.boons.is_some() || s.well_rested.is_some() {
        s.boons = None;
        s.well_rested = None;
        for id in BOON_IDS {
            s.notes.remove(&format!("boon:{id}"));
        }
    }
    if s.drunk > 0.0 {
        s.drunk = (s.drunk - ((to / 10.0).floor() - (from / 10.0).floor())).js_max(0.0);
    }
    if s.wet > 0.0 {
        s.wet = (s.wet - span).js_max(0.0);
    }
    if s.exposure > 0.0 {
        s.exposure = (s.exposure - 2.0 * span).js_max(0.0);
    }
    let off = s.off_for.unwrap_or(0.0) + span;
    s.off_for = Some(off);
    if off > ALIGN_GRACE_MINUTES {
        align_survival(s, to.floor(), None);
        s.off_for = None;
    }
    true
}

/// The boons already said, kept as notes so a load does not say them again.
pub fn boon_notes(s: &Survival) -> BTreeMap<String, Note> {
    s.boons
        .iter()
        .flatten()
        .filter(|id| SAID_BOONS.contains(&id.as_str()))
        .map(|id| (format!("boon:{id}"), Note::Said("on".into())))
        .collect()
}

/// A loaded record lined up with the clock: one away too long (`last_seen` none, or more than a day back) or ahead of
/// the clock starts afresh. Answers whether it did.
pub fn align_survival(s: &mut Survival, now: f64, last_seen: Option<f64>) -> bool {
    if let Some(m) = s.meal_until.as_mut() {
        if m.is_finite() && *m > now + HEARTY_MEAL_MINUTES {
            *m = now + HEARTY_MEAL_MINUTES;
        }
    }
    let gap = last_seen.map_or(f64::INFINITY, |l| now - l);
    if gap > ALIGN_GRACE_MINUTES || s.last_ate > now || s.awake_since > now {
        let notes = boon_notes(s);
        s.last_ate = now - 10.0;
        s.thirst = 0.0;
        s.wet = 0.0;
        s.sleep_debt = 0.0;
        s.awake_since = now;
        s.exposure = 0.0;
        s.drunk = 0.0;
        s.fed = 0.0;
        s.meal_until = Some(0.0);
        s.last_minute = Some(now);
        s.notes = notes;
        return true;
    }
    false
}

/// The felt temperature's word.
pub fn temperature_word(felt: f64) -> &'static str {
    if felt > 50.0 {
        "scorching"
    } else if felt > 30.0 {
        "hot"
    } else if felt > 10.0 {
        "warm"
    } else if felt >= -10.0 {
        "comfortable"
    } else if felt >= -30.0 {
        "cold"
    } else if felt >= -50.0 {
        "freezing"
    } else {
        "deadly cold"
    }
}
/// The temperature's stage the needs say, or none when comfortable.
pub fn temp_stage(felt: f64) -> Option<&'static str> {
    match temperature_word(felt) {
        "deadly cold" => Some("deadly"),
        "comfortable" => None,
        w => Some(w),
    }
}

/// The notes a load keeps: the boons said, and every stage the record stands at, said already.
pub fn saved_notes(s: &Survival) -> BTreeMap<String, Note> {
    let mut notes = boon_notes(s);
    let stages: [(&str, Option<&'static str>, &str); 5] = [
        ("hunger", s.last_minute.filter(|m| m.is_finite()).map(|at| hunger_stage(hunger_minutes(s, at))), "fed"),
        ("thirst", Some(thirst_stage(s.thirst)), "fine"),
        ("sleep", Some(sleep_stage(s.sleep_debt)), "rested"),
        ("wet", Some(wet_stage(s.wet)), "dry"),
        ("temp", s.felt.filter(|f| f.is_finite()).and_then(temp_stage), ""),
    ];
    for (family, stage, quiet) in stages {
        let Some(stage) = stage.filter(|&st| st != quiet) else { continue };
        notes.insert(family.into(), Note::Said(stage.into()));
        let red = match family {
            "temp" => matches!(stage, "scorching" | "freezing" | "deadly"),
            "wet" => matches!(stage, "soaked" | "drenched"),
            _ => false,
        };
        if red {
            notes.insert(format!("{family}:red"), Note::Said(stage.into()));
        }
    }
    notes
}

// ---- items the rules read ----

/// The fields of a carried item that these rules read and write. The item crate owns the whole item.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CarriedItem {
    pub template_index: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub food_stage: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_texture_archive: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_texture_record: Option<i64>,
    /// A waterskin's water, kg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wagon_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_condition: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_condition: Option<f64>,
}

// ---- food ----

/// The survival items' templates.
pub mod template {
    pub const CAMPING_EQUIPMENT: i64 = 530;
    pub const RATIONS: i64 = 531;
    pub const APPLE: i64 = 532;
    pub const ORANGE: i64 = 533;
    pub const BREAD: i64 = 534;
    pub const RAW_FISH: i64 = 535;
    pub const COOKED_FISH: i64 = 536;
    pub const MEAT: i64 = 537;
    pub const RAW_MEAT: i64 = 538;
    pub const WATERSKIN: i64 = 539;
    pub const SKILLET: i64 = 540;
    pub const CAMPFIRE: i64 = 541;
}
/// The group the survival consumables live in.
pub const SURVIVAL_GROUP: &str = "UselessItems2";

/// A food's nature.
#[derive(Clone, Debug, PartialEq)]
pub struct Food {
    pub name: String,
    /// Minutes of hunger a fresh one meets.
    pub satiety: f64,
    /// The roll it keeps under each day; `None` never rots.
    pub keeps: Option<f64>,
    pub raw: bool,
    /// Thirst it relieves.
    pub thirst: f64,
    /// Its first stage's word.
    pub stale: Option<String>,
    /// What it cooks into.
    pub cooks: Option<i64>,
}

/// Foods other systems add (a profession's dishes), by template; the survival table's own come first.
static MORE_FOOD: RwLock<BTreeMap<i64, Food>> = RwLock::new(BTreeMap::new());

/// Adds foods by template (src/systems/survival/food.js `registerFoods`); a template the survival table has keeps its own.
pub fn register_foods(rows: impl IntoIterator<Item = (i64, Food)>) {
    let mut more = MORE_FOOD.write().unwrap_or_else(|e| e.into_inner());
    for (t, row) in rows {
        if base_food(t).is_none() {
            more.insert(t, row);
        }
    }
}

/// A template's food, if it is one.
pub fn food_of_template(t: i64) -> Option<Food> {
    base_food(t).or_else(|| MORE_FOOD.read().unwrap_or_else(|e| e.into_inner()).get(&t).cloned())
}

fn base_food(t: i64) -> Option<Food> {
    let f = |name: &str, satiety, keeps, raw, thirst, stale: Option<&str>, cooks| Food {
        name: name.into(),
        satiety,
        keeps,
        raw,
        thirst,
        stale: stale.map(Into::into),
        cooks,
    };
    Some(match t {
        template::RATIONS => f("Rations", 240.0, None, false, 0.0, None, None),
        template::APPLE => f("Apple", 60.0, Some(90.0), false, 10.0, Some("Soft"), None),
        template::ORANGE => f("Orange", 60.0, Some(90.0), false, 10.0, Some("Soft"), None),
        template::BREAD => f("Bread", 180.0, Some(95.0), false, 0.0, Some("Stale"), None),
        template::RAW_FISH => f("Raw Fish", 90.0, Some(50.0), true, 0.0, Some("Smelly"), Some(template::COOKED_FISH)),
        template::COOKED_FISH => f("Cooked Fish", 200.0, Some(80.0), false, 0.0, Some("Smelly"), None),
        template::MEAT => f("Meat", 240.0, Some(90.0), false, 0.0, Some("Smelly"), None),
        template::RAW_MEAT => f("Raw Meat", 100.0, Some(60.0), true, 0.0, Some("Smelly"), Some(template::MEAT)),
        _ => return None,
    })
}

/// Food's stages of rot.
pub const FOOD_STAGE_PUTRID: f64 = 4.0;
pub const FOOD_STAGE_MOULDY: f64 = 2.0;
pub const STAGE_WORDS: [&str; 5] = ["", "Stale", "Mouldy", "Rotten", "Putrid"];
/// A meal eaten this far past hungry counts from here.
pub const FULL_AHEAD_MINUTES: f64 = 240.0;
pub const WATERSKIN_CAPACITY_KG: f64 = 2.0;
pub const DRINK_KG: f64 = 0.1;
pub const DRINK_RELIEF: f64 = 40.0;
/// The rot's day, in game minutes.
pub const ROT_DAY_MINUTES: f64 = 720.0;
/// The pictures a rotten food has (`<template>_<0 mouldy, 1 rotten>-0`).
pub const VENDOR_ICON_FILES: [&str; 16] = [
    "532_0-0", "532_1-0", "533_0-0", "533_1-0", "534_0-0", "534_1-0", "535_0-0", "535_1-0", "536_0-0", "536_1-0",
    "537_0-0", "537_1-0", "538_0-0", "538_1-0", "538_2-0", "539_0-0",
];

pub fn food_of(item: &CarriedItem) -> Option<Food> {
    food_of_template(item.template_index)
}
pub fn is_food(item: &CarriedItem) -> bool {
    food_of(item).is_some() && item.group.as_deref().is_none_or(|g| g == SURVIVAL_GROUP)
}
pub fn food_stage(item: &CarriedItem) -> f64 {
    item.food_stage.unwrap_or(0.0).clamp(0.0, FOOD_STAGE_PUTRID)
}
pub fn food_name(item: &CarriedItem) -> String {
    let Some(f) = food_of(item) else { return item.name.clone().unwrap_or_default() };
    let s = food_stage(item);
    if s == 0.0 {
        return f.name;
    }
    // A stage that is not whole reads no word, as the JS's `undefined`.
    let word = if s == 1.0 {
        f.stale.as_deref().unwrap_or("Stale")
    } else if s.trunc() == s {
        STAGE_WORDS[s as usize]
    } else {
        "undefined"
    };
    format!("{word} {}", f.name)
}
/// The minutes of hunger an item meets: less the more it rotted.
pub fn food_satiety(item: &CarriedItem) -> f64 {
    (food_of(item).map_or(0.0, |f| f.satiety) / (food_stage(item) + 1.0)).trunc()
}
/// Names a food by its stage and pictures a mouldy or rotten one.
pub fn dress_food(item: &mut CarriedItem) {
    if !is_food(item) {
        return;
    }
    item.name = Some(food_name(item));
    let s = food_stage(item);
    let rec = if s == FOOD_STAGE_MOULDY { 0 } else { 1 };
    if s >= FOOD_STAGE_MOULDY && VENDOR_ICON_FILES.contains(&format!("{}_{rec}-0", item.template_index).as_str()) {
        item.world_texture_archive = Some(item.template_index);
        item.world_texture_record = Some(rec);
    } else {
        item.world_texture_archive = None;
        item.world_texture_record = None;
    }
}
/// One stage more rotten (worth nothing now). Answers whether it turned.
pub fn rot_once(item: &mut CarriedItem) -> bool {
    if food_of(item).and_then(|f| f.keeps).is_none() {
        return false;
    }
    let s = food_stage(item);
    if s >= FOOD_STAGE_PUTRID {
        return false;
    }
    item.food_stage = Some(s + 1.0);
    item.value = Some(0.0);
    dress_food(item);
    true
}
/// A day's rot roll (`roll01` in 0..1) for food kept `days_kept` days.
pub fn rot_roll(item: &mut CarriedItem, days_kept: f64, roll01: f64) -> bool {
    let Some(keeps) = food_of(item).and_then(|f| f.keeps) else { return false };
    let roll = 1.0 + (roll01 * 100.0).floor() + (days_kept / 2.0).trunc();
    roll > keeps && rot_once(item)
}
/// How fast food rots at a natural temperature: frozen keeps.
pub fn rot_weight(natural: f64) -> f64 {
    if natural <= -30.0 {
        0.0
    } else if natural > 50.0 {
        3.0
    } else if natural > 20.0 {
        2.0
    } else {
        1.0
    }
}

/// A meal's risk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sick {
    Mild,
    Foul,
}
/// What eating an item does.
#[derive(Clone, Debug, PartialEq)]
pub enum Eat {
    Refused(&'static str),
    Ate { last_ate: f64, satiety: f64, thirst_relief: f64, sick: Option<Sick> },
}
/// Eating an item at `now` (the luck roll `roll01` in 0..1, read only when the food can sicken).
pub fn eat_law(
    item: &CarriedItem,
    last_ate: Option<f64>,
    now: f64,
    luck: f64,
    roll01: f64,
    rules: &SurvivalRules,
) -> Eat {
    let Some(f) = food_of(item) else { return Eat::Refused("not food") };
    let stage = food_stage(item);
    if stage >= FOOD_STAGE_PUTRID {
        return Eat::Refused("putrid");
    }
    let satiety = food_satiety(item);
    let hunger = now - last_ate.unwrap_or(now);
    if hunger < satiety {
        return Eat::Refused("not hungry");
    }
    let mut base = last_ate.unwrap_or(now);
    if hunger > satiety + FULL_AHEAD_MINUTES {
        base = now - FULL_AHEAD_MINUTES;
    }
    let mut sick = None;
    if (f.raw || stage > 0.0) && rules.sickness {
        let lucky = (roll01 * 100.0).floor() < luck;
        if !lucky {
            sick = Some(if stage >= FOOD_STAGE_MOULDY { Sick::Foul } else { Sick::Mild });
        }
    }
    Eat::Ate { last_ate: now.js_min(base + satiety), satiety, thirst_relief: f.thirst, sick }
}
/// The diseases a mild and a foul meal may give (the disease table's ids).
pub const MILD_MEAL_DISEASES: [i64; 1] = [3];
pub const FOUL_MEAL_DISEASES: [i64; 3] = [3, 6, 2];

// ---- the waterskin ----

pub fn is_waterskin(item: &CarriedItem) -> bool {
    item.template_index == template::WATERSKIN
}
pub fn water_in(item: &CarriedItem) -> f64 {
    item.water.unwrap_or(0.0).clamp(0.0, WATERSKIN_CAPACITY_KG)
}
pub fn waterskin_name(item: &CarriedItem) -> &'static str {
    if water_in(item) < DRINK_KG {
        "Empty Waterskin"
    } else {
        "Waterskin"
    }
}
/// The first waterskin with a drink in it.
pub fn find_drink(items: &[CarriedItem]) -> Option<usize> {
    items.iter().position(|i| is_waterskin(i) && water_in(i) >= DRINK_KG)
}
/// A drink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drink {
    Empty,
    Drank { left: f64, empty: bool, low: bool },
}
pub fn drink_from(skin: &mut CarriedItem) -> Drink {
    let w = water_in(skin);
    if w < DRINK_KG {
        return Drink::Empty;
    }
    let left = (js::round((w - DRINK_KG) * 100.0) / 100.0).js_max(0.0);
    skin.water = Some(left);
    Drink::Drank { left, empty: left < DRINK_KG, low: left < 0.3 }
}
/// What a refill poured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Refill {
    pub poured: f64,
    pub filled: usize,
    pub skins: usize,
}
/// Fills the waterskins in order with up to `kg` of water (`f64::INFINITY` for a well).
pub fn refill_skins(items: &mut [CarriedItem], kg: f64) -> Refill {
    let (mut poured, mut filled) = (0.0, 0);
    for i in items.iter_mut() {
        if !is_waterskin(i) {
            continue;
        }
        let room = WATERSKIN_CAPACITY_KG - water_in(i);
        if room <= 0.0 {
            continue;
        }
        let give = room.js_min(kg - poured);
        if give <= 0.0 {
            break;
        }
        i.water = Some(js::round((water_in(i) + give) * 100.0) / 100.0);
        poured += give;
        filled += 1;
    }
    Refill { poured, filled, skins: items.iter().filter(|i| is_waterskin(i)).count() }
}

// ---- the weather's warmth ----

/// A climate's warmth.
pub fn climate_temp(climate: i64) -> f64 {
    match climate {
        224 => 40.0,
        225 => 50.0,
        226 => -40.0,
        227 => 20.0,
        228 => 10.0,
        229 => 30.0,
        230 => -30.0,
        231 => -10.0,
        232 => -20.0,
        _ => 0.0,
    }
}
/// A month's warmth, from Morning Star.
pub const MONTH_TEMP: [f64; 12] = [-20.0, -15.0, -5.0, 0.0, 5.0, 10.0, 20.0, 15.0, 0.0, -5.0, -10.0, -15.0];
/// The night's chill a climate multiplies.
pub fn night_mult(climate: i64) -> f64 {
    match climate {
        224 => 3.0,
        225 => 4.0,
        226 => 2.0,
        _ => 1.0,
    }
}
/// The sky's warmth.
pub fn weather_temp(weather: &str) -> f64 {
    match weather {
        "overcast" => -8.0,
        "fog" => -5.0,
        "rain" => -10.0,
        "thunder" => -15.0,
        "snow" => -10.0,
        "sandstorm" => 5.0,
        "ashfall" => -5.0,
        _ => 0.0,
    }
}
/// The hour's warmth (noon when the hour is unknown).
pub fn hour_temperature(hour: Option<f64>, climate: i64) -> f64 {
    let h = ((hour.unwrap_or(12.0).floor() % 24.0) + 24.0) % 24.0;
    let m = night_mult(climate);
    if (8.0..=15.0).contains(&h) {
        0.0
    } else if (16.0..=19.0).contains(&h) || (4.0..=7.0).contains(&h) {
        -10.0 * m
    } else {
        -20.0 * m
    }
}

/// Where and when the warmth is read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WarmthAt {
    pub climate: i64,
    /// The month (0 = Morning Star).
    pub month: f64,
    pub hour: Option<f64>,
    pub weather: String,
    pub inside_building: bool,
    pub inside_dungeon: bool,
}
fn month_temp(month: f64) -> f64 {
    let i = ((month % 12.0) + 12.0) % 12.0;
    if js::is_integer(i) {
        MONTH_TEMP[i as usize]
    } else {
        0.0
    }
}
/// The weather's warmth before clothes: the climate, the season, the hour and the sky; a roof softens the street's to
/// its own size, and underground only the climate and the season count.
pub fn natural_temperature(e: &WarmthAt) -> f64 {
    let climate = climate_temp(e.climate);
    let season = month_temp(e.month);
    if e.inside_building {
        let roofed = ((climate + season) / 2.0).trunc();
        let street = climate + season + hour_temperature(e.hour, e.climate) + weather_temp(&e.weather);
        let v = (-roofed.abs()).js_max(roofed.abs().js_min(street));
        return if v == 0.0 { 0.0 } else { v };
    }
    let day = if e.inside_dungeon { 0.0 } else { hour_temperature(e.hour, e.climate) };
    let sky = if e.inside_dungeon { 0.0 } else { weather_temp(&e.weather) };
    climate + season + day + sky
}
/// The warmth's parts, as the temperature window lists them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WarmthParts {
    pub climate: f64,
    pub season: f64,
    pub hour: f64,
    pub weather: f64,
    pub roof: f64,
    pub natural: f64,
}
pub fn natural_parts(e: &WarmthAt) -> WarmthParts {
    let climate = climate_temp(e.climate);
    let season = month_temp(e.month);
    let day = hour_temperature(e.hour, e.climate);
    let sky = weather_temp(&e.weather);
    let natural = natural_temperature(e);
    if natural == climate + season + day + sky {
        WarmthParts { climate, season, hour: day, weather: sky, roof: 0.0, natural }
    } else {
        WarmthParts { climate, season, hour: 0.0, weather: 0.0, roof: natural - climate - season, natural }
    }
}

/// A JSON value's number as `Number()` reads the few shapes the rules meet (tests and the wire).
pub fn number_of(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::String(s) if s.trim().is_empty() => 0.0,
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}
