//! The custom-class builder's laws: `src/systems/customClass.js` - the bands (HP_DEFAULT, DIFFICULTY_MIN/MAX,
//! FREE_EDIT_MIN/MAX, STAT_DEFAULT), the difficulty tally (difficultyPoints, advancementMultiplier, daggerFraction),
//! the skill pickers' list (availableSkills), the career built (buildCustomCareer), the biography's class
//! (classAffinityIndex), the help topics (HELP_TOPICS), the reputation window (REP_GROUPS, REP_MAX, repStep,
//! roundNearestBarHeight, repClick, repPointsToDistribute) and the class file (customClassDoc,
//! parseCustomClassDoc). The special windows' gates the file's reader passes picks through (`src/systems/
//! src/systems/specialAdvantages.js` ADVANTAGE_KEYS, DISADVANTAGE_KEYS, secondaryListFor, ONLY_ONE_KEYS, MAX_ITEMS, DIFFICULTY,
//! advDisAdjustment, totalAdjust, cannotAdd) are here too: no crate had them.
//!
//! Already ported elsewhere: HP_MIN and HP_MAX in dfo-sheet `level`; DAGGER_Y_* and daggerY, and the rep bar's
//! geometry and colours, in dfo-ui-social `chargen_art`; customSpellSetIndex in dfo-rulesd `chargen_apply`. Left out:
//! tickDaggerTrails and DAGGER_TRAIL_LINGER_S (the dagger's fading trail is drawing).

use dfo_motor::jsmath;
use dfo_sheet::skills::{SKILL_COUNT, SKILL_NAMES_EN};
use serde_json::{json, Map, Value};
use std::sync::LazyLock;

/// `HP_DEFAULT`, `DIFFICULTY_MIN`, `DIFFICULTY_MAX`.
pub const HP_DEFAULT: f64 = 8.0;
pub const DIFFICULTY_MIN: f64 = -12.0;
pub const DIFFICULTY_MAX: f64 = 40.0;
/// `FREE_EDIT_MIN`, `FREE_EDIT_MAX`, `STAT_DEFAULT`.
pub const FREE_EDIT_MIN: i64 = 10;
pub const FREE_EDIT_MAX: i64 = 75;
pub const STAT_DEFAULT: i64 = 50;
const HP_MIN: i64 = dfo_sheet::level::HP_MIN as i64;
const HP_MAX: i64 = dfo_sheet::level::HP_MAX as i64;

/// `difficultyPoints(hp, advantageAdjust, disadvantageAdjust)`: +1 a point of HP above the default, -2 below.
pub fn difficulty_points(hp: f64, advantage_adjust: f64, disadvantage_adjust: f64) -> f64 {
    let base = if hp >= HP_DEFAULT { hp - HP_DEFAULT } else { -(2.0 * (HP_DEFAULT - hp)) };
    base + advantage_adjust + disadvantage_adjust
}

/// `advancementMultiplier(points)`.
pub fn advancement_multiplier(points: f64) -> f64 {
    0.3 + (2.7 * (points + 12.0)) / 52.0
}

/// `daggerFraction(points)`: the dagger's place on its track, 0 at the bottom (easiest) to 1 at the top (daggerY's
/// truncation and lopsided scale kept).
pub fn dagger_fraction(points: f64) -> f64 {
    let (min, max, def) = (46.0, 186.0, 115.0);
    let y = if points >= 0.0 {
        jsmath::max(min, (def - 37.0 * (points / 40.0)).trunc())
    } else {
        jsmath::min(max, (def + 41.0 * (-points / 12.0)).trunc())
    };
    (max - y) / (max - min)
}

/// `availableSkills(assigned)`: every skill not assigned yet, by name as the picker lists them.
pub fn available_skills(assigned: &[Option<usize>]) -> Vec<usize> {
    let mut out: Vec<usize> = (0..SKILL_COUNT).filter(|id| !assigned.contains(&Some(*id))).collect();
    out.sort_by(|a, b| dfo_arena::arena::js::locale_cmp(SKILL_NAMES_EN[*a], SKILL_NAMES_EN[*b]));
    out
}

fn skills_json(s: &[Option<usize>]) -> Value {
    json!(s)
}

