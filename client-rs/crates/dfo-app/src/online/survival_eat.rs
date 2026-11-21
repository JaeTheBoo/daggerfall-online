//! Climates & Calories online (src/systems/survival/switch.js, items.js `eatFood`): the player's own tier read from the
//! settings (`pref:survival`; online each player picks their own), and a meal eaten against the save's survival record:
//! refused when putrid or not hungry, else the hunger and thirst eased, the item taken, and a raw or spoiled meal's
//! sickness rolled (food.js `sickenFromMeal` through diseases.js `inflictDisease`).

use serde_json::{json, Value};

use dfo_travel::survival::{self as sv, CarriedItem, Eat, Sick, SurvivalRules};

/// The stored setting as switch.js reads it: `false` (Off) or a tier's name; unset is the default.
pub fn stored_of(pref: Option<&str>) -> Option<Value> {
    match pref {
        None => None,
        Some("false") => Some(Value::Bool(false)),
        Some(s) => Some(json!(s)),
    }
}

/// items.js `SURVIVAL_USE_TEXT`'s meal lines.
pub mod text {
    pub fn ate(name: &str) -> String {
        format!("You eat the {name}.")
    }
    pub fn feel(feel: &str) -> String {
        format!("You feel {feel} by the meal.")
    }
    pub fn not_hungry(name: &str) -> String {
        format!("You are not hungry enough to eat the {name} right now.")
    }
    pub fn putrid(name: &str) -> String {
        format!("This {name} is too disgusting to force down.")
    }
    pub const RATIONS: &str = "You eat some rations.";
    pub const EMPTY_SACK: &str = "You empty your sack of rations.";
}

/// spellcast.js `savingThrow(2, EFFECT_FLAGS.Disease, target, 0, rolls)`: the percent of a disease that lands.
fn disease_save(entity: &Value, rolls: &mut dyn FnMut() -> f64) -> f64 {
    use dfo_rulese::scenes::stats_resist::{self as sr, SaveTarget, Tolerances};
    let el = 2;
    let fl = 64;
    let effects = entity.get("activeEffects").and_then(Value::as_array).cloned().unwrap_or_default();
    let resist = sr::elemental_resistance_chance(&effects, el).as_f64().unwrap_or(0.0);
    if resist > 0.0 && (rolls() * 100.0).floor() < resist {
        return 0.0;
    }
    let n = |v: &Value, k: &str| v.get(k).and_then(Value::as_i64).unwrap_or(0);
    let tol = |v: &Value| Tolerances {
        resistance: n(v, "resistanceFlags"),
        immunity: n(v, "immunityFlags"),
        low_tolerance: n(v, "lowToleranceFlags"),
        critical_weakness: n(v, "criticalWeaknessFlags"),
    };
    let race = entity.get("raceTemplate").filter(|r| r.is_object()).map(tol).or_else(|| {
        let r = entity.get("raceId").and_then(Value::as_u64).and_then(|i| dfo_sheet::races::race_by_id(i as u8));
        let r = r.or_else(|| entity.get("race").and_then(Value::as_str).and_then(dfo_sheet::races::race_by_key));
        r.map(|r| Tolerances {
            resistance: i64::from(r.resistance_flags),
            immunity: i64::from(r.immunity_flags),
            low_tolerance: i64::from(r.low_tolerance_flags),
            critical_weakness: i64::from(r.critical_weakness_flags),
        })
    });
    let me: dfo_sheet::Character = serde_json::from_value(entity.clone()).unwrap_or_default();
    let f = |k: &str| entity.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let t = SaveTarget {
        is_player: entity.get("isPlayer") == Some(&Value::Bool(true)),
        race,
        career: tol(entity.get("career").unwrap_or(&Value::Null)),
        bio_magic: f("biographyResistMagicMod"),
        bio_poison: f("biographyResistPoisonMod"),
        bio_disease: f("biographyResistDiseaseMod"),
        resist: entity
            .pointer("/_mods/resist")
            .and_then(Value::as_object)
            .map(|r| r.iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(0.0))).collect())
            .unwrap_or_default(),
        willpower: dfo_sheet::stats::live_stat(&me, dfo_sheet::Stat::Willpower),
        active_effects: effects,
    };
    let (immune, saving) = sr::saving_chance(el, fl, &t, 0.0, 0.0);
    if immune {
        return 0.0;
    }
    let roll = 1.0 + (rolls() * 100.0).floor();
    let percent = if roll <= saving {
        if saving - 20.0 <= roll {
            100.0 - 5.0 * (saving - roll)
        } else {
            0.0
        }
    } else {
        100.0
    };
    percent.clamp(0.0, 100.0)
}

