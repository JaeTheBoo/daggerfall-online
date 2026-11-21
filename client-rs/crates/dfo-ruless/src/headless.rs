//! The headless character: src/systems/chargenSession.js `applyHeadlessChargen` (the `?class=N` skip past the
//! wizard) and the roll it makes through src/systems/chargen.js `createCharacter` (`rollStats`, `rollSkills`,
//! `spendPoolLowest`, `CLASS_CAREERS` and the roll constants).
//!
//! Built on dfo-rulesd's `chargen_apply` (applyCharacter, the faction store, the starting spells) and its
//! `ChargenHost`; the class file is read by the host (dfo-assets `read_class`, src/formats/classFile.js) and handed in
//! as the JS career object, then revised through dfo-sysb's `revise_stock_career` (src/systems/stockClasses.js). The
//! starting kit is the host's (src/systems/startingGear.js assignStartingEquipment, through `ChargenHost::kit`), the
//! binder dfo-realm's (src/systems/iliac/iliacItems.js giveBinderAtChargen), the region store and its power walk
//! dfo-realm's (createRegionConditions, bootstrapRegionPower). FACTION.TXT is the host's to read (loadFactions).
//!
//! CLIENT-DECIDES: src/systems/chargen.js:249 createCharacter - the whole roll (eight stats, the bonus pool, the 35
//! skills) is the device's dice, as every offline creation is.

use dfo_items::{Item, ItemRules};
use dfo_realm::region::conditions::{create_region_conditions, REGION_COUNT};
use dfo_realm::region::power::{bootstrap_region_power, Walk};
use dfo_realm::region::relations::{Faction as PowerFaction, FactionDict as PowerDict};
use dfo_rulesd::systems::chargen_apply::{
    apply_character, attach_faction_rep, create_faction_rep, rri_skill_spellbook, starting_spells, Built,
    ChargenHost, NUMBER_BODY_PARTS, SKILL_COUNT,
};
use serde_json::{json, Map, Value};

/// src/systems/chargen.js `CLASS_CAREERS`: the eighteen stock classes, CLASS00.CFG..CLASS17.CFG.
pub const CLASS_CAREERS: [&str; 18] = [
    "Mage",
    "Spellsword",
    "Battlemage",
    "Sorcerer",
    "Healer",
    "Nightblade",
    "Bard",
    "Burglar",
    "Rogue",
    "Acrobat",
    "Thief",
    "Assassin",
    "Monk",
    "Archer",
    "Ranger",
    "Barbarian",
    "Warrior",
    "Knight",
];

/// src/systems/statMods.js `STAT_KEYS_ORDER`: DFCareer.Stats order.
pub const STAT_KEYS: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];

pub const STAT_MIN_BONUS_ROLL: f64 = 0.0;
pub const STAT_MAX_BONUS_ROLL: f64 = 10.0;
pub const STAT_MIN_BONUS_POOL: f64 = 6.0;
pub const STAT_MAX_BONUS_POOL: f64 = 14.0;
pub const SKILL_DEFAULT_MIN: f64 = 3.0;
pub const SKILL_DEFAULT_MAX: f64 = 6.0;
pub const PRIMARY_SKILL_MIN: f64 = 28.0;
pub const MAJOR_SKILL_MIN: f64 = 18.0;
pub const MINOR_SKILL_MIN: f64 = 13.0;
pub const SKILL_BONUS_ROLL_MAX: f64 = 3.0;
pub const BONUS_POOL_PER_SKILL_GROUP: f64 = 6.0;

/// The class file a class index names: `CLASS${String(classIndex).padStart(2, '0')}.CFG`.
pub fn class_file_name(class_index: u32) -> String {
    format!("CLASS{class_index:02}.CFG")
}

/// `range(lo, hi)`: inclusive, one draw.
fn range(lo: f64, hi: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    lo + (rolls() * (hi + 1.0 - lo)).floor()
}

/// A career field as JS `+` reads it: a number, null as 0, anything absent as NaN.
fn num(v: Option<&Value>) -> f64 {
    match v {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        _ => f64::NAN,
    }
}

