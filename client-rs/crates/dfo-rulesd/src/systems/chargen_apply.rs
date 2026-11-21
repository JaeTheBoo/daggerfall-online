//! A new character built from the creation flow's answers: `src/systems/chargenSession.js` finishChargen and
//! applyCreationExtras, with the pieces they chain that no crate ported - src/systems/chargen.js applyCharacter and
//! assignStartingSpells (startingSpells, healOtherSpell), src/systems/customClass.js customSpellSetIndex, src/systems/faction/factionRep.js
//! createFactionRep and attachFactionRep, and src/systems/biography.js applyBiographyEffects (the list, over dfo-sysa's one effect).
//!
//! The character is the JS entity as JSON. The two stores the JS holds in shapes JSON cannot carry stand beside it:
//! the faction store (a Map: its records in insertion order) and the region conditions (typed arrays: dfo-realm's
//! store). Everything that rolls draws from one injected stream, as every roll of the page's creation draws from
//! Math.random. The host hands in what is its own: the starting kit (src/systems/startingGear.js assignStartingEquipment, which
//! equips and adds the survival, wallet, Portal Book and lockpick tail), the province and custom faction records
//! (src/systems/faction/provinceFactions.js, the custom registry), the character's new id, and the item generator.
//!
//! Left to the host (glue): the grammar's hero gender (handHeroGenderToGrammar) and the world variants' reset
//! (clearWorldDataVariants), both module state of the page.

use dfo_items::{Item, ItemRules};
use dfo_loot::generate::Gen;
use dfo_realm::region::conditions::{create_region_conditions, RegionStore, REGION_COUNT};
use dfo_realm::region::power::{bootstrap_region_power, Walk};
use dfo_realm::region::relations::{Faction as PowerFaction, FactionDict as PowerDict};
use dfo_sheet::dfrandom::DfRandom;
use dfo_sheet::faction::{Faction as RepFaction, FactionRep};
use dfo_sysa::biography::{apply_biography_effect, BioItem};
use serde_json::{json, Map, Value};

use super::act_place::js_num;

/// src/systems/skills.js `SKILL_COUNT`.
pub const SKILL_COUNT: usize = 35;
/// src/systems/skills.js `SKILLS_RECENTLY_RAISED_WORDS`.
pub const SKILLS_RECENTLY_RAISED_WORDS: usize = 2;
/// src/systems/skills.js `MAGIC_SKILLS`: Destruction, Restoration, Illusion, Alteration, Thaumaturgy, Mysticism.
pub const MAGIC_SKILLS: [f64; 6] = [22.0, 23.0, 24.0, 25.0, 26.0, 27.0];
/// src/systems/gameDate.js `CLASSIC_GAME_START_TIME`: the first skill check's anchor.
pub const CLASSIC_GAME_START_TIME: f64 = 523530.0;
/// src/systems/statMods.js `FATIGUE_MULTIPLIER`.
pub const FATIGUE_MULTIPLIER: f64 = 64.0;
/// src/formats/factionFile.js `SOCIAL_GROUP_COUNT`.
pub const SOCIAL_GROUP_COUNT: usize = 11;
/// src/systems/armorMaterials.js `NUMBER_BODY_PARTS`: the armour values a new character holds, 100 each ("no armor").
pub const NUMBER_BODY_PARTS: usize = 7;
/// src/systems/chargen.js `STARTING_SPELL_SETS`: SPELLS.STD indices for careers 0..6.
pub const STARTING_SPELL_SETS: [&[i64]; 7] =
    [&[1, 37, 2, 97, 8], &[8, 44, 37], &[8, 2, 37], &[1, 37, 2, 97, 8], &[97, 2, 1, 37], &[44, 2], &[37]];
/// src/systems/chargen.js `HEALER_CAREER_INDEX`.
pub const HEALER_CAREER_INDEX: f64 = 4.0;
/// src/systems/chargen.js `HEAL_OTHER_SOURCE_SPELL`: Balyna's Balm.
pub const HEAL_OTHER_SOURCE_SPELL: i64 = 97;
/// src/systems/chargen.js `HEAL_OTHER_INDEX` and `HEAL_OTHER_NAME`.
pub const HEAL_OTHER_INDEX: f64 = -1000.0;
pub const HEAL_OTHER_NAME: &str = "Balyna's Healing Touch";