/// `buildCustomCareer({ name, hp, skills, stats, points })`: the career a built class carries (the raw CLASS.CFG
/// shape the readers take). `stats` in [STAT_KEYS] order; `points` the full tally (None: the HP alone).
pub fn build_custom_career(
    name: &str,
    hp: f64,
    skills: &[Option<usize>],
    stats: &[f64; 8],
    points: Option<f64>,
) -> Value {
    let part = |a: usize, b: usize| skills_json(skills.get(a.min(skills.len())..b.min(skills.len())).unwrap_or(&[]));
    let mut c = json!({
        "resistanceFlags": 0,
        "immunityFlags": 0,
        "lowToleranceFlags": 0,
        "criticalWeaknessFlags": 0,
        "abilityFlagsAndSpellPointsBitfield": 20 << 8,
        "rapidHealing": 0,
        "regeneration": 0,
        "unknown1": 0,
        "spellAbsorptionFlags": 0,
        "attackModifierFlags": 0,
        "forbiddenMaterialsFlags": 0,
        "weaponArmorShieldsBitfield": 0,
        "primarySkills": part(0, 3),
        "majorSkills": part(3, 6),
        "minorSkills": part(6, 12),
        "name": name,
        "hitPointsPerLevel": hp,
        "advancementMultiplier": advancement_multiplier(points.unwrap_or_else(|| difficulty_points(hp, 0.0, 0.0))),
    });
    if let Some(o) = c.as_object_mut() {
        for (k, v) in STAT_KEYS.iter().zip(stats) {
            o.insert((*k).into(), json!(v));
        }
    }
    c
}

/// `classAffinityIndex(customSkills, careers)`: the standard class (each its twelve skills) sharing most of the
/// custom class's skills; ties keep the first.
pub fn class_affinity_index(custom: &[Option<i64>], careers: &[Vec<i64>]) -> usize {
    let (mut high, mut at) = (0, 0);
    for (i, c) in careers.iter().enumerate() {
        let n = custom.iter().filter(|s| s.is_some_and(|s| c.contains(&s))).count();
        if n > high {
            high = n;
            at = i;
        }
    }
    at
}

/// `HELP_TOPICS`: the help picker's topics - (DFU key, English title, TEXT.RSC id).
pub const HELP_TOPICS: [(&str, &str, u32); 8] = [
    ("helpAttributes", "Attributes", 2402),
    ("helpClassName", "Class Name", 2401),
    ("helpGeneral", "General", 2400),
    ("helpReputations", "Reputations", 2406),
    ("helpSkillAdvancement", "Skill Advancement", 2407),
    ("helpSkills", "Skills", 2403),
    ("helpSpecialAdvantages", "Special Advantages", 2404),
    ("helpSpecialDisadvantages", "Special Disadvantages", 2405),
];

const REP_BAR_TOP: f64 = 24.0;
const REP_BAR_BOTTOM: f64 = 128.0;
/// `REP_BAR_MIDDLE`.
pub const REP_BAR_MIDDLE: f64 = 76.0;
/// `REP_GROUPS`.
pub const REP_GROUPS: [&str; 5] = ["merchants", "peasants", "scholars", "nobility", "underworld"];
/// `REP_MAX`: a group's reputation is -REP_MAX..REP_MAX.
pub const REP_MAX: i64 = 10;
/// The five reputations in REP_GROUPS order.
pub type Reps = [i64; 5];

/// `repStep(reps, group, dir)`: one step on a group's bar; None for a group the window does not have.
pub fn rep_step(reps: &Reps, group: &str, dir: f64) -> Option<i64> {
    let i = REP_GROUPS.iter().position(|g| *g == group)?;
    Some((reps[i] + if dir < 0.0 { -1 } else { 1 }).clamp(-REP_MAX, REP_MAX))
}

/// `roundNearestBarHeight(number)`: 5px steps, a remainder of 4 up and 1..3 down, at most 50.
pub fn round_nearest_bar_height(number: f64) -> f64 {
    let ret = if number % 5.0 > 3.0 { 5.0 * ((number + 4.0) / 5.0).trunc() } else { 5.0 * (number / 5.0).trunc() };
    if ret > 50.0 {
        50.0
    } else {
        ret
    }
}

