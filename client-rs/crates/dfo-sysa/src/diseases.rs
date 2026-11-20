//! `src/systems/diseases.js`: DFU's DiseaseEffect and FormulaHelper.OnMonsterHit / InflictDisease / FatigueDamage. A
//! disease is a permanent `activeEffects` entry ticking once per classic day: one damage roll a day, the row's columns
//! as multipliers on the stats (a negative statMod) and on health, fatigue (raw units) and magicka.
//! CLIENT-DECIDES: the infection and the daily damage are rolled on the page.

use serde_json::{Map, Value};

use crate::js::truthy;

/// `MagicAndEffectsEnums.Diseases`.
pub const WITCHES_POX: i64 = 0;
pub const PLAGUE: i64 = 1;
pub const YELLOW_FEVER: i64 = 2;
pub const STOMACH_ROT: i64 = 3;
pub const CONSUMPTION: i64 = 4;
pub const BRAIN_FEVER: i64 = 5;
pub const SWAMP_ROT: i64 = 6;
pub const CHOLERA: i64 = 8;
pub const LEPROSY: i64 = 9;
pub const RED_DEATH: i64 = 11;
pub const TYPHOID_FEVER: i64 = 13;
pub const DEMENTIA: i64 = 14;

pub const PERMANENT_DISEASE_VALUE: f64 = 255.0;
pub const COMPLETED_DISEASE_VALUE: f64 = 254.0;

/// One DiseaseData row: eight stat multipliers, HEA/FAT/SPL, the daily roll's span and the days of symptoms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DiseaseData {
    pub stats: [f64; 8],
    pub hea: f64,
    pub fat: f64,
    pub spl: f64,
    pub min_damage: f64,
    pub max_damage: f64,
    pub days_min: f64,
    pub days_max: f64,
}

#[allow(clippy::too_many_arguments)]
const fn r(s: [f64; 8], hea: f64, fat: f64, spl: f64, min: f64, max: f64, dmin: f64, dmax: f64) -> DiseaseData {
    DiseaseData { stats: s, hea, fat, spl, min_damage: min, max_damage: max, days_min: dmin, days_max: dmax }
}

/// The stats in DiseaseData's column order.
pub const STAT_COLUMNS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `DISEASE_DATA`, byte for byte from DiseaseEffect.cs.
pub const DISEASE_DATA: [DiseaseData; 17] = [
    r([1., 0., 0., 0., 1., 0., 0., 0.], 1., 0., 0., 2., 10., 255., 255.),
    r([1., 0., 1., 1., 1., 1., 1., 1.], 1., 1., 1., 3., 30., 255., 255.),
    r([0., 0., 1., 0., 1., 0., 0., 0.], 1., 0., 0., 5., 10., 255., 255.),
    r([0., 0., 0., 0., 0., 0., 0., 0.], 1., 0., 0., 1., 5., 255., 255.),
    r([1., 0., 1., 1., 0., 0., 0., 0.], 0., 0., 0., 2., 10., 255., 255.),
    r([0., 0., 1., 0., 0., 1., 0., 0.], 1., 0., 0., 1., 5., 255., 255.),
    r([1., 0., 1., 1., 0., 0., 0., 0.], 0., 0., 0., 2., 10., 255., 255.),
    r([1., 0., 0., 1., 0., 0., 1., 0.], 0., 0., 0., 5., 10., 3., 18.),
    r([1., 1., 1., 1., 1., 1., 1., 1.], 1., 1., 1., 5., 30., 255., 255.),
    r([1., 1., 1., 1., 1., 1., 1., 1.], 1., 1., 0., 5., 30., 255., 255.),
    r([1., 0., 0., 0., 1., 0., 0., 0.], 1., 0., 0., 2., 4., 255., 255.),
    r([0., 0., 0., 0., 1., 1., 0., 0.], 0., 1., 0., 2., 10., 255., 255.),
    r([0., 0., 1., 0., 0., 1., 0., 0.], 1., 0., 0., 5., 10., 3., 18.),
    r([0., 1., 0., 0., 1., 0., 0., 0.], 1., 0., 0., 2., 10., 255., 255.),
    r([0., 1., 1., 0., 0., 1., 0., 0.], 0., 0., 0., 2., 10., 255., 255.),
    r([0., 1., 0., 0., 0., 0., 0., 0.], 0., 0., 1., 5., 10., 255., 255.),
    r([0., 1., 0., 0., 0., 0., 0., 0.], 0., 0., 1., 2., 4., 3., 18.),
];

