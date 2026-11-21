//! RVN-GEAR (`src/systems/revenant/revenantGear.js`): a sworn revenant's kit - its ten slots, which piece fits
//! which, the metal and rarity its rank may bear, the refusal the page shows, the saved kit read back, what it wears
//! and the power its kit lends an errand.

use dfo_items::equip::{slot, Hands};
use dfo_items::{Item, ItemRules};
use serde_json::{Map, Value};

use super::js::{get, i32_of, int, t, truthy};
use super::kinds::is_class_enemy_id;

/// `GEAR_SLOTS`: each key, its label and the equip slot it fills (the charm has none of its own).
pub const GEAR_SLOTS: [(&str, &str, Option<i32>); 10] = [
    ("weapon", "Weapon", Some(slot::RIGHT_HAND)),
    ("shield", "Shield", Some(slot::LEFT_HAND)),
    ("head", "Helm", Some(slot::HEAD)),
    ("rightArm", "Right pauldron", Some(slot::RIGHT_ARM)),
    ("leftArm", "Left pauldron", Some(slot::LEFT_ARM)),
    ("body", "Cuirass", Some(slot::CHEST_ARMOR)),
    ("hands", "Gauntlets", Some(slot::GLOVES)),
    ("legs", "Greaves", Some(slot::LEGS_ARMOR)),
    ("feet", "Boots", Some(slot::FEET)),
    ("charm", "Charm", None),
];

/// `GEAR_KEYS`.
pub fn gear_keys() -> impl Iterator<Item = &'static str> {
    GEAR_SLOTS.iter().map(|s| s.0)
}

/// `isGearKey(k)`.
pub fn is_gear_key(k: &str) -> bool {
    gear_keys().any(|x| x == k)
}

/// `gearLabel(key)`.
pub fn gear_label(key: &str) -> String {
    GEAR_SLOTS.iter().find(|s| s.0 == key).map_or(key, |s| s.1).to_string()
}

/// `GEAR`.
pub const METAL_CAP: [i32; 6] = [0, 2, 4, 6, 8, 9];
pub const RARITY_CAP: [i32; 6] = [0, 1, 2, 2, 3, 3];
pub const POWER_PIECE: f64 = 0.05;
pub const POWER_TIER: [f64; 4] = [0.0, 0.1, 0.2, 0.35];
pub const POWER_MAX: f64 = 2.0;

/// `metalName(i)`.
pub fn metal_name(i: i32) -> &'static str {
    match i {
        0 => "Iron",
        1 => "Steel",
        2 => "Silver",
        3 => "Elven",
        4 => "Dwarven",
        5 => "Mithril",
        6 => "Adamantium",
        7 => "Ebony",
        8 => "Orcish",
        _ => "Daedric",
    }
}

/// `tierWord(i)`.
pub fn tier_word(i: i32) -> &'static str {
    match i {
        i if i <= 0 => "Common",
        1 => "Magic",
        2 => "Rare",
        _ => "Legendary",
    }
}

const ROMAN: [&str; 6] = ["", "I", "II", "III", "IV", "V"];

/// `armedKind(mobileType)`: a kind that wields weapons and wears armour (`equipmentVariantFor` has a variant).
pub fn armed_kind(t: Option<&Value>) -> bool {
    let Some(x) = int(t) else { return false };
    let t = x as i64;
    if is_class_enemy_id(t) {
        return true;
    }
    matches!(t, 7 | 21 | 8 | 12 | 24)
}

fn item(v: &Value) -> Option<Item> {
    Item::from_value(v)
}

/// `meleeWeapon(item)`: a melee weapon (a dagger to a war axe, or the mod's own).
pub fn melee_weapon(rules: &ItemRules, v: &Value) -> bool {
    get(Some(v), "group").and_then(Value::as_str) == Some("Weapons")
        && int(get(Some(v), "templateIndex")).is_some_and(|ti| {
            (113.0..=128.0).contains(&ti)
                || matches!(rules.rri.class(Some(ti)).map(|c| &c.kind), Some(dfo_items::rri::ClassKind::Weapon { .. }))
        })
}

