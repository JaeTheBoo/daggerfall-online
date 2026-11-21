//! The needs' minute (src/systems/survival/needs.js `survivalMinute`), a jump's span of them (`runSurvivalMinutes`), a drink and a meal of
//! rations: hunger, thirst, sleep, wet and the felt temperature move the record, charge stamina and health through the
//! host's sinks, and write the attribute drains on the character's one `survival` effect entry.
//!
//! The character is dfo-sheet's `Character` (live stats, effects, fatigue, health); the pack and the worn items are
//! dfo-items' `Item` records. The client decides here what the server should own: the damage, the drains, the drink,
//! the rations eaten, the rust and the rot are all written by this law.
//!
//! Full paths of the JS this module ports: `src/systems/survival/needs.js`.

// `!(a > b)` is the JS's own test: it is true for NaN, which `a <= b` is not.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use dfo_items::equip::slot;
use dfo_items::Item;
use dfo_sheet::stats::{live_stat, live_stat_skipping, max_fatigue, FATIGUE_MULTIPLIER};
use dfo_sheet::{ActiveEffect, Character, PerStat, Stat};
use serde_json::{Map, Value};

use crate::clock::date_from_classic_minutes;
use crate::felt::{felt_temperature, sunlit, truthy, wardrobe_ctx, Felt, FeltCtx, SurvivalEnv, Wardrobe, Worn};
use crate::js::JsMath;
use crate::survival::{
    self as sv, find_drink, hunger_minutes, hunger_stage, rot_roll, rot_weight, sleep_stage, survival_boons,
    survival_stat_mods, temp_stage, thirst_stage, wet_stage, CarriedItem, Drink, Note, Sleeping, StatModContext,
    Survival, SurvivalRules, HARD_RULES, SAID_BOONS,
};

pub const THIRST_HARM: f64 = 120.0;
pub const AWAKE_FREE_HOURS: f64 = 16.0;
pub const DAMAGE_AT: f64 = 50.0;
pub const HARM_EVERY_MINUTES: f64 = 10.0;
pub const HEALTH_FLOOR: f64 = 5.0;
pub const WELL_FED_MINUTES: f64 = 60.0;
pub const MAX_CATCHUP_MINUTES: f64 = 2.0 * 1440.0;
pub const ROAD_MINUTES: f64 = 60.0;
pub const NOTE_EVERY_MINUTES: f64 = 5.0;
pub const STAGE_REPEAT_MINUTES: f64 = 30.0;
pub const HEARTH_FATIGUE: f64 = FATIGUE_MULTIPLIER;
/// The fatigue units the needs charge a minute (x64 is one classic point).
pub mod drain {
    pub const HEAT_PER_20: f64 = 6.0;
    pub const STARVING: f64 = 4.0;
    pub const PARCHED: f64 = 6.0;
    pub const DEHYDRATED: f64 = 12.0;
    pub const EXHAUSTED: f64 = 8.0;
    pub const WELL_FED: f64 = 64.0;
    pub const BARE_FEET: f64 = 4.0;
}
/// The hunger stages a sack of rations is eaten at by itself.
pub const AUTO_EAT_STAGES: [&str; 2] = ["hungry", "starving"];

/// The lines the needs say (src/systems/survival/needs.js SURVIVAL_TEXT), by key.
pub fn survival_text(key: &str) -> Option<&'static str> {
    Some(match key {
        "peckish" => "Your stomach rumbles...",
        "hungry" => "You have not eaten in a long while...",
        "starving" => "You are starving...",
        "thirsty" => "You are getting thirsty...",
        "parched" => "Your mouth is dry. You need water.",
        "dehydrated" => "You are dehydrated...",
        "drank" => "You drink from your waterskin.",
        "drankLow" => "Your waterskin is nearly empty.",
        "drained" => "You drain your waterskin.",
        "tired" => "You stifle a yawn...",
        "drowsy" => "You are drowsy from lack of sleep...",
        "exhausted" => "You really need some sleep...",
        "wakingEnd" => "The salts wear off, and your weariness comes back all at once.",
        "damp" => "You are a bit wet.",
        "wet" => "You are quite wet.",
        "soaked" => "You are soaking wet.",
        "drenched" => "You are completely drenched.",
        "warm" => "You are a bit warm...",
        "hot" => "You wipe the sweat from your brow...",
        "scorching" => "You are getting dizzy from the heat...",
        "burning" => "You cannot go on much longer in this heat...",
        "chilly" => "You are a bit chilly...",
        "cold" => "You shiver from the cold...",
        "freezing" => "The cold is seeping into your bones...",
        "deadly" => "Your teeth are chattering uncontrollably!",
        "cooling" => "You are cooling down.",
        "warming" => "You are warming up.",
        "dried" => "You have dried off.",
        "nakedCold" => "The cold air numbs your bare skin.",
        "bareFeetCold" => "Your bare feet are freezing.",
        "bareFeetHot" => "Your bare feet are getting burned.",
        "sunburn" => "The sun burns your bare skin.",
        "armorHot" => "Your armor is starting to heat up.",
        "armorCold" => "Your armor is getting cold.",
        "rot" => "Your food is getting a bit ripe...",
        "repaid" => "You feel your strength returning.",
        "ateRations" => "You eat some rations.",
        "emptiedRations" => "You empty your sack of rations.",
        "boon:fed" => "You feel well fed.",
        "boon:quenched" => "Your thirst is quenched.",
        "boon:rested" => "You feel well rested.",
        "boon:thriving" => "You are in fine form.",
        _ => return None,
    })
}