/// `isDiseasePermanent(data)`.
pub fn is_disease_permanent(d: &DiseaseData) -> bool {
    d.days_min == PERMANENT_DISEASE_VALUE
}

/// `contractedMessageRecord(diseaseType)`: TEXT.RSC 100 + the type.
pub fn contracted_message_record(t: f64) -> f64 {
    100.0 + t
}

/// `DISEASE_NAMES`.
pub const DISEASE_NAMES: [&str; 17] = [
    "Witches' Pox",
    "Plague",
    "Yellow Fever",
    "Stomach Rot",
    "Consumption",
    "Brain Fever",
    "Swamp Rot",
    "Caliron's Curse",
    "Cholera",
    "Leprosy",
    "Wound Rot",
    "Red Death",
    "Blood Rot",
    "Typhoid Fever",
    "Dementia",
    "Chrondiasis",
    "Wizard Fever",
];

pub const YOU_FEEL_SOMEWHAT_BAD: &str = "You feel somewhat bad.";

pub const DISEASE_LIST_A: [i64; 1] = [PLAGUE];
pub const DISEASE_LIST_B: [i64; 3] = [PLAGUE, STOMACH_ROT, BRAIN_FEVER];
pub const DISEASE_LIST_C: [i64; 11] = [
    PLAGUE,
    YELLOW_FEVER,
    STOMACH_ROT,
    CONSUMPTION,
    BRAIN_FEVER,
    SWAMP_ROT,
    CHOLERA,
    LEPROSY,
    RED_DEATH,
    TYPHOID_FEVER,
    DEMENTIA,
];
/// `FormulaHelper.specialInfectionChance`, percent on a 0..100 roll.
pub const SPECIAL_INFECTION_CHANCE: f64 = 0.6;
/// Spider Touch, the classic spell a spider or scorpion readies.
pub const SPIDER_TOUCH_SPELL_INDEX: f64 = 66.0;
/// `src/systems/statMods.js` FATIGUE_MULTIPLIER.
pub const FATIGUE_MULTIPLIER: f64 = 64.0;
/// `EFFECT_FLAGS.Disease` and DFCareer.Elements.DiseaseOrPoison.
pub const EFFECT_FLAG_DISEASE: f64 = 64.0;
pub const ELEMENT_DISEASE_OR_POISON: f64 = 2.0;

fn effects(e: &Value) -> &[Value] {
    e.get("activeEffects").and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[])
}
fn kind_is(a: &Value, k: &str) -> bool {
    a.get("kind").and_then(Value::as_str) == Some(k)
}
fn flag(a: &Value, k: &str) -> bool {
    a.get(k).is_some_and(truthy)
}
fn range(rolls: &mut dyn FnMut() -> f64, lo: f64, hi_excl: f64) -> f64 {
    lo + (rolls() * (hi_excl - lo)).floor()
}

