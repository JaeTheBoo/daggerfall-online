//! Port of `src/systems/infection.js`: vampirism and lycanthropy as permanent diseases, their two day gates, the
//! cancels, the clan of a region and the cemetery pick. The strain keys are `dfo_sysa::diseases`' own (the monster
//! hit's rider names them); the disease values come from there too. Left out: `deployInfection`,
//! `setRacialCurseDeployer`, `setInfectionHost` and `runInfections`, the host's wiring that pushes the videos and
//! mints the curses (`src/systems/curses/`).
//!
//! CLIENT-DECIDES: the page starts an infection from a monster's hit (`src/systems/infection.js:195` startInfection,
//! called at `src/systems/diseases.js:425`, `:440`, `:458`) and times its dream and its turn on its own day clock
//! (`:235` infectionStep, `:390` runInfections). The forms and powers follow from the page's word.
//!
//! The entity and its entries are JSON as the save carries them. Where the JS would throw (an `activeEffects` that
//! is no array, a null entry) the port reads no infection.

use dfo_sheet::jsval::value_to_js_string;
use dfo_sysa::diseases::{COMPLETED_DISEASE_VALUE, PERMANENT_DISEASE_VALUE};
pub use dfo_sysa::diseases::{INFECTION_VAMPIRISM, INFECTION_WEREBOAR, INFECTION_WEREWOLF};
use dfo_sysa::js::{to_number, truthy};
use dfo_travel::clock::{DUSK_HOUR, SECONDS_PER_WEEK};
use serde_json::{json, Value};

/// `LYCANTHROPY_TYPES`.
pub const LYCANTHROPY_NONE: f64 = 0.0;
pub const LYCANTHROPY_WEREWOLF: f64 = 1.0;
pub const LYCANTHROPY_WEREBOAR: f64 = 2.0;

/// `VAMPIRE_CLANS`: the values are the clan factions' own ids.
pub const VAMPIRE_CLANS: [(&str, f64); 10] = [
    ("None", 0.0),
    ("Vraseth", 150.0),
    ("Haarvenu", 151.0),
    ("Thrafey", 152.0),
    ("Lyrezi", 153.0),
    ("Montalion", 154.0),
    ("Khulari", 155.0),
    ("Garlythi", 156.0),
    ("Anthotis", 157.0),
    ("Selenu", 158.0),
];
const LYREZI: f64 = 153.0;

/// The videos each stage plays, and "Death is not eternal".
pub const LYCANTHROPY_DREAM_VIDEO: &str = "ANIM0002.VID";
pub const VAMPIRE_DREAM_VIDEO: &str = "ANIM0004.VID";
pub const VAMPIRE_DEATH_VIDEO: &str = "ANIM0012.VID";
pub const DEATH_IS_NOT_ETERNAL_TEXT_ID: f64 = 401.0;

/// The two gates: the dream after one full day, the turn on the fourth.
pub const DREAM_AFTER_DAYS: f64 = 0.0;
pub const TURN_AFTER_DAYS: f64 = 3.0;

/// `DUNGEON_TYPES.Cemetery`.
const CEMETERY: f64 = 18.0;

/// `LYCANTHROPY_OF[key]`.
pub fn lycanthropy_of(key: &str) -> Option<f64> {
    match key {
        INFECTION_WEREWOLF => Some(LYCANTHROPY_WEREWOLF),
        INFECTION_WEREBOAR => Some(LYCANTHROPY_WEREBOAR),
        _ => None,
    }
}

/// `key in LYCANTHROPY_OF`. The JS `in` also finds the names every object inherits.
pub fn is_lycanthropy_infection(key: &str) -> bool {
    const INHERITED: [&str; 12] = [
        "constructor",
        "hasOwnProperty",
        "isPrototypeOf",
        "propertyIsEnumerable",
        "toLocaleString",
        "toString",
        "valueOf",
        "__proto__",
        "__defineGetter__",
        "__defineSetter__",
        "__lookupGetter__",
        "__lookupSetter__",
    ];
    lycanthropy_of(key).is_some() || INHERITED.contains(&key)
}

/// `vampireClanForFaction(regionFaction)`: the region's `vam` clan, Lyrezi when it names none.
pub fn vampire_clan_for_faction(region_faction: &Value) -> f64 {
    region_faction
        .get("vam")
        .and_then(Value::as_f64)
        .filter(|v| VAMPIRE_CLANS[1..].iter().any(|(_, id)| id == v))
        .unwrap_or(LYREZI)
}

/// `createInfection(key, { day, regionIndex })`: the disease entry an infection is.
pub fn create_infection(key: &str, day: f64, region_index: f64) -> Value {
    json!({
        "kind": "disease", "permanent": true, "infection": key, "disease": null,
        "daysOfSymptomsLeft": PERMANENT_DISEASE_VALUE, "statMods": {}, "startingDay": day,
        "dreamScheduled": false, "dreamPlayed": false, "deathScheduled": false, "deployed": false,
        "regionIndex": region_index,
    })
}

fn is_live(a: &Value) -> bool {
    a.get("infection").is_some_and(truthy) && !a.get("ended").is_some_and(truthy)
}

/// `liveInfections(entity)`: every live infection entry.
pub fn live_infections(entity: &Value) -> Vec<&Value> {
    let list = entity.get("activeEffects").and_then(Value::as_array);
    list.map_or(Vec::new(), |l| l.iter().filter(|a| is_live(a)).collect())
}