/// `repClick(x, y)`: the group a click in the bar band picks and the value it sets; None outside the band.
pub fn rep_click(x: f64, y: f64) -> Option<(&'static str, f64)> {
    // A NaN y passes, as the JS's two compares let it.
    #[allow(clippy::manual_range_contains)]
    if y < REP_BAR_TOP || y > REP_BAR_BOTTOM {
        return None;
    }
    let group = REP_GROUPS[if x >= 134.0 {
        4
    } else if x >= 101.0 {
        3
    } else if x >= 68.0 {
        2
    } else if x >= 35.0 {
        1
    } else {
        0
    }];
    let h = round_nearest_bar_height((REP_BAR_MIDDLE - y).abs().trunc());
    let v = if y < REP_BAR_MIDDLE { 1.0 } else { -1.0 } * (h / 5.0);
    Some((group, if v == 0.0 || v.is_nan() { 0.0 } else { v }))
}

/// `repPointsToDistribute(reps)`: the negated sum, 0 when balanced.
pub fn rep_points_to_distribute(reps: &Reps) -> i64 {
    -reps.iter().sum::<i64>()
}

// ---- the special windows' gates (src/systems/specialAdvantages.js) ----

/// `ADVANTAGE_KEYS`, `DISADVANTAGE_KEYS`.
pub const ADVANTAGE_KEYS: [&str; 11] = [
    "acuteHearing",
    "adrenalineRush",
    "athleticism",
    "bonusToHit",
    "expertiseIn",
    "immunity",
    "increasedMagery",
    "rapidHealing",
    "regenerateHealth",
    "resistance",
    "spellAbsorption",
];
pub const DISADVANTAGE_KEYS: [&str; 11] = [
    "criticalWeakness",
    "damage",
    "darknessPoweredMagery",
    "forbiddenArmorType",
    "forbiddenMaterial",
    "forbiddenShieldTypes",
    "forbiddenWeaponry",
    "inabilityToRegen",
    "lightPoweredMagery",
    "lowTolerance",
    "phobia",
];
/// `ONLY_ONE_KEYS`, `MAX_ITEMS`.
pub const ONLY_ONE_KEYS: [&str; 3] = ["increasedMagery", "darknessPoweredMagery", "lightPoweredMagery"];
pub const MAX_ITEMS: usize = 7;

/// `secondaryListFor(primaryKey)`: the secondary window a pick opens; None for none.
pub fn secondary_list_for(primary: &str) -> Option<&'static [&'static str]> {
    Some(match primary {
        "bonusToHit" | "phobia" => &["animals", "daedra", "humanoid", "undead"],
        "expertiseIn" | "forbiddenWeaponry" => {
            &["axe", "bluntWeapon", "handToHand", "longBlade", "missileWeapon", "shortBlade"]
        }
        "immunity" | "resistance" | "criticalWeakness" | "lowTolerance" => {
            &["toDisease", "toFire", "toFrost", "toMagic", "toParalysis", "toPoison", "toShock"]
        }
        "increasedMagery" => {
            &["intInSpellPoints15", "intInSpellPoints175", "intInSpellPoints2", "intInSpellPoints3", "intInSpellPoints"]
        }
        "rapidHealing" | "spellAbsorption" => &["general", "inDarkness", "inLight"],
        "regenerateHealth" => &["general", "inDarkness", "inLight", "whileImmersed"],
        "damage" => &["fromHolyPlaces", "fromSunlight"],
        "darknessPoweredMagery" => &["lowerMagicAbilityDaylight", "unableToUseMagicInDaylight"],
        "lightPoweredMagery" => &["lowerMagicAbilityDarkness", "unableToUseMagicInDarkness"],
        "forbiddenArmorType" => &["chain", "leather", "plate"],
        "forbiddenMaterial" => {
            &["adamantium", "daedric", "dwarven", "ebony", "elven", "iron", "mithril", "orcish", "silver", "steel"]
        }
        "forbiddenShieldTypes" => &["buckler", "kiteShield", "roundShield", "towerShield"],
        _ => return None,
    })
}