/// `startDisease(target, diseaseType, currentDay, rolls, { specialInfection })`: the live entry, or `None` when refused
/// (hard-immune unless a special infection, not the player at level 2 and up, or already carrying it). `immune` is
/// `isEntityImmuneToDisease(target)`.
pub fn start_disease(
    target: &mut Value,
    disease: i64,
    current_day: f64,
    rolls: &mut dyn FnMut() -> f64,
    special_infection: bool,
    immune: bool,
) -> Option<usize> {
    if !special_infection && immune {
        return None;
    }
    let level = target.get("level").and_then(Value::as_f64).unwrap_or(0.0);
    if !flag(target, "isPlayer") || level < 2.0 {
        return None;
    }
    let carried = effects(target).iter().any(|a| {
        kind_is(a, "disease") && a.get("disease").and_then(Value::as_f64) == Some(disease as f64) && !flag(a, "ended")
    });
    if carried {
        return None;
    }
    let data = DISEASE_DATA.get(usize::try_from(disease).ok()?)?;
    let mut entry = Map::new();
    entry.insert("kind".into(), "disease".into());
    entry.insert("disease".into(), Value::from(disease));
    entry.insert("permanent".into(), Value::Bool(true));
    entry.insert("incubationOver".into(), Value::Bool(false));
    entry.insert("lastDay".into(), Value::from(current_day));
    let mut left = 0.0;
    if !is_disease_permanent(data) {
        left = range(rolls, data.days_min, data.days_max + 1.0);
    }
    entry.insert("daysOfSymptomsLeft".into(), Value::from(left));
    entry.insert("statMods".into(), Value::Object(Map::new()));
    if !target.get("activeEffects").is_some_and(Value::is_array) {
        target["activeEffects"] = Value::Array(Vec::new());
    }
    let list = target["activeEffects"].as_array_mut()?;
    list.push(Value::Object(entry));
    Some(list.len() - 1)
}

/// `diseaseCount(entity)`: the live diseases (the temple's price is per disease).
pub fn disease_count(entity: &Value) -> usize {
    effects(entity).iter().filter(|a| kind_is(a, "disease") && !flag(a, "ended")).count()
}

/// `diseaseIncubating(a)`: a plain disease caught, live, its first symptom day not come.
pub fn disease_incubating(a: &Value) -> bool {
    kind_is(a, "disease")
        && !flag(a, "ended")
        && !flag(a, "incubationOver")
        && a.get("disease").is_some_and(|d| !d.is_null())
}

/// `curableDiseaseCount(entity)`: the plain diseases while any runs, else the infections.
pub fn curable_disease_count(entity: &Value) -> usize {
    let live: Vec<&Value> = effects(entity).iter().filter(|a| kind_is(a, "disease") && !flag(a, "ended")).collect();
    match live.iter().filter(|a| !flag(a, "infection")).count() {
        0 => live.len(),
        n => n,
    }
}

/// `endDisease(entry)`.
pub fn end_disease(entry: &mut Value) {
    let Some(m) = entry.as_object_mut() else { return };
    m.insert("daysOfSymptomsLeft".into(), Value::from(COMPLETED_DISEASE_VALUE));
    m.insert("ended".into(), Value::Bool(true));
}

/// The pools a disease day draws on.
pub trait DiseaseSinks {
    fn hurt(&mut self, amount: f64);
    fn drain_fatigue(&mut self, amount: f64);
    fn drain_magicka(&mut self, amount: f64);
}

fn increment_daily(
    entry: &mut Value,
    data: &DiseaseData,
    sinks: &mut dyn DiseaseSinks,
    rolls: &mut dyn FnMut() -> f64,
) {
    let damage = range(rolls, data.min_damage, data.max_damage + 1.0);
    if !entry.get("statMods").is_some_and(Value::is_object) {
        entry["statMods"] = Value::Object(Map::new());
    }
    if let Some(mods) = entry.get_mut("statMods").and_then(Value::as_object_mut) {
        for (stat, mult) in STAT_COLUMNS.iter().zip(data.stats) {
            if mult != 0.0 {
                let now = mods.get(*stat).and_then(Value::as_f64).unwrap_or(0.0);
                mods.insert(stat.to_string(), Value::from(now - mult * damage));
            }
        }
    }
    if data.hea != 0.0 {
        sinks.hurt(data.hea * damage);
    }
    if data.fat != 0.0 {
        sinks.drain_fatigue(data.fat * damage);
    }
    if data.spl != 0.0 {
        sinks.drain_magicka(data.spl * damage);
    }
}