/// A career's skill list (`primarySkills`, `majorSkills`, `minorSkills`) as indices.
pub fn skill_ids(career: &Value, key: &str) -> Vec<usize> {
    career.get(key).and_then(Value::as_array).map_or(vec![], |a| {
        a.iter().filter_map(Value::as_f64).filter(|x| *x >= 0.0).map(|x| x as usize).collect()
    })
}

/// `rollStats(career, rolls)`: each attribute the career's floor plus 0..10, then the bonus pool 6..14. The stats in
/// STAT_KEYS order.
pub fn roll_stats(career: &Value, rolls: &mut dyn FnMut() -> f64) -> ([f64; 8], f64) {
    let mut stats = [0.0; 8];
    for (i, k) in STAT_KEYS.iter().enumerate() {
        stats[i] = num(career.get(*k)) + range(STAT_MIN_BONUS_ROLL, STAT_MAX_BONUS_ROLL, rolls);
    }
    (stats, range(STAT_MIN_BONUS_POOL, STAT_MAX_BONUS_POOL, rolls))
}

/// `rollSkills(career, rolls)`: every skill 3..6, then the primary 28+0..3, the major 18+0..3, the minor 13+0..3. Each
/// group's bonus pool is BONUS_POOL_PER_SKILL_GROUP.
///
/// shortcut: a skill id past the 35 is dropped (the JS grows the array with holes); CLASS*.CFG never names one.
pub fn roll_skills(career: &Value, rolls: &mut dyn FnMut() -> f64) -> Vec<f64> {
    let mut skills: Vec<f64> = (0..SKILL_COUNT).map(|_| range(SKILL_DEFAULT_MIN, SKILL_DEFAULT_MAX, rolls)).collect();
    for (key, min) in [("primarySkills", PRIMARY_SKILL_MIN), ("majorSkills", MAJOR_SKILL_MIN), ("minorSkills", MINOR_SKILL_MIN)]
    {
        for id in skill_ids(career, key) {
            let v = min + range(0.0, SKILL_BONUS_ROLL_MAX, rolls);
            if let Some(s) = skills.get_mut(id) {
                *s = v;
            }
        }
    }
    skills
}

/// `spendPoolLowest(values, keysOrIds, pool)`: one point at a time into the lowest of the set (the first lowest wins a
/// tie). An empty set takes nothing.
pub fn spend_pool_lowest(values: &mut [f64], ids: &[usize], pool: f64) {
    let Some(&first) = ids.first() else { return };
    let mut p = pool;
    while p > 0.0 {
        let mut low = first;
        for &k in ids {
            if values.get(k).copied().unwrap_or(f64::NAN) < values.get(low).copied().unwrap_or(f64::NAN) {
                low = k;
            }
        }
        if let Some(v) = values.get_mut(low) {
            *v += 1.0;
        }
        p -= 1.0;
    }
}

/// A number as the JS writes it into JSON (whole numbers as integers).
pub(crate) fn js_num(x: f64) -> Value {
    if x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 {
        Value::from(x as i64)
    } else {
        Value::from(x)
    }
}

/// `createCharacter(entity, career, careerIndex, { rolls })`: the stats and skills rolled, each pool spent into the
/// lowest of its set, then applyCharacter with the career's own name.
pub fn create_character(
    entity: &mut Value,
    career: &Value,
    career_index: &Value,
    rolls: &mut dyn FnMut() -> f64,
    character_id: &str,
) {
    let (mut stats, pool) = roll_stats(career, rolls);
    spend_pool_lowest(&mut stats, &[0, 1, 2, 3, 4, 5, 6, 7], pool);
    let mut skills = roll_skills(career, rolls);
    for key in ["primarySkills", "majorSkills", "minorSkills"] {
        spend_pool_lowest(&mut skills, &skill_ids(career, key), BONUS_POOL_PER_SKILL_GROUP);
    }
    let stats: Map<String, Value> = STAT_KEYS.iter().zip(stats).map(|(k, v)| ((*k).to_string(), js_num(v))).collect();
    let name = career.get("name").cloned().unwrap_or(Value::Null);
    let opts = json!({ "name": name, "stats": stats, "skills": skills.into_iter().map(js_num).collect::<Vec<_>>() });
    apply_character(entity, career, career_index, &opts, character_id);
}