/// spellcast.js `careerTolerance(career, flag)`.
fn career_tolerance(career: &Value, flag: i64) -> &'static str {
    let has = |k: &str| career.get(k).and_then(Value::as_i64).unwrap_or(0) & flag == flag;
    if has("resistanceFlags") {
        "Resistant"
    } else if has("immunityFlags") {
        "Immune"
    } else if has("lowToleranceFlags") {
        "LowTolerance"
    } else if has("criticalWeaknessFlags") {
        "CriticalWeakness"
    } else {
        "Normal"
    }
}

/// effects.js `isEntityImmuneToDisease`: a career's immunity, a vampire's or werebeast's override, or a race immune
/// to disease unless the career is weak to it.
pub fn immune_to_disease(e: &Value) -> bool {
    const DISEASE: i64 = 64;
    let career = e.get("career").unwrap_or(&Value::Null);
    if career_tolerance(career, DISEASE) == "Immune" {
        return true;
    }
    let truthy = |v: Option<&Value>| v.is_some_and(|v| !v.is_null() && v != &Value::Bool(false));
    let o = e.get("racialOverride");
    if (truthy(o) && !truthy(o.and_then(|o| o.get("ended")))) || truthy(e.get("racialOverridePending")) {
        return true;
    }
    if e.get("isPlayer") == Some(&Value::Bool(true)) {
        let flags = e
            .get("raceTemplate")
            .filter(|r| !r.is_null())
            .map(|r| r.get("immunityFlags").and_then(Value::as_i64).unwrap_or(0))
            .or_else(|| {
                let r = e.get("raceId").and_then(Value::as_u64).and_then(|i| dfo_sheet::races::race_by_id(i as u8));
                let r = r.or_else(|| e.get("race").and_then(Value::as_str).and_then(dfo_sheet::races::race_by_key));
                r.map(|r| i64::from(r.immunity_flags))
            });
        if flags.unwrap_or(0) & DISEASE != 0 {
            let t = career_tolerance(career, DISEASE);
            return t != "LowTolerance" && t != "CriticalWeakness";
        }
    }
    false
}