/// SPELLS.STD by index (src/systems/chargenSession.js loadSpellIndex): the record as the JS reads it, or None.
pub type SpellsByIndex<'a> = &'a dyn Fn(i64) -> Option<Value>;
/// The uniform draw every creation roll takes.
pub type Rolls<'a> = &'a mut dyn FnMut() -> f64;
/// src/systems/startingGear.js assignStartingEquipment(entity, { classIndex, isCustom, rolls }), as the host wires it.
pub type Kit<'a> = &'a mut dyn FnMut(&mut Value, f64, bool, &mut dyn FnMut() -> f64);

fn get<'v>(v: &'v Value, k: &str) -> Option<&'v Value> {
    v.get(k).filter(|x| !x.is_null())
}
fn num(v: Option<&Value>) -> f64 {
    dfo_rulesc::js::to_number(v)
}
fn ids(v: Option<&Value>) -> Vec<f64> {
    v.and_then(Value::as_array).map_or(vec![], |a| a.iter().map(|x| num(Some(x))).collect())
}
fn set(entity: &mut Value, k: &str, v: Value) {
    if let Some(o) = entity.as_object_mut() {
        o.insert(k.into(), v);
    }
}

/// `customSpellSetIndex(career)`: a custom class with a magic skill among its primaries or majors starts with the
/// Spellsword's set (1); none otherwise.
pub fn custom_spell_set_index(career: &Value) -> Option<f64> {
    let six = ids(career.get("primarySkills")).into_iter().chain(ids(career.get("majorSkills")));
    six.into_iter().any(|s| MAGIC_SKILLS.contains(&s)).then_some(1.0)
}

/// `healOtherSpell(spellsByIndex)`: the Healer's touch, Balyna's Balm turned to ByTouch, as a made spell.
pub fn heal_other_spell(spells: SpellsByIndex) -> Option<Value> {
    let src = spells(HEAL_OTHER_SOURCE_SPELL)?;
    let effects = src.get("effects").and_then(Value::as_array)?.clone();
    let mut out = Map::new();
    out.insert("effects".into(), Value::Array(effects));
    out.insert("element".into(), src.get("element").cloned().unwrap_or(Value::Null));
    out.insert("rangeType".into(), json!(1));
    out.insert("cost".into(), json!(0));
    out.insert("name".into(), json!(HEAL_OTHER_NAME));
    out.insert("icon".into(), src.get("icon").cloned().unwrap_or(Value::Null));
    out.insert("index".into(), js_num(HEAL_OTHER_INDEX));
    out.insert("custom".into(), json!(true));
    Some(Value::Object(out))
}

/// `startingSpells(careerIndex, spellsByIndex)` (and `assignStartingSpells` with no mod's assigner): the set's spells
/// SPELLS.STD holds, and a Healer's touch.
pub fn starting_spells(career_index: f64, spells: SpellsByIndex) -> Vec<Value> {
    let set = (career_index.fract() == 0.0 && (0.0..7.0).contains(&career_index))
        .then(|| STARTING_SPELL_SETS[career_index as usize]);
    let Some(set) = set else { return vec![] };
    let mut out: Vec<Value> = set.iter().filter_map(|id| spells(*id)).collect();
    if career_index == HEALER_CAREER_INDEX {
        out.extend(heal_other_spell(spells));
    }
    out
}

/// src/systems/roleplayRealismItems/rriSpells.js `assignSkillSpellbook(career, spellsByIndex)`, the starting-spells assigner Roleplay & Realism:
/// Items installs: the book the primary and major skills hand out.
pub fn rri_skill_spellbook(career: &Value, spells: SpellsByIndex) -> Vec<Value> {
    use dfo_realm::realism::rri_spells::{assign_skill_spellbook, rri_spell, SpellPick};
    let list = |k: &str| -> Vec<f64> {
        career.get(k).and_then(Value::as_array).map_or(vec![], |a| a.iter().filter_map(Value::as_f64).collect())
    };
    let has = |i: i64| spells(i).is_some();
    assign_skill_spellbook(&list("primarySkills"), &list("majorSkills"), &has)
        .into_iter()
        .filter_map(|p| match p {
            SpellPick::Rri(k) => rri_spell(k),
            SpellPick::Classic(i) => spells(i),
        })
        .collect()
}