/// `DIFFICULTY`: a pick's cost, keyed primary + secondary but for the secondary-blind primaries.
pub const DIFFICULTY: [(&str, i64); 50] = [
    ("acuteHearing", 1),
    ("adrenalineRush", 4),
    ("athleticism", 4),
    ("bonusToHitanimals", 6),
    ("bonusToHitdaedra", 3),
    ("bonusToHithumanoid", 6),
    ("bonusToHitundead", 6),
    ("expertiseIn", 2),
    ("immunity", 10),
    ("increasedMageryintInSpellPoints", 2),
    ("increasedMageryintInSpellPoints15", 4),
    ("increasedMageryintInSpellPoints175", 6),
    ("increasedMageryintInSpellPoints2", 8),
    ("increasedMageryintInSpellPoints3", 10),
    ("rapidHealinggeneral", 4),
    ("rapidHealinginDarkness", 3),
    ("rapidHealinginLight", 2),
    ("regenerateHealthgeneral", 14),
    ("regenerateHealthinDarkness", 10),
    ("regenerateHealthinLight", 6),
    ("regenerateHealthwhileImmersed", 2),
    ("resistance", 5),
    ("spellAbsorptiongeneral", 14),
    ("spellAbsorptioninDarkness", 12),
    ("spellAbsorptioninLight", 8),
    ("criticalWeakness", -14),
    ("damagefromHolyPlaces", -6),
    ("damagefromSunlight", -10),
    ("darknessPoweredMagerylowerMagicAbilityDaylight", -7),
    ("darknessPoweredMageryunableToUseMagicInDaylight", -10),
    ("forbiddenArmorTypechain", -2),
    ("forbiddenArmorTypeleather", -1),
    ("forbiddenArmorTypeplate", -5),
    ("forbiddenMaterialadamantium", -5),
    ("forbiddenMaterialdaedric", -2),
    ("forbiddenMaterialdwarven", -7),
    ("forbiddenMaterialebony", -5),
    ("forbiddenMaterialelven", -9),
    ("forbiddenMaterialiron", -1),
    ("forbiddenMaterialmithril", -6),
    ("forbiddenMaterialorcish", -3),
    ("forbiddenMaterialsilver", -6),
    ("forbiddenMaterialsteel", -10),
    ("forbiddenShieldTypes", -1),
    ("forbiddenWeaponry", -2),
    ("inabilityToRegen", -14),
    ("lightPoweredMagerylowerMagicAbilityDarkness", -10),
    ("lightPoweredMageryunableToUseMagicInDarkness", -14),
    ("lowTolerance", -5),
    ("phobia", -4),
];
const SECONDARY_BLIND: [&str; 8] = [
    "expertiseIn",
    "immunity",
    "resistance",
    "criticalWeakness",
    "forbiddenShieldTypes",
    "forbiddenWeaponry",
    "lowTolerance",
    "phobia",
];

/// `advDisAdjustment(primary, secondary)`.
pub fn adv_dis_adjustment(primary: &str, secondary: &str) -> i64 {
    let key = if SECONDARY_BLIND.contains(&primary) { primary.to_string() } else { format!("{primary}{secondary}") };
    DIFFICULTY.iter().find(|(k, _)| *k == key).map_or(0, |(_, d)| *d)
}

/// A special pick as the windows hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub primary: String,
    pub secondary: String,
    pub difficulty: i64,
}

/// `totalAdjust(list)`.
pub fn total_adjust(list: &[Pick]) -> i64 {
    list.iter().map(|p| p.difficulty).sum()
}

const EXCLUSIVE_PAIRS: [[&str; 2]; 8] = [
    ["bonusToHit", "phobia"],
    ["expertiseIn", "forbiddenWeaponry"],
    ["immunity", "resistance"],
    ["immunity", "criticalWeakness"],
    ["immunity", "lowTolerance"],
    ["resistance", "lowTolerance"],
    ["resistance", "criticalWeakness"],
    ["lowTolerance", "criticalWeakness"],
];

/// `cannotAdd(candidate, advDisList, otherList)`: a duplicate, or a pair that excludes it (same secondary), in either
/// window's list.
pub fn cannot_add(candidate: &Pick, list: &[Pick], other: &[Pick]) -> bool {
    list.iter().chain(other).any(|inc| {
        candidate.secondary == inc.secondary
            && (candidate.primary == inc.primary
                || EXCLUSIVE_PAIRS.iter().any(|[a, b]| {
                    (candidate.primary == *a && inc.primary == *b) || (candidate.primary == *b && inc.primary == *a)
                }))
    })
}