/// `needsBothHands(item)`.
pub fn needs_both_hands(rules: &ItemRules, v: Option<&Value>) -> bool {
    let Some(v) = v.filter(|v| truthy(Some(v))) else { return false };
    get(Some(v), "group").and_then(Value::as_str) == Some("Weapons")
        && item(v).is_some_and(|it| rules.item_hands(&it, false) == Hands::Both)
}

/// `gearKeyOf(item)`: the slot a piece fills, or `None`.
pub fn gear_key_of(rules: &ItemRules, v: Option<&Value>) -> Option<&'static str> {
    let v = v.filter(|v| v.is_object() || v.is_array())?;
    let group = get(Some(v), "group").and_then(Value::as_str);
    match group {
        Some("Weapons") => melee_weapon(rules, v).then_some("weapon"),
        Some("Jewellery") => item(v).is_some_and(|it| rules.wearable(&it, false)).then_some("charm"),
        Some("Armor") => {
            let empty: Vec<Option<Item>> = vec![None; slot::COUNT];
            let s = item(v).map_or(slot::NONE, |it| rules.equip_slot(&empty, &it, false));
            GEAR_SLOTS.iter().find(|g| g.2 == Some(s)).map(|g| g.0)
        }
        _ => None,
    }
}

/// `gearMetal(item)`.
pub fn gear_metal(v: Option<&Value>) -> i32 {
    match get(v, "group").and_then(Value::as_str) {
        Some("Weapons") => int(get(v, "material")).map_or(0, |m| m.clamp(0.0, 9.0) as i32),
        Some("Armor") => {
            let m = get(v, "material").and_then(Value::as_f64).unwrap_or(f64::NAN);
            dfo_items::armor::plate_metal(m).map_or(0, |x| x as i32)
        }
        _ => 0,
    }
}

/// `gearTier(item)`: common 0 to legendary 3, 4 for any other.
pub fn gear_tier(v: Option<&Value>) -> i32 {
    let r = v.and_then(item).map_or_else(|| "common".to_string(), |it| dfo_items::rarity::rarity_of(&it));
    ["common", "magic", "rare", "legendary"].iter().position(|x| *x == r).map_or(4, |i| i as i32)
}

/// `gearRankNeeded(item)`.
pub fn gear_rank_needed(v: Option<&Value>) -> Option<i32> {
    let (m, tier) = (gear_metal(v), gear_tier(v));
    (1..=5).find(|r| m <= METAL_CAP[*r as usize] && tier <= RARITY_CAP[*r as usize])
}

/// `brokenPiece(item)`.
pub fn broken_piece(v: Option<&Value>) -> bool {
    truthy(v) && super::js::fin(get(v, "currentCondition")).is_some_and(|c| c <= 0.0)
}

fn holds_shield(rules: &ItemRules, gear: Option<&Value>) -> bool {
    let w = get(gear, "weapon");
    truthy(w) && !broken_piece(w) && !needs_both_hands(rules, w)
}