/// `updateDiseaseEntry(entry, currentDay, sinks, rolls, onAlert)`: acts once per elapsed classic day; answers whether
/// the HUD's "You feel somewhat bad." is said.
pub fn update_disease_entry(
    entry: &mut Value,
    current_day: f64,
    sinks: &mut dyn DiseaseSinks,
    rolls: &mut dyn FnMut() -> f64,
) -> bool {
    if flag(entry, "infection") || flag(entry, "ended") {
        return false;
    }
    let last = entry.get("lastDay").and_then(Value::as_f64).unwrap_or(f64::NAN);
    let days_past = current_day - last;
    let left = entry.get("daysOfSymptomsLeft").and_then(Value::as_f64).unwrap_or(f64::NAN);
    if days_past == 0.0 || left == COMPLETED_DISEASE_VALUE {
        return false;
    }
    let Some(data) = entry.get("disease").and_then(Value::as_f64).and_then(|d| DISEASE_DATA.get(d as usize)).copied()
    else {
        return false;
    };
    if !flag(entry, "incubationOver") {
        entry["incubationOver"] = Value::Bool(true);
    }
    let mut i = 0.0;
    while i < days_past {
        increment_daily(entry, &data, sinks, rolls);
        i += 1.0;
    }
    entry["lastDay"] = Value::from(current_day);
    if !is_disease_permanent(&data) {
        let left = left - days_past;
        entry["daysOfSymptomsLeft"] = Value::from(left);
        if left <= 0.0 {
            entry["daysOfSymptomsLeft"] = Value::from(0);
            end_disease(entry);
        }
    }
    true
}

/// `updateDiseases(entity, currentDay, sinks, rolls, onAlert)`: answers how many alerts are said.
pub fn update_diseases(
    entity: &mut Value,
    current_day: f64,
    sinks: &mut dyn DiseaseSinks,
    rolls: &mut dyn FnMut() -> f64,
) -> usize {
    let mut alerts = 0;
    if let Some(list) = entity.get_mut("activeEffects").and_then(Value::as_array_mut) {
        for a in list.iter_mut().filter(|a| kind_is(a, "disease")) {
            alerts += usize::from(update_disease_entry(a, current_day, sinks, rolls));
        }
    }
    alerts
}

/// `inflictDisease(target, list, { rolls, currentDay })`: the level-1 immunity, a full save resisting, then a uniform
/// pick. `saving_throw` is src/systems/spellcast.js's `savingThrow(2, Disease, target, 0, rolls)`. Answers the entry's index.
pub fn inflict_disease(
    target: &mut Value,
    list: &[i64],
    current_day: f64,
    rolls: &mut dyn FnMut() -> f64,
    saving_throw: &mut dyn FnMut(&Value, &mut dyn FnMut() -> f64) -> f64,
    immune: bool,
) -> Option<(i64, usize)> {
    if list.is_empty() || !flag(target, "isPlayer") {
        return None;
    }
    if target.get("level").and_then(Value::as_f64) == Some(1.0) {
        return None;
    }
    if saving_throw(target, rolls) == 0.0 {
        return None;
    }
    // a draw at or past 1 reads `undefined` in the JS, and the disease is refused
    let t = *list.get((rolls() * list.len() as f64).floor() as usize)?;
    start_disease(target, t, current_day, rolls, false, immune).map(|i| (t, i))
}

/// `fatigueDamage(target, damage, sinks)`: two points of fatigue for each of health, in stored units.
pub fn fatigue_damage(damage: f64, sinks: &mut dyn DiseaseSinks) {
    sinks.drain_fatigue(damage * 2.0 * FATIGUE_MULTIPLIER);
}