// ---- the class file ----

/// `CLASS_FILE_FORMAT`, `CLASS_FILE_VERSION`.
pub const CLASS_FILE_FORMAT: &str = "daggerfall-enhanced/custom-class";
pub const CLASS_FILE_VERSION: i64 = 1;
const SKILL_GROUP_SIZES: [(&str, usize); 3] = [("primary", 3), ("major", 3), ("minor", 6)];
/// The eight attributes in the file's order.
pub const STAT_KEYS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

/// The builder's choices (ChargenFlow.custom), as the file carries them.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomClass {
    pub name: String,
    pub hp: f64,
    /// The twelve slots: primary, major, minor; None for an empty one.
    pub skills: Vec<Option<usize>>,
    /// In STAT_KEYS order.
    pub stats: [f64; 8],
    pub reps: Reps,
    pub advantages: Vec<Pick>,
    pub disadvantages: Vec<Pick>,
}

/// `customClassDoc(c)`: the builder's state as a document.
pub fn custom_class_doc(c: &CustomClass) -> Value {
    let mut skills = Map::new();
    let mut at = 0;
    for (group, n) in SKILL_GROUP_SIZES {
        let row: Vec<Value> = (at..at + n)
            .filter_map(|i| c.skills.get(i))
            .map(|s| s.and_then(|id| SKILL_NAMES_EN.get(id)).map_or(Value::Null, |n| json!(n)))
            .collect();
        skills.insert(group.into(), Value::Array(row));
        at += n;
    }
    let picks = |l: &[Pick]| -> Value {
        l.iter()
            .map(|p| {
                if p.secondary.is_empty() {
                    json!({ "primary": p.primary })
                } else {
                    json!({ "primary": p.primary, "secondary": p.secondary })
                }
            })
            .collect()
    };
    let attributes: Map<String, Value> = STAT_KEYS.iter().zip(c.stats).map(|(k, v)| ((*k).into(), json!(v))).collect();
    let reputations: Map<String, Value> = REP_GROUPS.iter().zip(c.reps).map(|(g, v)| ((*g).into(), json!(v))).collect();
    json!({
        "format": CLASS_FILE_FORMAT,
        "version": CLASS_FILE_VERSION,
        "name": c.name,
        "hitPointsPerLevel": c.hp,
        "skills": skills,
        "attributes": attributes,
        "advantages": picks(&c.advantages),
        "disadvantages": picks(&c.disadvantages),
        "reputations": reputations,
    })
}

/// A whole number as `Number.isInteger` reads a JSON value.
fn int_of(v: Option<&Value>) -> Option<f64> {
    v.and_then(Value::as_f64).filter(|x| x.is_finite() && x.fract() == 0.0)
}

/// JS `String(v)` of a JSON value, for the error line.
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => dfo_js::num_str(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            a.iter().map(|x| if x.is_null() { String::new() } else { js_string(x) }).collect::<Vec<_>>().join(",")
        }
        Value::Object(_) => "[object Object]".into(),
    }
}

static CONTROL: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"[\p{Cc}\p{Cf}]").expect("a fixed pattern"));