/// The character the needs act on: the sheet (stats, effects, fatigue, health), the record, the pack and the
/// other item lists food rots in, the worn items and the wardrobe's channels.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Body {
    pub sheet: Character,
    pub survival: Survival,
    pub items: Vec<Item>,
    pub wagon_items: Option<Vec<Item>>,
    pub other_items: Option<Vec<Item>>,
    pub bag_items: Option<Vec<Item>>,
    pub worn: Option<Vec<Option<Item>>>,
    pub wardrobe: Wardrobe,
}

fn item_list(v: Option<&Value>) -> Option<Vec<Item>> {
    v?.as_array().map(|a| a.iter().filter_map(Item::from_value).collect())
}

impl Body {
    /// An entity as the save or the host carries it, its record read at `now` (survivalOf); the worn items are its
    /// equip table's slots.
    pub fn from_value(v: &Value, now: f64) -> Body {
        let worn = v.get("equip").and_then(|e| e.get("slots")).and_then(Value::as_array);
        Body {
            sheet: serde_json::from_value(v.clone()).unwrap_or_default(),
            survival: sv::survival_of(v.get("survival").unwrap_or(&Value::Null), now),
            items: item_list(v.get("items")).unwrap_or_default(),
            wagon_items: item_list(v.get("wagonItems")),
            other_items: item_list(v.get("otherItems")),
            bag_items: item_list(v.get("bagItems")),
            worn: worn.map(|w| w.iter().map(Item::from_value).collect()),
            wardrobe: wardrobe_ctx(v.get("_mods")),
        }
    }
    /// `entity.fatigue ?? 0`.
    pub fn fatigue(&self) -> f64 {
        self.sheet.fatigue.or(0.0)
    }
    /// `entity.health ?? 0`.
    pub fn health(&self) -> f64 {
        self.sheet.health.or(0.0)
    }
}

/// Where the needs' costs and lines go: the host's stamina, health and message log. Each is optional in the JS; the
/// defaults do nothing.
pub trait Sinks {
    fn drain_fatigue(&mut self, _body: &mut Body, _n: f64) {}
    fn restore_fatigue(&mut self, _body: &mut Body, _n: f64) {}
    fn hurt(&mut self, _body: &mut Body, _n: f64) {}
    fn say(&mut self, _text: &str) {}
}

/// The minute law's settings (src/systems/survival/needs.js `deps` less the sinks and the rolls).
#[derive(Clone, Debug, PartialEq)]
pub struct MinuteDeps {
    /// The host's body context: race, resistances, the curses (src/systems/survival/env.js survivalCtx).
    pub ctx: FeltCtx,
    /// The tier's rules; none is Hard.
    pub rules: Option<SurvivalRules>,
    pub auto_drink: bool,
    pub auto_eat: bool,
    /// A jump's replayed minute.
    pub replay: bool,
    /// The minute a jump lands in.
    pub landing: bool,
    /// The sky follows this clock (offline): a jump's minutes are felt at their own hour.
    pub sky_follows: bool,
}
impl Default for MinuteDeps {
    fn default() -> Self {
        MinuteDeps {
            ctx: FeltCtx::default(),
            rules: None,
            auto_drink: true,
            auto_eat: true,
            replay: false,
            landing: false,
            sky_follows: false,
        }
    }
}

/// survivalOf on a record already held: a counter that is no number is put back as a fresh record holds it.
fn repair(s: &mut Survival, now: f64) {
    let nums = [
        s.last_ate,
        s.thirst,
        s.wet,
        s.sleep_debt,
        s.awake_since,
        s.exposure,
        s.fed,
        s.drunk,
        s.rot_minutes,
        s.rot_days,
    ];
    if nums.iter().all(|x| x.is_finite()) {
        return;
    }
    let fresh = sv::new_survival(now);
    let fix = |x: &mut f64, f: f64| {
        if !x.is_finite() {
            *x = f;
        }
    };
    fix(&mut s.last_ate, fresh.last_ate);
    fix(&mut s.thirst, 0.0);
    fix(&mut s.wet, 0.0);
    fix(&mut s.sleep_debt, 0.0);
    fix(&mut s.awake_since, fresh.awake_since);
    fix(&mut s.exposure, 0.0);
    fix(&mut s.fed, 0.0);
    fix(&mut s.drunk, 0.0);
    fix(&mut s.rot_minutes, 0.0);
    fix(&mut s.rot_days, 0.0);
    if !s.stiff_until.is_some_and(f64::is_finite) {
        s.stiff_until = Some(0.0);
    }
}

/// The survival item fields of a pack record, run through `f` and written back (only what changed).
fn with_carried<R>(item: &mut Item, f: impl FnOnce(&mut CarriedItem) -> R) -> Option<R> {
    let before: CarriedItem = serde_json::from_value(Value::Object(item.0.clone())).ok()?;
    let mut after = before.clone();
    let r = f(&mut after);
    let as_map = |c: &CarriedItem| match serde_json::to_value(c) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    };
    let (b, a) = (as_map(&before), as_map(&after));
    for (k, v) in &a {
        if b.get(k) != Some(v) {
            item.0.insert(k.clone(), v.clone());
        }
    }
    for k in b.keys().filter(|k| !a.contains_key(*k)) {
        item.0.remove(k);
    }
    Some(r)
}
fn carried(item: &Item) -> Option<CarriedItem> {
    serde_json::from_value(Value::Object(item.0.clone())).ok()
}
fn carried_list(items: &[Item]) -> Vec<CarriedItem> {
    // An item the survival fields cannot read is none of these rules' (a template 0 matches no table).
    items.iter().map(|i| carried(i).unwrap_or_default()).collect()
}

