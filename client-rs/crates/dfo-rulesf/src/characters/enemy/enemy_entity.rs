//! A foe's entity as it is minted (`src/characters/enemy/enemyEntity.js`, DFU EnemyEntity.SetEnemyCareer):
//! `makeEnemyEntity`, `rollEnemyClassMaxHealth`, `applyProgressionScaling` and `KNIGHT_CITYWATCH_ID`.
//! `skillsLevel` is dfo-actors `combat::stats::skills_level`.
//!
//! Left out: the career loads (`loadMonsterCareer`, `loadClassCareer`, `loadEnemyCareer`) read MONSTER.BSA and
//! CLASSnn.CFG, which the host hands in as the career's record. The mint-row editors (`registerMintRowEditor`), Meaner
//! Monsters and the PCAAO edit change the basics row before the mint: the host hands the row already edited (dfo-actors
//! `enemy::meaner`). `enemyLootSpawned` is a listener list.
//!
//! The JS client mints the foes it hosts (outside the game server's reach), so their health roll is the client's.

use serde_json::{json, Map, Value};

use dfo_actors::combat::stats::skills_level;
use dfo_sheet::softcap::{effective_skill, SKILL_HARD_CAP, SKILL_SOFT_CAP};

/// `KNIGHT_CITYWATCH_ID` (src/characters/mobile/mobileTypes.js Knight_CityWatch): the city watch, minted a few levels above the player.
pub const KNIGHT_CITYWATCH_ID: i64 = 146;

/// A JS number read off a value: missing is `undefined` (NaN), null is 0.
fn n(v: Option<&Value>) -> f64 {
    match v {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(x)) => x.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => dfo_items::js::string_to_number(s),
        Some(_) => f64::NAN,
    }
}

/// `v ?? d`: the value unless it is missing or null.
fn or(v: Option<&Value>, d: f64) -> f64 {
    match v {
        None | Some(Value::Null) => d,
        v => n(v),
    }
}

/// `src/characters/enemy/enemyBasics.js enemyEntityType(id)`: "monster" (0..42), "class" (128..146), or a custom enemy's kind, which the
/// host names (`custom_is_class`, from the mod's career templates).
pub fn enemy_entity_type(id: i64, custom_is_class: Option<bool>) -> Option<&'static str> {
    match id {
        0..=42 => Some("monster"),
        128..=146 => Some("class"),
        _ => custom_is_class.map(|c| if c { "class" } else { "monster" }),
    }
}

/// `src/characters/enemy/enemyBasics.js enemyCareerIndex(id)`: a custom enemy's own id, a class's id less 128, else the id.
pub fn enemy_career_index(id: i64, custom_is_class: Option<bool>) -> i64 {
    if custom_is_class.is_some() {
        id
    } else if enemy_entity_type(id, None) == Some("class") {
        id - 128
    } else {
        id
    }
}

/// `rollEnemyClassMaxHealth(level, hitPointsPerLevel, rollFn)`: 10, plus `Range(1, hpPerLevel + 1)` a level.
pub fn roll_enemy_class_max_health(level: f64, hit_points_per_level: f64, roll: &mut dyn FnMut() -> f64) -> f64 {
    let mut max_health = 10.0;
    let mut i = 0.0;
    while i < level {
        max_health += 1.0 + (roll() * hit_points_per_level).floor();
        i += 1.0;
    }
    max_health
}

/// `src/systems/skillSoftcap.js rawSkillForEffective(target)`: the least raw value whose effective value reaches the target.
pub fn raw_skill_for_effective(target: f64) -> f64 {
    if target.is_nan() || target <= SKILL_SOFT_CAP {
        return dfo_js::max(0.0, dfo_js::round(target));
    }
    let mut v = SKILL_SOFT_CAP;
    while v <= SKILL_HARD_CAP {
        if effective_skill(v) >= target {
            return v;
        }
        v += 1.0;
    }
    SKILL_HARD_CAP
}

/// `applyProgressionScaling(entity, scaling)`: a foe grown to the place and the player (skills, health, damage, the
/// challenge level) in place. Either missing leaves the entity as it is. A NaN the JS keeps
/// (a scaling without `skillGain` or `healthMult`) is written as JSON null.
pub fn apply_progression_scaling(entity: &mut Value, scaling: &Value) {
    let (Some(e), Some(s)) = (entity.as_object_mut(), scaling.as_object()) else {
        return;
    };
    if let Some(Value::Number(sk)) = e.get("skills") {
        let sk = sk.as_f64().unwrap_or(0.0);
        e.insert("skills".into(), json!(raw_skill_for_effective(effective_skill(sk) + n(s.get("skillGain")))));
    }
    let max_health = dfo_js::max(1.0, dfo_js::round(n(e.get("maxHealth")) * n(s.get("healthMult"))));
    e.insert("maxHealth".into(), json!(max_health));
    e.insert("health".into(), json!(max_health));
    let hero_health = n(s.get("heroHealth"));
    if hero_health > 1.0 {
        let hm = or(e.get("healthMult"), 1.0) * hero_health;
        e.insert("healthMult".into(), json!(hm));
    }
    let ds = match e.get("damageScale").and_then(Value::as_f64) {
        Some(x) if x.is_finite() => x,
        _ => 1.0,
    };
    e.insert("damageScale".into(), json!(ds * n(s.get("damageMult"))));
    e.insert("challengeLevel".into(), json!(or(e.get("level"), 1.0) + n(s.get("challengeLevels"))));
    let mut p = Map::new();
    for k in ["share", "veteran"] {
        if let Some(v) = s.get(k) {
            p.insert(k.into(), v.clone());
        }
    }
    p.insert("place".into(), json!(or(s.get("place"), 0.0)));
    if let Some(v) = s.get("edge") {
        p.insert("edge".into(), v.clone());
    }
    p.insert("hero".into(), json!({"damage": or(s.get("heroDamage"), 1.0), "health": or(s.get("heroHealth"), 1.0)}));
    e.insert("progression".into(), Value::Object(p));
}