/// `CLASSIC_HIT_ARM`: a career's arm of OnMonsterHit's switch (0 the default: nothing).
pub fn classic_hit_arm(career: f64) -> u8 {
    match career as i64 {
        _ if career.fract() != 0.0 => 0,
        0 => 1,
        3 => 2,
        6 | 20 => 3,
        9 => 4,
        10 | 42 => 5,
        14 => 6,
        17 => 7,
        19 => 8,
        28 | 30 => 9,
        _ => 0,
    }
}
pub const MONSTER_HIT_ARMS: u8 = 9;

/// `src/systems/infection.js` INFECTION: the strains an arm may start.
pub const INFECTION_VAMPIRISM: &str = "Vampirism-Infection";
pub const INFECTION_WEREWOLF: &str = "Werewolf-Infection";
pub const INFECTION_WEREBOAR: &str = "Wereboar-Infection";

/// What an arm of OnMonsterHit did.
#[derive(Clone, Debug, PartialEq)]
pub enum HitRider {
    None,
    /// A disease caught: its type and entry.
    Disease(i64, usize),
    /// The attacker readies a free spell (`readySpell(index)`).
    ReadySpell(f64),
    /// `startInfection(target, strain, { day, regionIndex })`.
    Infection(&'static str),
    /// Fatigue drained through the sinks.
    Fatigue,
}

/// What a hit's rider reads: the classic day, the rolls, the target's pools, its saving throw and its hard immunity.
pub struct HitDeps<'a> {
    pub current_day: f64,
    pub rolls: &'a mut dyn FnMut() -> f64,
    pub sinks: &'a mut dyn DiseaseSinks,
    pub saving_throw: &'a mut dyn FnMut(&Value, &mut dyn FnMut() -> f64) -> f64,
    pub immune: bool,
}

/// `runMonsterHitArm(arm, attacker, target, damage, deps)`: one case body of the switch, its rolls consumed in DFU's
/// order. A mod's `onMonsterHit` override is the host's to run instead.
pub fn run_monster_hit_arm(arm: u8, target: &mut Value, damage: f64, d: HitDeps) -> HitRider {
    let HitDeps { current_day, rolls, sinks, saving_throw, immune } = d;
    let dice = |chance: f64, roll: f64| (roll * 100.0).floor() < chance;
    let mut inflict = |target: &mut Value, list: &[i64], rolls: &mut dyn FnMut() -> f64| {
        inflict_disease(target, list, current_day, rolls, saving_throw, immune)
            .map_or(HitRider::None, |(t, i)| HitRider::Disease(t, i))
    };
    let player = flag(target, "isPlayer");
    match arm {
        1 if dice(5.0, rolls()) => inflict(target, &DISEASE_LIST_B, rolls),
        2 if dice(2.0, rolls()) => inflict(target, &DISEASE_LIST_B, rolls),
        3 => {
            if effects(target).iter().any(|a| kind_is(a, "paralyze")) {
                HitRider::None
            } else {
                HitRider::ReadySpell(SPIDER_TOUCH_SPELL_INDEX)
            }
        }
        4 | 6 => {
            let random = rolls() * 100.0;
            if random <= SPECIAL_INFECTION_CHANCE && player {
                HitRider::Infection(if arm == 4 { INFECTION_WEREWOLF } else { INFECTION_WEREBOAR })
            } else {
                HitRider::None
            }
        }
        5 => {
            fatigue_damage(damage, sinks);
            HitRider::Fatigue
        }
        7 if dice(2.0, rolls()) => inflict(target, &DISEASE_LIST_C, rolls),
        8 if dice(5.0, rolls()) => inflict(target, &DISEASE_LIST_C, rolls),
        9 => {
            let random = rolls() * 100.0;
            if random <= SPECIAL_INFECTION_CHANCE && player {
                HitRider::Infection(INFECTION_VAMPIRISM)
            } else if random <= 2.0 {
                inflict(target, &DISEASE_LIST_A, rolls)
            } else {
                HitRider::None
            }
        }
        _ => HitRider::None,
    }
}