/// A drink from the first skin with one in it, at `now` (src/systems/survival/needs.js drinkWater). Answers whether one was drunk.
pub fn drink_water(body: &mut Body, now: f64, say: &mut dyn FnMut(&str)) -> bool {
    drink(&mut body.survival, &mut body.items, now, say)
}
fn drink(s: &mut Survival, items: &mut [Item], now: f64, say: &mut dyn FnMut(&str)) -> bool {
    repair(s, now);
    let Some(i) = find_drink(&carried_list(items)) else { return false };
    let r = with_carried(&mut items[i], |skin| {
        let r = sv::drink_from(skin);
        if r != Drink::Empty {
            skin.name = Some(sv::waterskin_name(skin).into());
        }
        r
    });
    let Some(Drink::Drank { empty, low, .. }) = r else { return false };
    s.thirst = (s.thirst - sv::DRINK_RELIEF).js_max(0.0);
    let key = if empty {
        "drained"
    } else if low {
        "drankLow"
    } else {
        "drank"
    };
    say(survival_text(key).unwrap_or_default());
    true
}

/// A sack of rations (the pack's item at `sack`) eaten at `now`: fed at once, the stack one less (src/systems/survival/needs.js
/// eatRations). Answers whether it was eaten.
pub fn eat_rations(body: &mut Body, sack: usize, now: f64, say: &mut dyn FnMut(&str)) -> bool {
    eat(&mut body.survival, &mut body.items, sack, now, say)
}
fn eat(s: &mut Survival, items: &mut Vec<Item>, sack: usize, now: f64, say: &mut dyn FnMut(&str)) -> bool {
    repair(s, now);
    s.last_ate = now - 10.0;
    say(survival_text("ateRations").unwrap_or_default());
    let Some(item) = items.get_mut(sack) else {
        say(survival_text("emptiedRations").unwrap_or_default());
        return true;
    };
    let count = match item.get("stackCount") {
        None | Some(Value::Null) => 1.0,
        Some(v) => sv::number_of(v),
    };
    if count <= 1.0 {
        items.remove(sack);
        say(survival_text("emptiedRations").unwrap_or_default());
    } else {
        item.0.insert("stackCount".into(), Value::from(count - 1.0));
    }
    true
}

/// A day's rot over every food in the lists (src/systems/survival/food.js rotFoodDay): each food is stamped with the day it was first
/// seen and rolls against its keeping. Answers how many spoiled a stage.
pub fn rot_food_day<'a>(
    lists: impl IntoIterator<Item = &'a mut Vec<Item>>,
    rot_day: f64,
    rolls: &mut dyn FnMut() -> f64,
) -> usize {
    let mut n = 0;
    for list in lists {
        for item in list.iter_mut() {
            if !carried(item).and_then(|c| sv::food_of(&c)).is_some_and(|f| f.keeps.is_some()) {
                continue;
            }
            let stamped = item.num("rotDay").filter(|d| d.is_finite());
            let day = stamped.unwrap_or_else(|| {
                item.0.insert("rotDay".into(), Value::from(rot_day));
                rot_day
            });
            let kept = (rot_day - day).js_max(0.0);
            if item.is_true("noRot") {
                continue;
            }
            let days = if item.is_true("slowRot") {
                if kept % 2.0 == 1.0 {
                    continue;
                }
                (kept / 2.0).floor()
            } else {
                kept
            };
            let roll = rolls();
            if with_carried(item, |c| rot_roll(c, days, roll)) == Some(true) {
                n += 1;
            }
        }
    }
    n
}

/// `applySurvivalMods`: the needs' drains (`mods`) written on the character's one `survival` entry, each drain held
/// so the stat stays at five (of the lower of the permanent stat and the live one without this entry); the entry
/// goes when nothing is left on it. Answers the entry's map, or none.
pub fn apply_survival_mods(e: &mut Character, mods: &std::collections::BTreeMap<&str, f64>) -> Option<PerStat> {
    let mut capped = PerStat::default();
    let mut any = false;
    for stat in Stat::ALL {
        let m = mods.get(stat.key()).copied().unwrap_or(0.0);
        if m == 0.0 {
            continue;
        }
        let floor_at = e.stat(stat).js_min(live_stat_skipping(e, stat, Some("survival")));
        let c = if m < 0.0 { -(-m).js_min((floor_at - 5.0).js_max(0.0)) } else { m };
        capped.set(stat, c);
        any |= c != 0.0;
    }
    let list = e.active_effects.get_or_insert_with(Vec::new);
    let at = list.iter().position(|a| a.kind.as_deref() == Some("survival"));
    if !any {
        if let Some(i) = at {
            list.remove(i);
        }
        return None;
    }
    let i = at.unwrap_or_else(|| {
        list.push(ActiveEffect { kind: Some("survival".into()), ..ActiveEffect::default() });
        list.len() - 1
    });
    list[i].stat_mods = Some(capped.clone());
    Some(capped)
}

/// `settleLoan`: the record's stamina loan held to `room`, each need's share cut in proportion.
pub fn settle_loan(s: &mut Survival, room: f64) {
    let Some(Value::Object(b)) = s.other.get_mut("borrowed") else { return };
    let total: f64 = b.values().map(sv::number_of).sum();
    if total <= room {
        return;
    }
    let keys: Vec<String> = b.keys().cloned().collect();
    for k in keys {
        let v = (sv::number_of(&b[&k]) * room / total).floor();
        if v > 0.0 {
            b.insert(k, Value::from(v));
        } else {
            b.shift_remove(&k);
        }
    }
    if b.is_empty() {
        s.other.shift_remove("borrowed");
    }
}

/// Whether a lit fire answers the cold, in a tier whose rules say so.
pub fn warmed_by_fire(rules: Option<&SurvivalRules>, env: &SurvivalEnv, felt: f64) -> bool {
    rules.unwrap_or(&HARD_RULES).fire_warms && env.by_fire && felt < 0.0
}

/// The felt temperature's context for a body: the host's, the record's wetness, a drink to hand, the wardrobe.
pub fn felt_ctx(base: &FeltCtx, s: &Survival, items: &[Item], wardrobe: Wardrobe) -> FeltCtx {
    FeltCtx { wet: s.wet, has_water: find_drink(&carried_list(items)).is_some(), wardrobe, ..base.clone() }
}