/// What finishChargen hands back beside the character: the stores JSON cannot carry.
#[derive(Clone, Debug, PartialEq)]
pub struct Built {
    /// The faction store's records in the Map's order, None when the result carried no faction dictionary.
    pub factions: Option<Vec<Value>>,
    /// The region conditions (InitializeRegionData's store).
    pub regions: RegionStore,
}

/// What the build reads that is the host's.
pub struct ChargenHost<'a> {
    /// The item generator: the biography's IT pieces are minted through it, and its rules add them to the pack.
    pub gen: &'a Gen,
    /// SPELLS.STD by index, None when it could not be read (the spellbook is left as it was).
    pub spells: Option<SpellsByIndex<'a>>,
    /// src/systems/faction/provinceFactions.js provinceFactionRecords(), in order.
    pub province_factions: &'a [Value],
    /// src/formats/factionFile.js customFactions(), in order.
    pub custom_factions: &'a [Value],
    /// src/systems/startingGear.js assignStartingEquipment(entity, { classIndex, isCustom, rolls }).
    pub kit: Kit<'a>,
    /// The page's Math.random (and the `rolls` it hands every step).
    pub rolls: Rolls<'a>,
    /// src/systems/faction/factionRelations.js's DFRandom stream, which a new ruler's data draws on.
    pub dfrandom: &'a mut DfRandom,
    /// src/systems/characterId.js mintCharacterId().
    pub character_id: String,
    /// Roleplay & Realism: Items' skillBasedStartingSpells is on: its assigner replaces the class's starting set.
    pub rri_skill_spells: bool,
    /// isOnlinePage(): an online character is born on Daggerfall's leveling.
    pub online: bool,
}

/// `applyCharacter(entity, career, careerIndex, opts)`: the finished values on the character - health, magicka,
/// fatigue, identity, the skill counters and the level-up anchor. `opts` is the flow's result (`name`, `gender`,
/// `race`, `raceId`, `faceIndex`, `stats`, `skills`).
pub fn apply_character(entity: &mut Value, career: &Value, career_index: &Value, opts: &Value, character_id: &str) {
    if !entity.is_object() {
        return;
    }
    let stats = opts.get("stats").cloned().unwrap_or(Value::Null);
    let stat = |k: &str| num(stats.get(k));
    let max_health = 25.0 + num(career.get("hitPointsPerLevel"));
    let bits = get(career, "abilityFlagsAndSpellPointsBitfield").map_or(4096.0, |v| num(Some(v)));
    let max_magicka =
        dfo_sheet::derived::spell_points_for(stat("intelligence"), dfo_sheet::special::spell_point_multiplier(bits));
    let pick = |k: &str, dflt: Value| -> Value {
        get(opts, k).or_else(|| entity.get(k).filter(|x| !x.is_null())).cloned().unwrap_or(dflt)
    };
    let name = match opts.get("name") {
        None => career.get("name").cloned().unwrap_or(Value::Null),
        Some(v) => v.clone(),
    };
    let fields = [
        ("maxMagicka", js_num(max_magicka)),
        ("magicka", js_num(max_magicka)),
        ("fatigue", js_num((stat("strength") + stat("endurance")) * FATIGUE_MULTIPLIER)),
        ("name", name),
        ("gender", pick("gender", json!("male"))),
        ("race", pick("race", json!("Breton"))),
        ("raceId", pick("raceId", json!(1))),
        ("faceIndex", pick("faceIndex", json!(0))),
        ("career", career.clone()),
        ("careerIndex", career_index.clone()),
        ("level", json!(1)),
        ("maxHealth", js_num(max_health)),
        ("health", js_num(max_health)),
        ("stats", stats.clone()),
        ("skills", opts.get("skills").cloned().unwrap_or(Value::Null)),
        ("skillUses", json!(vec![0; SKILL_COUNT])),
        ("skillsRecentlyRaised", json!(vec![0; SKILLS_RECENTLY_RAISED_WORDS])),
        ("lastSkillCheckTime", js_num(CLASSIC_GAME_START_TIME)),
        ("chargenDone", json!(true)),
        ("characterId", json!(character_id)),
    ];
    for (k, v) in fields {
        set(entity, k, v);
    }
    anchor_level_up_sum(entity);
}