/// `gearRefusal(r, item, { gear, kindName })`: why it will not take a piece, or `None`. `gear` defaults to its
/// companion's.
pub fn gear_refusal(
    rules: &ItemRules,
    r: Option<&Value>,
    v: Option<&Value>,
    gear: Option<&Value>,
    kind_name: Option<&str>,
) -> Option<String> {
    let s = |x: &str| Some(x.to_string());
    if !truthy(get(r, "sworn")) {
        return s("It is no longer sworn to you.");
    }
    let empty = Value::Object(Map::new());
    let gear = gear.or_else(|| get(get(r, "companion"), "gear").filter(|g| !g.is_null())).unwrap_or(&empty);
    if get(get(r, "companion"), "state").and_then(Value::as_str) == Some("errand") {
        return s("It is abroad with its kit.");
    }
    let Some(key) = gear_key_of(rules, v) else { return s("It can only use a melee weapon, armor or a charm.") };
    if truthy(get(v, "questItem")) {
        return s("A quest item stays with you.");
    }
    let fade = get(v, "timeForItemToDisappear").filter(|x| !x.is_null());
    if fade.is_some_and(|f| f.as_f64() != Some(0.0)) {
        return s("A summoned piece fades in any hand but yours.");
    }
    if gear_tier(v) > 3 {
        return s("It answers to you alone.");
    }
    if key != "charm" && !armed_kind(get(r, "mobileType")) {
        return Some(t(
            "{kind} wields no weapon and wears no armor, only a charm.",
            &[("kind", kind_name.unwrap_or("Its kind").into())],
        ));
    }
    if broken_piece(v) {
        return s("It is broken.");
    }
    let rank = i32_of(get(r, "rank")).clamp(1, 5) as usize;
    let (m, tier) = (gear_metal(v), gear_tier(v));
    let (over_metal, over_tier) = (m > METAL_CAP[rank], tier > RARITY_CAP[rank]);
    let need = ROMAN[gear_rank_needed(v).unwrap_or(5) as usize];
    if over_metal && over_tier {
        return Some(t(
            "It must rise to Rank {rank} to bear a {tier} piece of {metal}.",
            &[("rank", need.into()), ("tier", tier_word(tier).into()), ("metal", metal_name(m).into())],
        ));
    }
    if over_metal {
        return Some(t(
            "It must rise to Rank {rank} to bear {metal}.",
            &[("rank", need.into()), ("metal", metal_name(m).into())],
        ));
    }
    if over_tier {
        return Some(t(
            "It must rise to Rank {rank} to bear a {tier} piece.",
            &[("rank", need.into()), ("tier", tier_word(tier).into())],
        ));
    }
    let w = get(Some(gear), "weapon");
    if key == "shield" && (!truthy(w) || broken_piece(w)) {
        return s("Give it a one-handed weapon first.");
    }
    if key == "shield" && needs_both_hands(rules, w) {
        return s("Its weapon needs both hands.");
    }
    if key == "weapon" && needs_both_hands(rules, v) && truthy(get(Some(gear), "shield")) {
        return s("Take back its shield first.");
    }
    None
}

/// `sanitizeGear(g)`: each slot's piece that has a template.
pub fn sanitize_gear(g: Option<&Value>) -> Value {
    let mut out = Map::new();
    if !super::js::is_obj(g) {
        return Value::Object(out);
    }
    for key in gear_keys() {
        let it = get(g, key);
        if super::js::is_obj(it) && int(get(it, "templateIndex")).is_some() {
            out.insert(key.into(), it.cloned().unwrap_or(Value::Null));
        }
    }
    Value::Object(out)
}

/// `gearItems(gear)`: its pieces in slot order.
pub fn gear_items(gear: Option<&Value>) -> Vec<Value> {
    if !super::js::is_obj(gear) {
        return vec![];
    }
    gear_keys().filter_map(|k| get(gear, k).filter(|it| super::js::is_obj(Some(it))).cloned()).collect()
}

/// `wornGear(r)`: what it wears: a charm always, the rest only on an armed kind, never a broken piece, a shield only
/// beside a one-handed weapon.
pub fn worn_gear(rules: &ItemRules, r: Option<&Value>) -> Vec<(&'static str, Value)> {
    let gear = get(get(r, "companion"), "gear");
    if !truthy(gear) || !truthy(get(r, "sworn")) {
        return vec![];
    }
    let armed = armed_kind(get(r, "mobileType"));
    let mut out = Vec::new();
    for key in gear_keys() {
        let it = get(gear, key);
        if !super::js::is_obj(it) {
            continue;
        }
        if key != "charm" && !armed {
            continue;
        }
        if broken_piece(it) {
            continue;
        }
        if key == "shield" && !holds_shield(rules, gear) {
            continue;
        }
        out.push((key, it.cloned().unwrap_or(Value::Null)));
    }
    out
}

/// `gearPower(r)`: the power its worn kit lends an errand.
pub fn gear_power(rules: &ItemRules, r: Option<&Value>) -> f64 {
    let mut p = 0.0;
    for (_, it) in worn_gear(rules, r) {
        p += POWER_PIECE + POWER_TIER[gear_tier(Some(&it)).min(3) as usize];
    }
    POWER_MAX.min(super::js::round(p * 1000.0) / 1000.0)
}