/// Why the headless character stopped short.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeadlessStop {
    /// FACTION.TXT could not be read: the JS's power walk throws on the missing store after the region store is
    /// minted, so the leveling system is never set (the host warns and the interim entity stands in).
    NoFactions,
}

/// `applyHeadlessChargen(entity, classIndex, { spellsByIndex })` once the host has read the files: `raw_career` is
/// CLASSnn.CFG's career, `factions` FACTION.TXT's dictionary (None when it could not be read). The career is revised,
/// rolled and applied; the spellbook, an empty pack and the seven armour values; the starting kit (as a stock
/// class, never custom) and the Card Binder; the faction store, the region conditions and their power walk; and
/// Daggerfall's leveling (newCharacterLevelingSystem(LEVELING_CLASSIC)).
///
/// The page state the JS clears beside it (clearWorldDataVariants) is the host's.
pub fn apply_headless_chargen(
    entity: &mut Value,
    class_index: u32,
    raw_career: &Value,
    factions: Option<&[Value]>,
    host: &mut ChargenHost,
) -> Result<Built, (HeadlessStop, Built)> {
    let index = f64::from(class_index);
    let career = dfo_sysb::sw::stock_classes::revise_stock_career(index, raw_career);
    create_character(entity, &career, &json!(class_index), &mut *host.rolls, &host.character_id);
    let none = |_: i64| None;
    let spells = match (host.spells, host.rri_skill_spells) {
        (Some(s), true) => rri_skill_spellbook(&career, s),
        (Some(s), false) => starting_spells(index, s),
        // shortcut: the RRI assigner with no SPELLS.STD is read as an empty index; the JS hands it null
        (None, true) => rri_skill_spellbook(&career, &none),
        (None, false) => vec![],
    };
    let o = entity.as_object_mut().expect("applyCharacter made the entity an object");
    o.insert("spells".into(), Value::Array(spells));
    o.insert("items".into(), json!([]));
    o.insert("equip".into(), Value::Null);
    o.insert("armorValues".into(), json!(vec![100; NUMBER_BODY_PARTS]));
    (host.kit)(entity, index, false, &mut *host.rolls);
    give_binder(entity, &host.gen.rules);
    let dict = factions.map(|base| {
        attach_faction_rep(entity, create_faction_rep(base, host.province_factions, host.custom_factions))
    });
    let mut regions = create_region_conditions(REGION_COUNT);
    let Some(dict) = dict else {
        return Err((HeadlessStop::NoFactions, Built { factions: None, regions }));
    };
    let list: Vec<PowerFaction> = dict.iter().filter_map(|f| serde_json::from_value(f.clone()).ok()).collect();
    let mut d = PowerDict::from_list(list);
    let mut w = Walk { rolls: &mut *host.rolls, dfrandom: &mut *host.dfrandom, rumors: None, refreshes: 0 };
    bootstrap_region_power(&mut d, &mut w, Some(&mut regions));
    let factions = d.list.iter().filter_map(|f| serde_json::to_value(f).ok()).collect::<Vec<_>>();
    let system = dfo_sysb::nr::oblivion_leveling::new_character_leveling_system(Some("classic"), host.online);
    let o = entity.as_object_mut().expect("an object");
    o.insert("levelingSystem".into(), json!(system));
    o.insert("levelProgress".into(), json!(0));
    o.insert("levelRollUp".into(), json!(0));
    Ok(Built { factions: Some(factions), regions })
}

/// giveBinderAtChargen through the item rules' addItem, as dfo-rulesd's creation extras add it.
fn give_binder(entity: &mut Value, rules: &ItemRules) {
    dfo_realm::iliac::items::give_binder_at_chargen(entity, &mut |list, item| {
        let mut held: Vec<Item> = list.drain(..).filter_map(|v| Item::from_value(&v)).collect();
        if let Some(i) = Item::from_value(&item) {
            rules.add_item(&mut held, i, false);
        }
        list.extend(held.into_iter().map(|i| Value::Object(i.0)));
    });
}