/// `levelUpSkillSum(entity)` (dfo-sheet's) as the starting and current anchors.
fn anchor_level_up_sum(entity: &mut Value) {
    let sum = serde_json::from_value::<dfo_sheet::character::Character>(entity.clone())
        .ok()
        .and_then(|c| dfo_sheet::skills::level_up_skill_sum(&c))
        .unwrap_or(f64::NAN);
    set(entity, "startingLevelUpSkillSum", js_num(sum));
    set(entity, "currentLevelUpSkillSum", js_num(sum));
}

/// `createFactionRep(factionDict)`: a fresh store - the dictionary's records copied, then the province factions and
/// the custom ones it does not hold (addCustomFactions), the custom ones' parents relinked.
pub fn create_faction_rep(base: &[Value], province: &[Value], custom: &[Value]) -> Vec<Value> {
    let mut dict: Vec<Value> = Vec::new();
    let id_of = |f: &Value| f.get("id").and_then(Value::as_f64);
    let put = |dict: &mut Vec<Value>, f: &Value| match dict.iter_mut().find(|d| id_of(d) == id_of(f)) {
        Some(had) => *had = f.clone(),
        None => dict.push(f.clone()),
    };
    for f in base {
        put(&mut dict, f);
    }
    for f in province {
        if !dict.iter().any(|d| id_of(d) == id_of(f)) {
            dict.push(f.clone());
        }
    }
    let mut relink = false;
    for f in custom {
        if dict.iter().any(|d| id_of(d) == id_of(f)) {
            continue;
        }
        dict.push(f.clone());
        relink |= num(f.get("parent")) > 0.0;
    }
    if relink {
        // src/formats/factionFile.js relinkChildren: every record's id onto its parent's children
        for i in 0..dict.len() {
            let (id, parent) = (dict[i].get("id").cloned(), dict[i].get("parent").and_then(Value::as_f64));
            let Some(p) = dict.iter_mut().find(|d| parent.is_some() && id_of(d) == parent) else { continue };
            if !p.get("children").is_some_and(Value::is_array) {
                p["children"] = json!([]);
            }
            if let (Some(Value::Array(c)), Some(id)) = (p.get_mut("children"), id) {
                c.push(id);
            }
        }
    }
    dict
}

/// `attachFactionRep(entity, factionDict)`: the fresh store, a parked save's columns replayed onto it
/// (`savedFactionRep`), then the pending reputation changes drained with propagation (the biography's `rf` lines).
pub fn attach_faction_rep(entity: &mut Value, mut dict: Vec<Value>) -> Vec<Value> {
    // `if (entity.savedFactionRep)`: a falsy one (0, "", false) is no save, and stays parked
    let parked = crate::js::truthy(entity.get("savedFactionRep"));
    if let Some(saved) = entity.as_object_mut().filter(|_| parked).and_then(|o| o.remove("savedFactionRep")) {
        let mut by_id: dfo_realm::save::FactionDict =
            dict.iter().filter_map(|f| Some((f.get("id")?.as_f64()? as i64, f.as_object()?.clone()))).collect();
        dfo_realm::save::restore_faction_rep(&mut by_id, &saved);
        for f in dict.iter_mut() {
            if let Some(r) = f.get("id").and_then(Value::as_f64).and_then(|id| by_id.remove(&(id as i64))) {
                *f = Value::Object(r);
            }
        }
    }
    let pending = entity.get("pendingFactionRep").and_then(Value::as_array).filter(|p| !p.is_empty()).cloned();
    if let Some(pending) = pending {
        let mut store =
            FactionRep::new(dict.iter().filter_map(|f| serde_json::from_value::<RepFaction>(f.clone()).ok()));
        for p in &pending {
            // `store.dict.get(id)`: a Map key, so only a number finds a faction ("5" misses 5)
            let (id, amount) = (p.get("id").and_then(Value::as_f64).unwrap_or(f64::NAN), num(p.get("amount")));
            if id.fract() == 0.0 && id.is_finite() {
                store.change_reputation(id as i64, amount, true);
            }
        }
        for f in dict.iter_mut() {
            let id = f.get("id").and_then(Value::as_f64).map(|x| x as i64);
            if let Some(r) = id.and_then(|id| store.dict.get(&id)) {
                f["rep"] = js_num(r.rep);
            }
        }
        set(entity, "pendingFactionRep", json!([]));
    }
    dict
}

