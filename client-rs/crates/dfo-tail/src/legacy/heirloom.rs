//! Heirlooms, remains and the blessing (`src/systems/legacy/heirloom.js`): the piece a final death hands down, how it
//! grows a generation at a time, the remains item, and the skill the laying to rest blesses. Item rules are
//! `dfo-items`' (worth, rarity, the body parts armour covers, a mint's condition).

use super::jsv::{self, g, Value};
use super::law::{REMAINS_GOLD_MAX, REMAINS_GOLD_SHARE};
use super::leaf::house_word;
use super::tables::SKILL_COUNT;
use dfo_items::armor::NUMBER_BODY_PARTS;
use dfo_items::{Item, ItemRules};
use serde_json::json;

pub const HEIRLOOM_GEN_MAX: f64 = 5.0;
/// A weapon's damage per generation, percent; armour's points per generation on its parts.
pub const HEIRLOOM_DAMAGE_PER_GEN: f64 = 5.0;
pub const HEIRLOOM_ARMOR_PER_GEN: f64 = 2.0;
/// The blessing's points, and the most the house's blessings give one skill.
pub const BLESSING_POINTS: f64 = 3.0;
pub const BLESSING_SKILL_MAX: f64 = 9.0;
/// The remains' template and group.
pub const REMAINS_TEMPLATE: i64 = 1810;
pub const REMAINS_GROUP: &str = "UselessItems2";
/// The fold's name.
pub const LEGACY_FOLD: &str = "projectLegacy";

const NEVER_RARITY: [&str; 3] = ["aetheric", "artifact", "gilded"];

/// `remainsGoldOf(gold)`: the gold lying with the fallen, of the purse they carried.
pub fn remains_gold_of(gold: Option<&Value>) -> f64 {
    jsv::min(REMAINS_GOLD_MAX, jsv::max(0.0, (jsv::n0(gold) * REMAINS_GOLD_SHARE).floor()))
}

/// `heirloomEligible(it)`: whether a worn piece may become an heirloom.
pub fn heirloom_eligible(it: &Value) -> bool {
    let Some(item) = Item::from_value(it) else { return false };
    let i = Some(it);
    !jsv::nullish(g(i, "equipSlot"))
        && matches!(jsv::str_of(g(i, "group")), Some("Weapons") | Some("Armor"))
        && !jsv::truthy(g(i, "questItem"))
        && !jsv::str_of(g(i, "rarity")).is_some_and(|r| NEVER_RARITY.contains(&r))
        && !NEVER_RARITY.contains(&dfo_items::rarity::rarity_of(&item).as_str())
        && jsv::nullish(g(i, "sigil"))
        && jsv::nullish(g(i, "aetheric"))
        && !dfo_items::inventory::is_summoned(&item)
}

/// `pickHeirloom(items)`: an heirloom already worn, else the most valuable eligible worn piece (value, then condition).
pub fn pick_heirloom<'a>(rules: &ItemRules, items: &'a [Value]) -> Option<&'a Value> {
    let worn: Vec<&Value> = items.iter().filter(|it| heirloom_eligible(it)).collect();
    if let Some(h) = worn.iter().find(|it| jsv::truthy(g(Some(it), "heirloom"))) {
        return Some(h);
    }
    let value = |it: &Value| Item::from_value(it).map_or(f64::NAN, |x| rules.item_value_of(&x));
    let cond = |it: &Value| match g(Some(it), "currentCondition") {
        None | Some(Value::Null) => json!(0),
        Some(v) => v.clone(),
    };
    let mut best: Option<&Value> = None;
    for it in worn {
        let Some(b) = best else {
            best = Some(it);
            continue;
        };
        let dv = value(it) - value(b);
        if dv > 0.0 || (dv == 0.0 && dfo_items::js::gt(Some(&cond(it)), Some(&cond(b)))) {
            best = Some(it);
        }
    }
    best
}

fn base_name(rules: &ItemRules, it: &Value) -> Value {
    for v in [g(g(Some(it), "heirloom"), "base"), g(Some(it), "name")] {
        if !jsv::nullish(v) {
            return v.cloned().unwrap_or(Value::Null);
        }
    }
    let t = rules.book.of(g(Some(it), "templateIndex").and_then(Value::as_f64)).and_then(|t| t.name.clone());
    json!(t.unwrap_or_else(|| "heirloom".into()))
}