const STATS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// `makeEnemyEntity(mobileType, basics, career, playerLevel, rollFn, { exactLevel })`: the entity a foe is minted as.
/// `basics` is the edited row (see the module doc); `custom_is_class` names a custom enemy's kind. A class foe needs its
/// career (the JS throws without one): None then.
pub fn make_enemy_entity(
    mobile_type: i64,
    basics: &Value,
    career: Option<&Value>,
    player_level: f64,
    roll: &mut dyn FnMut() -> f64,
    exact_level: bool,
    custom_is_class: Option<bool>,
) -> Option<Value> {
    let is_class = enemy_entity_type(mobile_type, custom_is_class) == Some("class");
    let career = career.filter(|c| !c.is_null());
    let mut stats = Map::new();
    for k in STATS {
        match career {
            Some(c) => {
                if let Some(v) = c.get(k) {
                    stats.insert(k.into(), v.clone());
                }
            }
            None => {
                stats.insert(k.into(), json!(50));
            }
        }
    }
    let (level, max_health, live_speed, armor);
    if is_class {
        let c = career?;
        let mut l = player_level;
        if mobile_type == KNIGHT_CITYWATCH_ID && !exact_level {
            l += 3.0 + (roll() * 4.0).floor();
        }
        level = json!(l);
        max_health = roll_enemy_class_max_health(l, n(c.get("hitPointsPerLevel")), roll);
        live_speed = c.get("speed").cloned().unwrap_or(Value::Null);
        armor = 0.0;
    } else {
        level = basics.get("level").cloned().unwrap_or(Value::Null);
        let (lo, hi) = (n(basics.get("minHealth")), n(basics.get("maxHealth")));
        max_health = lo + (roll() * (hi + 1.0 - lo)).floor();
        live_speed = match career {
            Some(c) => c.get("speed").cloned().unwrap_or(Value::Null),
            None => json!(50),
        };
        armor = or(basics.get("armorValue"), 0.0) * 5.0;
    }
    let lv = n(Some(&level));
    let mut e = Map::new();
    e.insert("mobileType".into(), json!(mobile_type));
    e.insert("isClass".into(), json!(is_class));
    e.insert("isPlayer".into(), json!(false));
    e.insert("careerIndex".into(), json!(enemy_career_index(mobile_type, custom_is_class)));
    e.insert("level".into(), level);
    e.insert("maxHealth".into(), json!(max_health));
    e.insert("health".into(), json!(max_health));
    e.insert("liveSpeed".into(), live_speed);
    e.insert("armor".into(), json!(armor));
    let av = if is_class { 100.0 } else { armor };
    e.insert("armorValues".into(), Value::Array(vec![json!(av); 7]));
    e.insert("skills".into(), json!(skills_level(lv)));
    e.insert("basics".into(), basics.clone());
    let fatigue = (n(stats.get("strength")) + n(stats.get("endurance"))) * 64.0;
    e.insert("stats".into(), Value::Object(stats));
    e.insert("fatigue".into(), json!(fatigue));
    e.insert("career".into(), career.cloned().unwrap_or(Value::Null));
    match career {
        Some(c) => {
            if let Some(v) = c.get("attackModifierFlags") {
                e.insert("attackModifierFlags".into(), v.clone());
            }
        }
        None => {
            e.insert("attackModifierFlags".into(), Value::Null);
        }
    }
    if let Some(v) = basics.get("minMetalToHit") {
        e.insert("minMetalToHit".into(), v.clone());
    }
    let team = match basics.get("team") {
        None | Some(Value::Null) => json!("PlayerEnemy"),
        Some(t) => t.clone(),
    };
    e.insert("team".into(), team.clone());
    e.insert("mobileTeam".into(), team);
    if let Some(v) = basics.get("affinity") {
        e.insert("affinity".into(), v.clone());
    }
    if is_class {
        if let Some(v) = career.and_then(|c| c.get("name")) {
            e.insert("name".into(), v.clone());
        }
    }
    Some(Value::Object(e))
}