/// src/systems/biography.js mintItem: an IT line's piece - a weapon through createWeapon (an arrow takes no material), a book
/// through createRandomBook, any other row named, priced and its condition minted.
pub fn mint_bio_item(gen: &Gen, it: &BioItem, rolls: &mut dyn FnMut() -> f64) -> Item {
    match it.group {
        "Books" => gen.create_random_book(rolls),
        "Weapons" => gen.create_weapon(it.template_index, it.material.unwrap_or(0.0), rolls),
        group => {
            let mut item = Item::new(group, it.template_index);
            if let Some(m) = it.material.filter(|_| group == "Armor") {
                item.set_num("material", m);
            }
            let name = gen.rules.book.by_index(it.template_index as f64).and_then(|t| t.name.clone());
            item.set("name", name.map_or(Value::Null, Value::String));
            let value = gen.rules.item_base_value(&item);
            item.set_num("value", value);
            gen.rules.mint_condition(&mut item);
            item
        }
    }
}

fn add_to_pack(rules: &ItemRules, entity: &mut Value, item: Item) {
    if !entity.get("items").is_some_and(Value::is_array) {
        set(entity, "items", json!([]));
    }
    let Some(Value::Array(list)) = entity.get_mut("items") else { return };
    let mut held: Vec<Item> = list.drain(..).filter_map(|v| Item::from_value(&v)).collect();
    rules.add_item(&mut held, item, false);
    list.extend(held.into_iter().map(|i| Value::Object(i.0)));
}

/// `applyBiographyEffects(entity, effects, { rolls })`: each effect in order (dfo-sysa's one effect), an IT line's
/// piece minted and added to the pack. Answers each effect's word, None where it was refused.
pub fn apply_biography_effects(
    gen: &Gen,
    entity: &mut Value,
    effects: &[Value],
    rolls: &mut dyn FnMut() -> f64,
) -> Vec<Option<&'static str>> {
    let mut out = vec![];
    for e in effects {
        let text = match e {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            v => dfo_rulesc::js::template_string(Some(v)),
        };
        let r = apply_biography_effect(entity, &text, &gen.rules);
        if let Some(it) = r.item {
            let item = mint_bio_item(gen, &it, rolls);
            add_to_pack(&gen.rules, entity, item);
        }
        out.push(r.kind);
    }
    out
}