/// `markHeirloom(it, { line, house, of, from })`: a copy of the piece marked as the line's heirloom.
pub fn mark_heirloom(rules: &ItemRules, it: &Value, line: &Value, house: &Value, of: &Value, from: &Value) -> Value {
    let base = base_name(rules, it);
    let mut copy = it.clone();
    jsv::del(&mut copy, "equipSlot");
    let gen = jsv::min(HEIRLOOM_GEN_MAX, jsv::i(g(g(Some(it), "heirloom"), "gen")) as f64);
    jsv::set(
        &mut copy,
        "heirloom",
        json!({
            "line": jsv::s_raw(Some(line)),
            "house": jsv::s_raw(Some(house)),
            "of": jsv::i(Some(of)),
            "from": jsv::s_raw(Some(from)),
            "gen": jsv::num(gen),
            "base": base,
        }),
    );
    copy
}

/// `attuneHeirloom(it)`: a generation carried home - its power one step stronger.
pub fn attune_heirloom(it: &mut Value) {
    if let Some(h) = it.get_mut("heirloom").filter(|h| jsv::truthy(Some(h))) {
        let gen = jsv::min(HEIRLOOM_GEN_MAX, jsv::i(g(Some(h), "gen")) as f64 + 1.0);
        jsv::set(h, "gen", jsv::num(gen));
    }
}

/// `isHeirloom(it)`.
pub fn is_heirloom(it: Option<&Value>) -> bool {
    jsv::truthy(g(it, "heirloom")) && jsv::str_of(g(g(it, "heirloom"), "line")).is_some()
}

/// `mintRemainsItem({ line, of, name })`: "The remains of Ysolde Hlaalu", marking whose and which line.
pub fn mint_remains_item(rules: &ItemRules, line: &Value, of: &Value, name: &Value) -> Value {
    let mut item = Item::from_value(&json!({
        "group": REMAINS_GROUP, "templateIndex": REMAINS_TEMPLATE, "material": 0, "flags": 0, "variant": 0,
        "message": 0, "stackCount": 1,
    }))
    .unwrap_or_else(|| Item::new(REMAINS_GROUP, REMAINS_TEMPLATE));
    let tname = rules.book.of(Some(REMAINS_TEMPLATE as f64)).and_then(|t| t.name.clone());
    item.set("name", tname.map_or(Value::Null, Value::from));
    let value = rules.item_value_of(&item);
    item.set("value", jsv::num(value));
    rules.mint_condition(&mut item);
    let mut v = item.to_value();
    jsv::set(&mut v, "name", json!(format!("The remains of {}", jsv::s_raw(Some(name)))));
    jsv::set(
        &mut v,
        "legacyRemains",
        json!({ "line": jsv::s_raw(Some(line)), "of": jsv::i(Some(of)), "name": jsv::s_raw(Some(name)) }),
    );
    v
}

/// `isRemainsItem(it)`.
pub fn is_remains_item(it: Option<&Value>) -> bool {
    jsv::strict_eq(g(it, "templateIndex"), Some(&json!(REMAINS_TEMPLATE))) && jsv::truthy(g(it, "legacyRemains"))
}

/// `bestSkillOf(person)`: the highest skill, the first of equals - or none.
pub fn best_skill_of(person: Option<&Value>) -> Option<usize> {
    let s = jsv::arr(g(person, "skills"));
    if !g(person, "skills").is_some_and(Value::is_array) {
        return None;
    }
    let mut best = 0;
    for i in 1..(SKILL_COUNT as usize).min(s.len()) {
        if jsv::i(s.get(i)) > jsv::i(s.get(best)) {
            best = i;
        }
    }
    Some(best)
}

/// `blessingOf(person, name)`: `{ of, name, skill, value }`.
pub fn blessing_of(person: &Value, name: &Value) -> Value {
    json!({
        "of": jsv::i(g(Some(person), "id")),
        "name": jsv::s_raw(Some(name)),
        "skill": best_skill_of(Some(person)).unwrap_or(0),
        "value": BLESSING_POINTS,
    })
}

fn blessing_value(b: &Value) -> f64 {
    jsv::max(0.0, jsv::min(BLESSING_POINTS, jsv::i(g(Some(b), "value")) as f64))
}