/// items.js `eatFood(item, collection, { entity, now, rolls, currentDay, inflict, rules })` with the arc on: `None` for
/// an item that is no food; else `{ kind, text, satiety?, sick? }`. `at` is where the item stands in `collection`.
pub fn eat_food(
    item: &Value,
    collection: &mut Vec<Value>,
    at: Option<usize>,
    entity: Option<&mut Value>,
    now: f64,
    rolls: &mut dyn FnMut() -> f64,
    rules: &SurvivalRules,
) -> Option<Value> {
    let it: CarriedItem = serde_json::from_value(item.clone()).ok()?;
    sv::food_of(&it)?;
    let mut entity = entity;
    let s = match entity.as_deref() {
        Some(e) => sv::survival_of(e.get("survival").unwrap_or(&Value::Null), now),
        None => sv::Survival { last_ate: now - 10000.0, ..sv::new_survival(now) },
    };
    let luck = entity.as_deref().and_then(|e| e.pointer("/stats/luck")).and_then(Value::as_f64).unwrap_or(50.0);
    let name = sv::food_name(&it);
    let roll = rolls();
    let (last_ate, satiety, thirst_relief, sick) = match sv::eat_law(&it, Some(s.last_ate), now, luck, roll, rules) {
        Eat::Refused("putrid") => return Some(json!({ "kind": "notEaten", "text": text::putrid(&name) })),
        Eat::Refused("not hungry") => return Some(json!({ "kind": "notEaten", "text": text::not_hungry(&name) })),
        Eat::Refused(_) => return Some(json!({ "kind": "notEaten", "text": "Nothing happens." })),
        Eat::Ate { last_ate, satiety, thirst_relief, sick } => (last_ate, satiety, thirst_relief, sick),
    };
    if let Some(e) = entity.as_deref_mut() {
        let mut s = s;
        s.last_ate = last_ate;
        s.thirst = (s.thirst - thirst_relief).max(0.0);
        e["survival"] = serde_json::to_value(&s).unwrap_or(Value::Null);
    }
    let stack = item.get("stackCount").and_then(Value::as_f64).unwrap_or(1.0);
    let mut gone = false;
    if let Some(i) = at.filter(|i| *i < collection.len()) {
        if stack > 1.0 {
            collection[i]["stackCount"] = json!(stack - 1.0);
        } else {
            collection.remove(i);
            gone = true;
        }
    }
    let sick_word = sick.map(|s| if s == Sick::Foul { "foul" } else { "mild" });
    if let (Some(e), Some(s)) = (entity, sick) {
        let list: &[i64] = if s == Sick::Foul { &sv::FOUL_MEAL_DISEASES } else { &sv::MILD_MEAL_DISEASES };
        let day = (now / 1440.0).trunc();
        let mut save = |t: &Value, r: &mut dyn FnMut() -> f64| disease_save(t, r);
        let immune = immune_to_disease(e);
        dfo_sysa::diseases::inflict_disease(e, list, day, rolls, &mut save, immune);
    }
    let rations = it.template_index == sv::template::RATIONS;
    let line = if rations {
        if gone {
            format!("{} {}", text::RATIONS, text::EMPTY_SACK)
        } else {
            text::RATIONS.to_string()
        }
    } else {
        let feel = match sick {
            Some(Sick::Foul) => "disgusted",
            Some(Sick::Mild) => "nauseated",
            None => "invigorated",
        };
        format!("{} {}", text::ate(&name), text::feel(feel))
    };
    Some(json!({ "kind": "ate", "text": line, "satiety": satiety, "sick": sick_word }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bread() -> Value {
        let t = (0..700)
            .find(|t| sv::food_of_template(*t).is_some_and(|f| !f.raw) && *t != sv::template::RATIONS)
            .expect("a food");
        json!({ "templateIndex": t, "group": "UselessItems2", "stackCount": 1 })
    }

    #[test]
    fn a_meal_is_eaten_when_hungry_and_refused_when_not() {
        let rules = sv::rules_for_tier("casual").expect("casual");
        let item = bread();
        let mut pack = vec![item.clone()];
        let mut me = json!({ "isPlayer": true, "survival": { "lastAte": 0 } });
        let out = eat_food(&item, &mut pack, Some(0), Some(&mut me), 5000.0, &mut || 0.5, &rules).expect("food");
        assert_eq!(out["kind"], "ate", "{out}");
        assert!(out["text"].as_str().unwrap().ends_with("You feel invigorated by the meal."));
        assert!(pack.is_empty());
        let mut pack = vec![item.clone()];
        me["survival"]["lastAte"] = json!(5000.0);
        let again = eat_food(&item, &mut pack, Some(0), Some(&mut me), 5000.0, &mut || 0.5, &rules).expect("food");
        assert_eq!(again["kind"], "notEaten");
        assert_eq!(pack.len(), 1);
        assert_eq!(stored_of(Some("false")), Some(Value::Bool(false)));
        assert!(immune_to_disease(&json!({ "racialOverride": { "kind": "vampire" } })));
        assert!(!immune_to_disease(&json!({ "racialOverride": { "ended": true } })));
        assert!(immune_to_disease(&json!({ "career": { "immunityFlags": 64 } })));
    }
}