/// `applyCreationExtras(entity, result, spellsByIndex, { rolls })`: the starting spellbook, an empty pack, the
/// armour values, the custom reputations, the biography's effects, the faction store, the starting kit and the
/// Card Binder, then the region conditions and their power walk.
pub fn apply_creation_extras(entity: &mut Value, result: &Value, host: &mut ChargenHost) -> Built {
    let career = result.get("career").cloned().unwrap_or(Value::Null);
    let custom = dfo_rulesc::js::truthy(result.get("isCustom"));
    if let Some(spells) = host.spells {
        let set_index =
            if custom { custom_spell_set_index(&career) } else { result.get("careerIndex").and_then(Value::as_f64) };
        let list = match set_index {
            None => vec![],
            Some(_) if host.rri_skill_spells => rri_skill_spellbook(&career, spells),
            Some(i) => starting_spells(i, spells),
        };
        set(entity, "spells", Value::Array(list));
    }
    set(entity, "items", json!([]));
    set(entity, "equip", Value::Null);
    set(entity, "armorValues", json!(vec![100; NUMBER_BODY_PARTS]));
    if let Some(reps) = result.get("customReps").filter(|v| dfo_rulesc::js::truthy(Some(v))) {
        if !dfo_rulesc::js::truthy(entity.get("sGroupReputations")) {
            set(entity, "sGroupReputations", json!(vec![0; SOCIAL_GROUP_COUNT]));
        }
        let reps = reps.as_array().cloned().unwrap_or_default();
        if let Some(Value::Array(g)) = entity.get_mut("sGroupReputations") {
            for (i, r) in reps.into_iter().enumerate() {
                if i >= g.len() {
                    g.resize(i, Value::Null);
                    g.push(r);
                } else {
                    g[i] = r;
                }
            }
        }
    }
    if let Some(effects) = result.get("biographyEffects").and_then(Value::as_array).filter(|e| !e.is_empty()) {
        apply_biography_effects(host.gen, entity, effects, &mut *host.rolls);
    }
    let factions = result
        .get("factionDict")
        .and_then(Value::as_array)
        .map(|base| attach_faction_rep(entity, create_faction_rep(base, host.province_factions, host.custom_factions)));
    let class_index = num(result.get("careerIndex"));
    (host.kit)(entity, class_index, custom, &mut *host.rolls);
    let rules = &host.gen.rules;
    dfo_realm::iliac::items::give_binder_at_chargen(entity, &mut |list, item| {
        let mut held: Vec<Item> = list.drain(..).filter_map(|v| Item::from_value(&v)).collect();
        if let Some(i) = Item::from_value(&item) {
            rules.add_item(&mut held, i, false);
        }
        list.extend(held.into_iter().map(|i| Value::Object(i.0)));
    });
    let mut regions = create_region_conditions(REGION_COUNT);
    let factions = factions.map(|dict| {
        let list: Vec<PowerFaction> = dict.iter().filter_map(|f| serde_json::from_value(f.clone()).ok()).collect();
        let mut d = PowerDict::from_list(list);
        let mut w = Walk { rolls: &mut *host.rolls, dfrandom: &mut *host.dfrandom, rumors: None, refreshes: 0 };
        bootstrap_region_power(&mut d, &mut w, Some(&mut regions));
        d.list.iter().filter_map(|f| serde_json::to_value(f).ok()).collect::<Vec<_>>()
    });
    Built { factions, regions }
}

/// `finishChargen(entity, result, spellsByIndex, { rolls })`: the flow's result on the character - applyCharacter,
/// the reflexes and the backstory, the creation extras, the level-up anchor taken after them, the leveling system
/// and Project Legacy's answer.
pub fn finish_chargen(entity: &mut Value, result: &Value, host: &mut ChargenHost) -> Built {
    let career = result.get("career").cloned().unwrap_or(Value::Null);
    let index = result.get("careerIndex").cloned().unwrap_or(Value::Null);
    apply_character(entity, &career, &index, result, &host.character_id);
    if let Some(r) = get(result, "reflexes") {
        set(entity, "reflexes", r.clone());
    }
    let story = result.get("backStory").and_then(Value::as_array).cloned().unwrap_or_default();
    set(entity, "backStory", Value::Array(story));
    let built = apply_creation_extras(entity, result, host);
    anchor_level_up_sum(entity);
    let asked = get(result, "levelingSystem").map(|v| dfo_rulesc::js::template_string(Some(v)));
    let system = dfo_sysb::nr::oblivion_leveling::new_character_leveling_system(asked.as_deref(), host.online);
    set(entity, "levelingSystem", json!(system));
    set(entity, "levelProgress", json!(0));
    set(entity, "levelRollUp", json!(0));
    if dfo_tail::legacy::family::is_legacy_choice(result.get("legacyModel")) {
        set(entity, "legacyChoice", result["legacyModel"].clone());
    }
    built
}