// ---- the notes ----

fn note_at(s: &Survival, key: &str) -> Option<f64> {
    match s.notes.get(key) {
        Some(Note::At(x)) if x.is_finite() => Some(*x),
        _ => None,
    }
}
fn heard_lately(s: &Survival, key: &str, now: f64) -> bool {
    note_at(s, key).is_some_and(|at| now >= at && now - at < STAGE_REPEAT_MINUTES)
}
fn note(s: &mut Survival, key: &str, now: f64, say: &mut dyn FnMut(&str), text: &str, once: bool) {
    if once {
        if s.notes.get(key) == Some(&Note::Said("on".into())) {
            return;
        }
        s.notes.insert(key.into(), Note::Said("on".into()));
        say(text);
        return;
    }
    if note_at(s, key).is_some_and(|at| now - at < NOTE_EVERY_MINUTES) {
        return;
    }
    s.notes.insert(key.into(), Note::At(now));
    say(text);
}
fn clear_note(s: &mut Survival, key: &str) {
    if s.notes.get(key) == Some(&Note::Said("on".into())) {
        s.notes.remove(key);
    }
}
fn severity(family: &str, stage: &str) -> f64 {
    match (family, stage) {
        ("wet", "damp") | ("hunger", "peckish") | ("thirst", "thirsty") | ("sleep", "tired") | ("temp", "warm") => 1.0,
        ("wet", "wet") | ("hunger", "hungry") | ("thirst", "parched") | ("sleep", "drowsy") | ("temp", "hot") => 2.0,
        ("wet", "soaked") | ("hunger", "starving") | ("thirst", "dehydrated") | ("sleep", "exhausted") => 3.0,
        ("temp", "scorching") => 3.0,
        ("wet", "drenched") => 4.0,
        ("temp", "cold") => -1.0,
        ("temp", "freezing") => -2.0,
        ("temp", "deadly") => -3.0,
        _ => 0.0,
    }
}
fn recovery(family: &str, stage: &str) -> Option<&'static str> {
    match (family, stage) {
        ("temp", "scorching") => Some("cooling"),
        ("temp", "freezing" | "deadly") => Some("warming"),
        ("wet", "soaked" | "drenched") => Some("dried"),
        _ => None,
    }
}
fn js_truthy_note(n: Option<&Note>) -> bool {
    match n {
        None => false,
        Some(Note::At(x)) => *x != 0.0 && !x.is_nan(),
        Some(Note::Said(t)) => !t.is_empty(),
    }
}
fn recovery_note(s: &mut Survival, family: &str, stage: Option<&str>, say: &mut dyn FnMut(&str), now: f64) {
    if family != "temp" && family != "wet" {
        return;
    }
    let key = format!("{family}:red");
    if let Some(st) = stage.filter(|st| recovery(family, st).is_some()) {
        s.notes.insert(key, Note::Said(st.into()));
        return;
    }
    let from = s.notes.get(&key).cloned();
    if !js_truthy_note(from.as_ref()) || (family == "wet" && stage.is_some()) {
        return;
    }
    s.notes.remove(&key);
    let word = match &from {
        Some(Note::Said(f)) => recovery(family, f),
        _ => None,
    };
    let heard = format!("{family}@{}", word.unwrap_or("undefined"));
    if heard_lately(s, &heard, now) {
        return;
    }
    s.notes.insert(heard, Note::At(now));
    if let Some(t) = word.and_then(survival_text) {
        say(t);
    }
}
fn stage_note(s: &mut Survival, family: &str, stage: Option<&str>, say: &mut dyn FnMut(&str), replay: bool, now: f64) {
    if replay {
        return;
    }
    let was = s.notes.get(family).cloned();
    recovery_note(s, family, stage, say, now);
    let Some(stage) = stage else {
        s.notes.remove(family);
        return;
    };
    if was == Some(Note::Said(stage.into())) {
        return;
    }
    let at = severity(family, stage);
    let before = match &was {
        Some(Note::Said(w)) if !w.is_empty() => severity(family, w),
        _ => 0.0,
    };
    let heard = format!("{family}@{stage}");
    if (sign(at) != sign(before) || at.abs() > before.abs()) && !heard_lately(s, &heard, now) {
        s.notes.insert(heard, Note::At(now));
        if let Some(t) = survival_text(stage) {
            say(t);
        }
    }
    s.notes.insert(family.into(), Note::Said(stage.into()));
}
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

// ---- the stamina loan ----

fn borrowed_keys(s: &Survival) -> Vec<String> {
    match s.other.get("borrowed") {
        Some(Value::Object(b)) => b.keys().cloned().collect(),
        _ => Vec::new(),
    }
}
fn has_borrowed(s: &Survival) -> bool {
    s.other.get("borrowed").is_some_and(truthy)
}

/// The minute's one stamina door: a tier's floor read once, at the first charge, and counted down.
struct Tire {
    budget: Option<f64>,
    floor: f64,
    repays: bool,
}
impl Tire {
    fn tire(&mut self, body: &mut Body, s: &mut Survival, sinks: &mut dyn Sinks, n: f64, need: &str) {
        if !(n > 0.0) || self.floor >= 1.0 {
            return;
        }
        let mut d = n;
        if self.floor > 0.0 {
            let floor = self.floor;
            let budget = *self
                .budget
                .get_or_insert_with(|| (body.fatigue() - (max_fatigue(&body.sheet) * floor).floor()).js_max(0.0));
            d = n.js_min(budget);
            if !(d > 0.0) {
                return;
            }
            self.budget = Some(budget - d);
        }
        sinks.drain_fatigue(body, d);
        if self.repays {
            let b = s.other.entry("borrowed").or_insert_with(|| Value::Object(Map::new()));
            if b.is_null() {
                *b = Value::Object(Map::new());
            }
            if let Value::Object(b) = b {
                let had = match b.get(need) {
                    None | Some(Value::Null) => 0.0,
                    Some(v) => sv::number_of(v),
                };
                b.insert(need.into(), Value::from(had + d));
            }
        }
    }
}