/// `parseCustomClassDoc(input)`: a class document read back through every law the builder's windows keep - the class
/// and the special picks those windows would have refused (`skipped`, in the order read) - or the reason in the
/// player's words. A string is read as JSON first.
pub fn parse_custom_class_doc(input: &Value) -> Result<(CustomClass, Vec<Value>), String> {
    let parsed;
    let doc = match input {
        Value::String(s) => {
            parsed = serde_json::from_str::<Value>(s)
                .map_err(|_| "That is not a class file. It could not be read.".to_string())?;
            &parsed
        }
        v => v,
    };
    if !doc.is_object() || doc.get("format").and_then(Value::as_str) != Some(CLASS_FILE_FORMAT) {
        return Err("That is not a DFO Online class file.".into());
    }
    let version =
        int_of(doc.get("version")).filter(|v| *v >= 1.0).ok_or("That class file has no valid version number.")?;
    if version > CLASS_FILE_VERSION as f64 {
        return Err("That class file was made by a newer version of the game.".into());
    }
    let name = match doc.get("name") {
        Some(Value::String(s)) => dfo_js::trim(&CONTROL.replace_all(s, "")).to_string(),
        _ => String::new(),
    };
    let hp = int_of(doc.get("hitPointsPerLevel"))
        .filter(|h| (HP_MIN as f64..=HP_MAX as f64).contains(h))
        .ok_or_else(|| format!("Hit points per level must be a whole number from {HP_MIN} to {HP_MAX}."))?;
    let skill_id = |v: &Value| -> Option<usize> {
        if let Some(i) = int_of(Some(v)) {
            return (i >= 0.0 && i < SKILL_COUNT as f64).then_some(i as usize);
        }
        let s = dfo_js::trim(v.as_str()?).to_lowercase();
        SKILL_NAMES_EN.iter().position(|n| n.to_lowercase() == s)
    };
    let mut skills = Vec::new();
    for (group, n) in SKILL_GROUP_SIZES {
        let row = doc.get("skills").and_then(|s| s.get(group)).and_then(Value::as_array).filter(|r| r.len() == n);
        let Some(row) = row else {
            return Err(format!("A class has {n} {group} skills."));
        };
        for v in row {
            if v.is_null() {
                skills.push(None);
                continue;
            }
            skills.push(Some(skill_id(v).ok_or_else(|| format!("\"{}\" is not a skill.", js_string(v)))?));
        }
    }
    let chosen: Vec<usize> = skills.iter().flatten().copied().collect();
    if (1..chosen.len()).any(|i| chosen[..i].contains(&chosen[i])) {
        return Err("A skill can only be chosen once.".into());
    }
    let mut stats = [0.0; 8];
    for (k, slot) in STAT_KEYS.iter().zip(stats.iter_mut()) {
        *slot = int_of(doc.get("attributes").and_then(|a| a.get(k)))
            .filter(|v| (FREE_EDIT_MIN as f64..=FREE_EDIT_MAX as f64).contains(v))
            .ok_or_else(|| {
                let up = k[..1].to_uppercase() + &k[1..];
                format!("{up} must be a whole number from {FREE_EDIT_MIN} to {FREE_EDIT_MAX}.")
            })?;
    }
    let mut reps = [0; 5];
    for (g, slot) in REP_GROUPS.iter().zip(reps.iter_mut()) {
        let v = doc.get("reputations").and_then(|r| r.get(g)).filter(|v| !v.is_null());
        let n = match v {
            None => 0.0,
            Some(v) => int_of(Some(v))
                .filter(|n| n.abs() <= REP_MAX as f64)
                .ok_or_else(|| format!("A reputation is a whole number from -{REP_MAX} to {REP_MAX}."))?,
        };
        *slot = n as i64;
    }
    let mut skipped = Vec::new();
    let (mut advantages, mut disadvantages) = (Vec::new(), Vec::new());
    take(doc.get("advantages"), &ADVANTAGE_KEYS, &mut advantages, &disadvantages, &mut skipped);
    take(doc.get("disadvantages"), &DISADVANTAGE_KEYS, &mut disadvantages, &advantages, &mut skipped);
    let c = CustomClass { name, hp, skills, stats, reps, advantages, disadvantages };
    Ok((c, skipped))
}

/// The windows' gates over a file's picks, in order: a pick they would refuse goes to `skipped`.
fn take(entries: Option<&Value>, keys: &[&str], list: &mut Vec<Pick>, other: &[Pick], skipped: &mut Vec<Value>) {
    for e in entries.and_then(Value::as_array).into_iter().flatten() {
        let primary = e.get("primary").and_then(Value::as_str).filter(|p| keys.contains(p));
        let secondary = e.get("secondary").and_then(Value::as_str).unwrap_or("");
        let item = primary
            .filter(|p| secondary_list_for(p).map_or(secondary.is_empty(), |l| l.contains(&secondary)))
            .map(|p| Pick {
                primary: p.into(),
                secondary: secondary.into(),
                difficulty: adv_dis_adjustment(p, secondary),
            });
        match item {
            Some(it)
                if list.len() < MAX_ITEMS
                    && !(ONLY_ONE_KEYS.contains(&it.primary.as_str())
                        && list.iter().any(|x| x.primary == it.primary))
                    && !cannot_add(&it, list, other) =>
            {
                list.push(it)
            }
            _ => skipped.push(e.clone()),
        }
    }
}