/// `blessedIn(entity, skill)`: what the house's blessings give `skill` on `entity` now, to its cap.
pub fn blessed_in(entity: Option<&Value>, skill: &Value) -> f64 {
    let k = jsv::i(Some(skill));
    let sum: f64 = jsv::list(entity, "legacyBlessings")
        .iter()
        .filter(|b| jsv::i(g(Some(b), "skill")) == k)
        .map(blessing_value)
        .sum();
    jsv::min(BLESSING_SKILL_MAX, sum)
}

/// `legacyFold(entity)`: worn heirlooms' armour on their parts and the blessings on the skills, as
/// `{ armorParts, skills }` (the entity mods' two channels this fold writes).
pub fn legacy_fold(rules: &ItemRules, entity: &Value) -> Value {
    let e = Some(entity);
    let slots = g(g(e, "equip"), "slots");
    let list: Vec<&Value> = if jsv::truthy(slots) {
        jsv::arr(slots).iter().collect()
    } else {
        jsv::list(e, "items").iter().filter(|it| !jsv::nullish(g(Some(it), "equipSlot"))).collect()
    };
    let worn: Vec<&Value> = list.into_iter().filter(|it| jsv::truthy(Some(it)) && is_heirloom(Some(it))).collect();
    let mut parts = [0.0; NUMBER_BODY_PARTS];
    let mut skills: Vec<(usize, f64)> = Vec::new();
    for it in worn {
        if jsv::str_of(g(Some(it), "group")) != Some("Armor") {
            continue;
        }
        let v = HEIRLOOM_ARMOR_PER_GEN * jsv::min(HEIRLOOM_GEN_MAX, jsv::i(g(g(Some(it), "heirloom"), "gen")) as f64);
        if v != 0.0 {
            if let Some(item) = Item::from_value(it) {
                for part in rules.armor_body_parts(&item) {
                    if let Some(slot) = parts.get_mut(part as usize) {
                        *slot += v;
                    }
                }
            }
        }
    }
    for b in jsv::list(e, "legacyBlessings") {
        let k = jsv::i(g(Some(b), "skill"));
        if k >= 0 && (k as f64) < SKILL_COUNT {
            let k = k as usize;
            let had = skills.iter().find(|(x, _)| *x == k).map_or(0.0, |(_, v)| *v);
            let v = jsv::min(BLESSING_SKILL_MAX, had + blessing_value(b));
            match skills.iter_mut().find(|(x, _)| *x == k) {
                Some(slot) => slot.1 = v,
                None => skills.push((k, v)),
            }
        }
    }
    skills.sort_by_key(|(k, _)| *k);
    let skills: serde_json::Map<String, Value> =
        skills.into_iter().map(|(k, v)| (k.to_string(), jsv::num(v))).collect();
    json!({ "armorParts": parts.iter().map(|x| jsv::num(*x)).collect::<Vec<_>>(), "skills": skills })
}

/// `heirloomWeaponDamage(weapon, damage)`: a worn heirloom weapon's damage, its generations' percent on the roll.
pub fn heirloom_weapon_damage(weapon: Option<&Value>, damage: f64) -> f64 {
    if !is_heirloom(weapon) {
        return damage;
    }
    let pct = HEIRLOOM_DAMAGE_PER_GEN * jsv::min(HEIRLOOM_GEN_MAX, jsv::i(g(g(weapon, "heirloom"), "gen")) as f64);
    if pct != 0.0 {
        (damage * (1.0 + pct / 100.0)).trunc()
    } else {
        damage
    }
}

/// `heirloomLine(it)`: the heirloom's line in an item's card, or none.
pub fn heirloom_line(it: Option<&Value>) -> Option<String> {
    if !is_heirloom(it) {
        return None;
    }
    let h = g(it, "heirloom");
    let gen = jsv::i(g(h, "gen"));
    let house = house_word(g(h, "house"));
    let of = if house.is_empty() { String::new() } else { format!(" of {house}") };
    let carried = if gen != 0 {
        format!("carried home {gen} {}", if gen == 1 { "time" } else { "times" })
    } else {
        "not yet carried home".into()
    };
    Some(format!("Heirloom of the house{of}, first borne by {} and {carried}.", jsv::s_raw(g(h, "from"))))
}