fn hurt_floored(body: &mut Body, sinks: &mut dyn Sinks, n: f64) {
    if body.health() > HEALTH_FLOOR {
        sinks.hurt(body, n);
    }
}
/// A harm that can kill: whole in a minute lived, to the floor and no further in a jump's.
fn harm(body: &mut Body, sinks: &mut dyn Sinks, bite: f64, jumped: bool) {
    if !jumped {
        sinks.hurt(body, bite);
    } else if body.health() > HEALTH_FLOOR {
        let h = body.health();
        sinks.hurt(body, bite.js_min(h - HEALTH_FLOOR));
    }
}

/// One world minute of the needs at `now` (src/systems/survival/needs.js survivalMinute). Answers the felt temperature.
pub fn survival_minute(
    body: &mut Body,
    now: f64,
    env: &SurvivalEnv,
    deps: &MinuteDeps,
    sinks: &mut dyn Sinks,
    rolls: &mut dyn FnMut() -> f64,
) -> Felt {
    let mut s = std::mem::take(&mut body.survival);
    repair(&mut s, now);
    let temp = minute(body, &mut s, now, env, deps, sinks, rolls);
    body.survival = s;
    temp
}

fn minute(
    body: &mut Body,
    s: &mut Survival,
    now: f64,
    env: &SurvivalEnv,
    deps: &MinuteDeps,
    sinks: &mut dyn Sinks,
    rolls: &mut dyn FnMut() -> f64,
) -> Felt {
    let rules = deps.rules.unwrap_or(HARD_RULES);
    let replay = deps.replay;
    let ctx = felt_ctx(&deps.ctx, s, &body.items, body.wardrobe);
    let temp = felt_temperature(env, body.worn.as_deref(), &ctx);
    let resting = env.resting;
    let sleeping = env.sleeping.as_deref().filter(|x| !x.is_empty());
    let vampire = ctx.vampire;
    let beast = ctx.beast_form;
    let step = match s.last_minute.filter(|m| m.is_finite()) {
        Some(last) => (now - last).js_max(0.0),
        None => 0.0,
    };
    if (vampire || beast) && step > 0.0 && s.last_ate.is_finite() {
        s.last_ate += step;
    }
    if vampire && step > 0.0 && s.awake_since.is_finite() {
        s.awake_since += step;
    }
    let repays = rules.repaid;
    let mut tire = Tire { budget: None, floor: rules.stamina_floor, repays };
    if !rules.attributes && s.stiff_until.is_some_and(|t| t != 0.0 && !t.is_nan()) {
        s.stiff_until = Some(0.0);
    }
    if !repays && has_borrowed(s) {
        s.other.shift_remove("borrowed");
        s.other.shift_remove("loanPool");
    }
    if !rules.boons && (s.boons.is_some() || s.well_rested.is_some()) {
        s.boons = None;
        s.well_rested = None;
        for id in sv::BOON_IDS {
            s.notes.remove(&format!("boon:{id}"));
        }
    }
    if repays && has_borrowed(s) {
        let pool = match s.other.get("loanPool") {
            None | Some(Value::Null) => f64::NEG_INFINITY,
            Some(v) => sv::number_of(v),
        };
        if !(body.fatigue() <= pool) {
            settle_loan(s, (max_fatigue(&body.sheet) - body.fatigue()).js_max(0.0));
        }
    }

    // WET: rain and water raise it; warmth dries it, a fire or a roof faster.
    s.wet = (s.wet + temp.wet_gain).js_min(crate::felt::WET_MAX);
    if temp.wet_gain <= 0.0 {
        let mut dry = if temp.air > 10.0 { (temp.air / 10.0).trunc() } else { 1.0 };
        if env.by_fire || env.inside_building || env.sheltered {
            dry += 2.0;
        }
        s.wet = (s.wet - dry).js_max(0.0);
    }
    let wet_now = wet_stage(s.wet);
    stage_note(s, "wet", Some(wet_now).filter(|w| *w != "dry"), &mut |t| sinks.say(t), replay, now);

    // HUNGER: a tavern meal's hold keeps it fed; a sack of rations is eaten as the player turns hungry.
    let hearty = sv::hearty_meal_held(s, now);
    if hearty {
        s.last_ate = s.last_ate.js_max(now - 10.0);
        s.thirst = 0.0;
    }
    let hunger_now = if vampire || beast { "fed" } else { hunger_stage(hunger_minutes(s, now)) };
    let mut refunded = 0.0;
    if hunger_now == "fed" && !vampire {
        s.fed += 1.0;
        if s.fed >= WELL_FED_MINUTES {
            s.fed = 0.0;
            sinks.restore_fatigue(body, drain::WELL_FED);
            refunded = drain::WELL_FED;
        }
    }
    if AUTO_EAT_STAGES.contains(&hunger_now) && deps.auto_eat {
        let sack = body.items.iter().position(|i| {
            i.num("templateIndex") == Some(sv::template::RATIONS as f64) && carried(i).is_some_and(|c| sv::is_food(&c))
        });
        if let Some(sack) = sack {
            eat(s, &mut body.items, sack, now, &mut |t| sinks.say(t));
        }
    }
    let hunger_after = if vampire || beast { "fed" } else { hunger_stage(hunger_minutes(s, now)) };
    stage_note(s, "hunger", Some(hunger_after).filter(|h| *h != "fed"), &mut |t| sinks.say(t), replay, now);
    if hunger_after == "starving" && !resting {
        tire.tire(body, s, sinks, drain::STARVING, "hunger");
    }

    // THIRST: the heat drives it; a skin in the pack answers it; past dehydrated it wounds.
    let mut thirst_red = false;
    if !vampire && !beast {
        let rate = if hearty { 0.0 } else { sv::THIRST_PER_MINUTE * (1.0 + (temp.felt - 10.0).js_max(0.0) / 10.0) };
        s.thirst = sv::THIRST_MAX.js_min(s.thirst + rate);
        if deps.auto_drink && s.thirst >= sv::THIRSTY {
            drink(s, &mut body.items, now, &mut |t| sinks.say(t));
        }
        let thirst_now = thirst_stage(s.thirst);
        stage_note(s, "thirst", Some(thirst_now).filter(|t| *t != "fine"), &mut |t| sinks.say(t), replay, now);
        thirst_red = thirst_now == "parched" || thirst_now == "dehydrated";
        if !resting {
            if thirst_now == "parched" {
                tire.tire(body, s, sinks, drain::PARCHED, "thirst");
            } else if thirst_now == "dehydrated" {
                tire.tire(body, s, sinks, drain::DEHYDRATED, "thirst");
            }
        }
        if rules.health && s.thirst >= THIRST_HARM && sleeping.is_none() && !resting && now % HARM_EVERY_MINUTES == 0.0
        {
            let bite = 1f64.js_max(((s.thirst - THIRST_HARM + 10.0) / 10.0).trunc());
            harm(body, sinks, bite, replay || deps.landing);
        }
    }

    // SLEEP: the debt grows past the free hours; sleep pays it by quality.
    let mut sleep_red = false;
    if !vampire {
        if sv::land_waking_debt(s, now) {
            sinks.say(survival_text("wakingEnd").unwrap_or_default());
        }
        if let Some(kind) = sleeping {
            let kind = if kind == "rough" { Sleeping::Rough } else { Sleeping::Bed };
            sv::pay_sleep(s, kind, 1.0, now, &rules);
        } else if sv::awake_hours(s, now) > AWAKE_FREE_HOURS {
            s.sleep_debt = sv::SLEEP_DEBT_MAX.js_min(s.sleep_debt + 1.0 / 60.0);
        }
        let sleep_now = sleep_stage(s.sleep_debt);
        stage_note(s, "sleep", Some(sleep_now).filter(|t| *t != "rested"), &mut |t| sinks.say(t), replay, now);
        sleep_red = sleep_now == "exhausted";
        if sleep_now == "exhausted" && !resting && !sv::waking_held(s, now) {
            tire.tire(body, s, sinks, drain::EXHAUSTED, "sleep");
        }
    }

    // TEMPERATURE: the body pays for the heat and the cold, from the tier's band.
    let abs = temp.abs;
    if abs > sv::EXPOSURE_AT {
        s.exposure = (s.exposure + 1.0).js_min(600.0);
    } else {
        s.exposure = (s.exposure - 2.0).js_max(0.0);
    }
    let harm_tick = now % HARM_EVERY_MINUTES == 0.0;
    let warmed = warmed_by_fire(Some(&rules), env, temp.felt);
    if warmed {
        s.other.insert("warmed".into(), Value::Bool(true));
    } else if s.other.get("warmed").is_some_and(truthy) {
        s.other.shift_remove("warmed");
    }
    let temp_red = !warmed && (temp.felt >= rules.hot_from || temp.felt <= rules.cold_from);
    if !resting || !env.by_fire {
        if temp_red && (!resting || rules.during_rest) {
            tire.tire(body, s, sinks, drain::HEAT_PER_20 * (abs / 20.0).trunc(), "temp");
        }
        if rules.health && abs > DAMAGE_AT && sleeping.is_none() && harm_tick {
            let bite = 1f64.js_max(((abs - 40.0) / 10.0).trunc());
            harm(body, sinks, bite, replay || deps.landing);
        }
    }
    let word = temp_stage(temp.felt).filter(|w| !(env.inside_dungeon && *w == "warm"));
    stage_note(s, "temp", word, &mut |t| sinks.say(t), replay, now);

    // BARE SKIN: naked in the cold, the sun on bare skin, bare feet.
    let (mut naked, mut sun, mut feet0) = (false, false, false);
    if !env.inside_building && !vampire && !beast && sleeping.is_none() && !resting {
        let worn: Option<&Worn> = body.worn.as_deref();
        let on = |k: i32| worn.and_then(|w| w.get(k as usize)).is_some_and(Option::is_some);
        let bare_top = !on(slot::CHEST_CLOTHES) && !on(slot::CHEST_ARMOR) && !temp.cloak;
        let bare_legs = !on(slot::LEGS_CLOTHES) && !on(slot::LEGS_ARMOR) && !temp.cloak;
        let has_feet = on(slot::FEET);
        if (bare_top || bare_legs) && temp.nat_temp < -10.0 {
            naked = true;
            if harm_tick && rules.health {
                hurt_floored(body, sinks, 1.0);
            }
            note(s, "naked", now, &mut |t| sinks.say(t), survival_text("nakedCold").unwrap_or_default(), true);
        }
        let race = deps.ctx.race_id;
        if (bare_top || bare_legs)
            && env.in_sunlight
            && temp.nat_temp > 10.0
            && env.weather.as_deref() != Some("overcast")
            && race != Some(8)
            && race != Some(4)
        {
            sun = true;
            if harm_tick && rules.health {
                hurt_floored(body, sinks, 1.0);
            }
            note(s, "sun", now, &mut |t| sinks.say(t), survival_text("sunburn").unwrap_or_default(), true);
        }
        if !has_feet
            && !env.transport
            && !env.inside_dungeon
            && temp.nat_temp.abs() > live_stat(&body.sheet, Stat::Endurance) / 2.0
            && !env.swimming
            && !env.wading
        {
            feet0 = true;
            if rules.bare_feet {
                tire.tire(body, s, sinks, drain::BARE_FEET, "feet");
            }
            let text = if temp.nat_temp > 0.0 { "bareFeetHot" } else { "bareFeetCold" };
            note(s, "feet", now, &mut |t| sinks.say(t), survival_text(text).unwrap_or_default(), true);
        }
    }
    if !naked {
        clear_note(s, "naked");
    }
    if !sun {
        clear_note(s, "sun");
    }
    if !feet0 {
        clear_note(s, "feet");
    }
    if temp.metal > 5.0 {
        note(s, "armor:hot", now, &mut |t| sinks.say(t), survival_text("armorHot").unwrap_or_default(), true);
    } else {
        clear_note(s, "armor:hot");
    }
    if temp.metal < -5.0 {
        note(s, "armor:cold", now, &mut |t| sinks.say(t), survival_text("armorCold").unwrap_or_default(), true);
    } else {
        clear_note(s, "armor:cold");
    }

    // RUST: a wet metal piece loses a point on a 5% minute, never at rest or under a roof.
    if rules.rust && !resting && !env.inside_building && s.wet > sv::WET_DAMP && body.worn.is_some() && rolls() < 0.05 {
        let worn = body.worn.as_deref_mut().unwrap_or_default();
        let metal: Vec<usize> = [
            slot::CHEST_ARMOR,
            slot::LEGS_ARMOR,
            slot::HEAD,
            slot::RIGHT_ARM,
            slot::LEFT_ARM,
            slot::FEET,
            slot::GLOVES,
        ]
        .into_iter()
        .map(|k| k as usize)
        .filter(|&k| {
            worn.get(k).and_then(Option::as_ref).is_some_and(|i| {
                i.str("group") == Some("Armor") && crate::js::to_int32(i.num_or("material", 0.0)) & 0x0f00 != 0
            })
        })
        .collect();
        if !metal.is_empty() {
            let pick = (rolls() * metal.len() as f64).floor();
            let piece = (pick >= 0.0).then(|| metal.get(pick as usize)).flatten();
            if let Some(piece) = piece.and_then(|&k| worn.get_mut(k)).and_then(Option::as_mut) {
                let max = piece.num("maxCondition");
                let loss = 1f64.js_max((max.unwrap_or(100.0) / 100.0).trunc());
                let cur = piece.num("currentCondition").or(max).unwrap_or(0.0);
                let left = (cur - loss).js_max(0.0);
                piece.0.insert("currentCondition".into(), Value::from(left));
                if left < max.unwrap_or(0.0) / 10.0 {
                    let name = piece.str("name").unwrap_or("armor").to_string();
                    note(s, "rust", now, &mut |t| sinks.say(t), &format!("Your {name} is getting rusty..."), false);
                }
            }
        }
    }

    // ROT: the day counter turns with the air; each day rolls every food.
    s.rot_minutes += rot_weight(temp.air);
    if s.rot_minutes >= sv::ROT_DAY_MINUTES {
        s.rot_minutes -= sv::ROT_DAY_MINUTES;
        s.rot_days += 1.0;
        let lists =
            [Some(&mut body.items), body.wagon_items.as_mut(), body.other_items.as_mut(), body.bag_items.as_mut()];
        let spoiled = rot_food_day(lists.into_iter().flatten(), s.rot_days, rolls);
        if spoiled > 0 {
            note(s, "rot", now, &mut |t| sinks.say(t), survival_text("rot").unwrap_or_default(), false);
        }
    }

    // DRUNK: one off every ten minutes.
    if s.drunk > 0.0 && now % 10.0 == 0.0 {
        s.drunk = (s.drunk - 1.0).js_max(0.0);
    }

    // THE LOAN COMES BACK WITH THE ANSWER: each need's share, the minute it leaves its costing stage.
    if repays && has_borrowed(s) {
        let met = |k: &str| match k {
            "hunger" => hunger_after != "starving",
            "thirst" => !thirst_red,
            "sleep" => !sleep_red,
            "temp" => !temp_red,
            "feet" => !feet0,
            _ => false,
        };
        let mut back = 0.0;
        for k in borrowed_keys(s) {
            if met(&k) {
                if let Some(Value::Object(b)) = s.other.get_mut("borrowed") {
                    back += b.shift_remove(&k).as_ref().map_or(0.0, sv::number_of);
                }
            }
        }
        if borrowed_keys(s).is_empty() {
            s.other.shift_remove("borrowed");
        }
        let give = back.js_min((max_fatigue(&body.sheet) - body.fatigue()).js_max(0.0));
        if give > 0.0 {
            sinks.restore_fatigue(body, give);
            note(s, "repaid", now, &mut |t| sinks.say(t), survival_text("repaid").unwrap_or_default(), false);
        }
    }
    if has_borrowed(s) {
        s.other.insert("loanPool".into(), Value::from(body.fatigue() - refunded));
    } else {
        s.other.shift_remove("loanPool");
    }

    // THE BOONS: Well rested spent a waking minute at a time, the hearth's stamina, the minute's grant.
    if rules.boons {
        if let Some(w) = s.well_rested.filter(|w| *w > 0.0 && sleeping.is_none()) {
            s.well_rested = Some((w - 1.0).js_max(0.0));
        }
        if !s.well_rested.is_some_and(|w| w > 0.0) {
            s.well_rested = None;
        }
        let hearth = env.by_fire && !resting && sleeping.is_none() && !replay;
        if hearth {
            let give = HEARTH_FATIGUE.js_min((max_fatigue(&body.sheet) - body.fatigue()).js_max(0.0));
            if give > 0.0 {
                sinks.restore_fatigue(body, give);
            }
        }
        let boons = survival_boons(s, now, vampire, hearth);
        s.boons = Some(boons.iter().map(|b| b.to_string()).collect());
        if !replay {
            for id in SAID_BOONS {
                let key = format!("boon:{id}");
                if boons.contains(&id) {
                    note(s, &key, now, &mut |t| sinks.say(t), survival_text(&key).unwrap_or_default(), true);
                } else {
                    clear_note(s, &key);
                }
            }
        }
    }

    let c =
        StatModContext { temp_abs: Some(temp.abs), endurance: live_stat(&body.sheet, Stat::Endurance), vampire, beast };
    apply_survival_mods(&mut body.sheet, &survival_stat_mods(s, now, &c, &rules));
    s.last_minute = Some(now);
    s.felt = Some(temp.felt);
    temp
}