/// `liveInfection(entity)`: the first live infection entry.
pub fn live_infection(entity: &Value) -> Option<&Value> {
    live_infections(entity).into_iter().next()
}

/// `infectionAccepted(entity, key)`: whether an incoming infection takes hold. A racial override cancels it, the
/// same infection twice does not restart the clock, and the two lycanthropy strains cancel each other.
pub fn infection_accepted(entity: &Value, key: &str) -> bool {
    let set = |k: &str| entity.get(k).is_some_and(truthy);
    if set("racialOverride") || set("racialOverridePending") {
        return false;
    }
    if entity.get("activeEffects").is_some_and(|l| !l.is_null() && !l.is_array()) {
        return false;
    }
    let live = live_infections(entity);
    if live.iter().any(|a| a.get("infection").and_then(Value::as_str) == Some(key)) {
        return false;
    }
    let lycan = |a: &&Value| a.get("infection").is_some_and(|k| is_lycanthropy_infection(&value_to_js_string(k)));
    !(is_lycanthropy_infection(key) && live.iter().any(lycan))
}

/// `startInfection(target, key, { day, regionIndex })`: the entry pushed onto a player of level 2 or more, or
/// `None` when it does not take.
pub fn start_infection(target: &mut Value, key: &str, day: f64, region_index: f64) -> Option<Value> {
    if !target.get("isPlayer").is_some_and(truthy) {
        return None;
    }
    let level = match target.get("level") {
        None | Some(Value::Null) => 0.0,
        v => to_number(v),
    };
    if level < 2.0 || !infection_accepted(target, key) {
        return None;
    }
    let entry = create_infection(key, day, region_index);
    let obj = target.as_object_mut()?;
    let list = obj.entry("activeEffects").or_insert(Value::Null);
    if !truthy(list) {
        *list = json!([]);
    }
    list.as_array_mut()?.push(entry.clone());
    Some(entry)
}

/// What a day's step asks the host to do.
#[derive(Clone, Debug, PartialEq)]
pub enum InfectionStep {
    Idle,
    /// Push the warning dream.
    Dream(&'static str),
    /// Push vampirism's fake death; the turn hangs off its close.
    Death(&'static str),
    /// Lycanthropy's turn, here in the tick.
    Deploy,
}

impl InfectionStep {
    /// The JS answer's `kind`.
    pub fn kind(&self) -> &'static str {
        match self {
            InfectionStep::Idle => "idle",
            InfectionStep::Dream(_) => "dream",
            InfectionStep::Death(_) => "death",
            InfectionStep::Deploy => "deploy",
        }
    }

    /// The JS answer's `video`.
    pub fn video(&self) -> Option<&'static str> {
        match self {
            InfectionStep::Dream(v) | InfectionStep::Death(v) => Some(v),
            _ => None,
        }
    }
}

/// `infectionStep(entry, currentDay)`: the dream after a full day, then (once the dream played) the turn on the
/// fourth. On the tick that schedules the dream nothing else happens.
pub fn infection_step(entry: &Value, current_day: f64) -> InfectionStep {
    let flag = |k: &str| entry.get(k).is_some_and(truthy);
    if !truthy(entry) || flag("ended") {
        return InfectionStep::Idle;
    }
    if entry.get("daysOfSymptomsLeft").and_then(Value::as_f64) == Some(COMPLETED_DISEASE_VALUE) {
        return InfectionStep::Idle;
    }
    let days_past = current_day - to_number(entry.get("startingDay"));
    let vampire = entry.get("infection").and_then(Value::as_str) == Some(INFECTION_VAMPIRISM);
    if days_past > DREAM_AFTER_DAYS && !flag("dreamScheduled") && !flag("dreamPlayed") {
        return InfectionStep::Dream(if vampire { VAMPIRE_DREAM_VIDEO } else { LYCANTHROPY_DREAM_VIDEO });
    }
    if days_past > TURN_AFTER_DAYS && flag("dreamPlayed") {
        if vampire {
            if !flag("deathScheduled") {
                return InfectionStep::Death(VAMPIRE_DEATH_VIDEO);
            }
        } else if !flag("deployed") {
            return InfectionStep::Deploy;
        }
    }
    InfectionStep::Idle
}

/// `markDreamPlayed(entry)`: the dream's close.
pub fn mark_dream_played(entry: &mut Value) {
    if let Some(o) = entry.as_object_mut() {
        o.insert("dreamPlayed".into(), Value::Bool(true));
    }
}

/// `randomCemeteryLocationIndex(mapTable, roll)`: one of the region's cemetery rows, picked uniformly.
pub fn random_cemetery_location_index(map_table: &Value, roll: &mut dyn FnMut() -> f64) -> Option<usize> {
    let rows = map_table.as_array()?;
    let found: Vec<usize> =
        (0..rows.len()).filter(|&i| rows[i].get("dungeonType").and_then(Value::as_f64) == Some(CEMETERY)).collect();
    if found.is_empty() {
        return None;
    }
    let n = found.len() as f64;
    let at = (roll() * n).floor();
    // a roll below 0 or NaN picks no row (the JS reads `undefined`)
    if at.is_nan() || at < 0.0 {
        return None;
    }
    found.get(at.min(n - 1.0) as usize).copied()
}

/// `vampireTurnRaiseSeconds(hour)`: two weeks plus the signed hours to one past dusk.
pub fn vampire_turn_raise_seconds(hour: f64) -> f64 {
    2.0 * SECONDS_PER_WEEK + (DUSK_HOUR + 1.0 - hour) * 3600.0
}