/// A jump's sinks: every minute but the last is a replay whose lines are gathered (said once as it lands), and a
/// jump's minutes leave the pool its last point.
struct Walk<'a> {
    inner: &'a mut dyn Sinks,
    floored: bool,
    heard: Option<&'a mut Vec<String>>,
}
impl Sinks for Walk<'_> {
    fn drain_fatigue(&mut self, body: &mut Body, n: f64) {
        let n = if self.floored { n.js_min((body.fatigue() - FATIGUE_MULTIPLIER).js_max(0.0)) } else { n };
        self.inner.drain_fatigue(body, n);
    }
    fn restore_fatigue(&mut self, body: &mut Body, n: f64) {
        self.inner.restore_fatigue(body, n);
    }
    fn hurt(&mut self, body: &mut Body, n: f64) {
        self.inner.hurt(body, n);
    }
    fn say(&mut self, text: &str) {
        match &mut self.heard {
            Some(h) => {
                if !h.iter().any(|t| t == text) {
                    h.push(text.into());
                }
            }
            None => self.inner.say(text),
        }
    }
}

/// The law over the minutes from `from` to `to` (a rest, a travel), capped at two days (src/systems/survival/needs.js
/// runSurvivalMinutes). Answers the last felt temperature, or none when no minute ran.
pub fn run_survival_minutes(
    body: &mut Body,
    from: f64,
    to: f64,
    env: &SurvivalEnv,
    deps: &MinuteDeps,
    sinks: &mut dyn Sinks,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Felt> {
    let end = to.floor();
    repair(&mut body.survival, end);
    let s = &mut body.survival;
    let mut last = s.last_minute.filter(|m| m.is_finite()).unwrap_or(from.floor());
    if last > end + MAX_CATCHUP_MINUTES {
        last = from.floor();
    }
    let start = from.floor().js_max(last).js_max(end - MAX_CATCHUP_MINUTES);
    if let Some(meal) = s.meal_until.filter(|m| m.is_finite() && *m > last && start > last) {
        s.last_ate = s.last_ate.js_max(meal.js_min(start) - 11.0);
    }
    if s.off_for.is_some_and(|o| o != 0.0 && !o.is_nan()) {
        s.off_for = None;
    }
    let jump = end - start > 1.0;
    let mut sky = (deps.sky_follows && jump).then(|| env.clone());
    if let Some(sky) = sky.as_mut().filter(|_| !env.resting && end - start > ROAD_MINUTES) {
        sky.weather = Some("sunny".into());
        sky.falling = None;
        sky.by_fire = false;
        sky.swimming = false;
        sky.submerged = false;
        sky.wading = false;
    }
    let cold_till = s.other.get("outColdUntil").and_then(Value::as_f64).filter(|c| c.is_finite());
    let cold_till = cold_till.unwrap_or(f64::NEG_INFINITY);
    let mut cold = (cold_till > start).then(|| SurvivalEnv {
        resting: true,
        sleeping: Some("rough".into()),
        ..sky.clone().unwrap_or_else(|| env.clone())
    });
    let mut heard: Vec<String> = Vec::new();
    let mut walk = MinuteDeps { replay: true, ..deps.clone() };
    let mut temp = None;
    // A span JS could never finish (an infinite clock) runs no minute here.
    if start.is_finite() && end.is_finite() {
        let mut m = start + 1.0;
        while m <= end {
            walk.replay = m < end;
            walk.landing = !walk.replay && jump;
            if !walk.replay {
                for t in heard.drain(..) {
                    sinks.say(&t);
                }
            }
            if let Some(sky) = sky.as_mut() {
                sky.hour = Some((((m % 1440.0) + 1440.0) % 1440.0) / 60.0);
                sky.month = Some(date_from_classic_minutes(m).month);
                sky.in_sunlight = sunlit(sky);
            }
            let mut at = sky.as_ref().unwrap_or(env);
            if let Some(cold) = cold.as_mut().filter(|_| m <= cold_till) {
                if let Some(sky) = &sky {
                    cold.hour = sky.hour;
                    cold.month = sky.month;
                    cold.in_sunlight = sky.in_sunlight;
                }
                at = cold;
            }
            let mut w = Walk {
                inner: &mut *sinks,
                floored: walk.replay || jump,
                heard: if walk.replay { Some(&mut heard) } else { None },
            };
            temp = Some(survival_minute(body, m, at, &walk, &mut w, rolls));
            // Past 2^53 a minute adds nothing; JS would loop forever there.
            if m + 1.0 == m {
                break;
            }
            m += 1.0;
        }
    }
    let s = &mut body.survival;
    if end > s.last_minute.unwrap_or(f64::NEG_INFINITY) {
        s.last_minute = Some(end);
    }
    let cold_over = match s.other.get("outColdUntil") {
        Some(Value::Null) => 0.0 <= end,
        Some(v) => sv::number_of(v) <= end,
        None => false,
    };
    if cold_over {
        s.other.shift_remove("outColdUntil");
    }
    temp
}
