//! `src/systems/biography.js`: the character questions' effects (DFU's BiogFile commands) laid on a new character.
//!
//! The effects are the client's own grant at character creation (CLIENT-DECIDES in the report). The written backstory
//! (`generateBackstory`) is not ported: it rides the talk macros and the name banks, which no crate ports yet.

use dfo_items::ItemRules;
use serde_json::{Map, Value};

/// `SKILL_COUNT`.
pub const SKILL_COUNT: f64 = 35.0;
/// `SOCIAL_GROUP_COUNT` (src/formats/factionFile.js).
pub const SOCIAL_GROUP_COUNT: usize = 11;
/// The Arrow's template: it is minted of no material.
const ARROW_TEMPLATE: i64 = 131;
const ARMOR_NONE: f64 = -1.0;
const ARMOR_IRON: f64 = 512.0;

/// `ITEM_GROUP_BY_ID`: an IT command's group number.
pub const ITEM_GROUP_BY_ID: [&str; 29] = [
    "Drugs",
    "UselessItems1",
    "Armor",
    "Weapons",
    "MagicItems",
    "Artifacts",
    "MensClothing",
    "Books",
    "Furniture",
    "UselessItems2",
    "ReligiousItems",
    "Maps",
    "WomensClothing",
    "Paintings",
    "Gems",
    "PlantIngredients1",
    "PlantIngredients2",
    "CreatureIngredients1",
    "CreatureIngredients2",
    "CreatureIngredients3",
    "MiscellaneousIngredients1",
    "MetalIngredients",
    "MiscellaneousIngredients2",
    "Transportation",
    "Deeds",
    "Jewellery",
    "QuestItems",
    "MiscItems",
    "Currency",
];

/// The `XX n` commands that set one of the character's biography mods, and the field each sets.
const MODS: [(&str, &str); 6] = [
    ("RP", "biographyResistPoisonMod"),
    ("FT", "biographyFatigueMod"),
    ("RR", "biographyReactionMod"),
    ("RD", "biographyResistDiseaseMod"),
    ("MR", "biographyResistMagicMod"),
    ("TH", "biographyAvoidHitMod"),
];

/// `Number.parseInt(s, 10)`: a sign and the leading digits, NaN where there are none.
pub fn parse_int(s: Option<&str>) -> f64 {
    let Some(s) = s else { return f64::NAN };
    let s = s.trim_start();
    let (neg, rest) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let digits: &str = &rest[..rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len())];
    if digits.is_empty() {
        return f64::NAN;
    }
    let x: f64 = digits.parse().unwrap_or(f64::NAN);
    if neg {
        -x
    } else {
        x
    }
}

fn is_whole_numeral(s: &str) -> bool {
    let d = s.strip_prefix('-').unwrap_or(s);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
}

fn tokens(effect: &str) -> Vec<&str> {
    effect.split_whitespace().collect()
}

/// `weaponToArmorMaterial`: a weapon's material number as the armour material of the same metal.
pub fn weapon_to_armor_material(weapon_material: f64) -> f64 {
    if weapon_material.fract() != 0.0 || !(0.0..=9.0).contains(&weapon_material) {
        return ARMOR_NONE;
    }
    ARMOR_IRON + weapon_material
}

/// `isTextEffect`: a line of the written backstory, not a command.
pub fn is_text_effect(effect: &str) -> bool {
    matches!(effect.as_bytes().first(), Some(b'#' | b'!' | b'?'))
}

/// `tagEffect`: a text effect with its question's index after it.
pub fn tag_effect(effect: &str, question_index: f64) -> String {
    if is_text_effect(effect) {
        format!("{effect} {}", crate::js::num_str(question_index))
    } else {
        effect.to_string()
    }
}

/// An IT command's piece, for the host to mint (a weapon through `createWeapon`, a book through `createRandomBook`,
/// anything else at its template's value with its condition minted).
#[derive(Clone, Debug, PartialEq)]
pub struct BioItem {
    pub group: &'static str,
    pub template_index: i64,
    /// A weapon's material; an armour piece's as armour; `None` for any other piece.
    pub material: Option<f64>,
}

/// What one effect did: its kind's word (`None` where it was refused), and the piece an IT command asks for.
#[derive(Clone, Debug, PartialEq)]
pub struct Applied {
    pub kind: Option<&'static str>,
    pub item: Option<BioItem>,
}

fn ensure_reaction_state(m: &mut Map<String, Value>) {
    let zeros = || Value::Array(vec![Value::from(0); SOCIAL_GROUP_COUNT]);
    for k in ["sGroupReputations", "reactionMods"] {
        if !m.get(k).is_some_and(crate::js::truthy) {
            m.insert(k.into(), zeros());
        }
    }
}

fn add_at(list: Option<&mut Value>, i: usize, by: f64) {
    if let Some(Value::Array(a)) = list {
        if let Some(x) = a.get_mut(i) {
            // `null + by` is `by` in JS, as `undefined ?? 0` is
            let cur = if x.is_null() { 0.0 } else { x.as_f64().unwrap_or(f64::NAN) };
            *x = Value::from(cur + by);
        } else {
            // `list[i] = (list[i] ?? 0) + by` past the end: the JS grows the list with holes, read back as null
            a.resize(i, Value::Null);
            a.push(Value::from(by));
        }
    }
}

const fn done(kind: &'static str) -> Applied {
    Applied { kind: Some(kind), item: None }
}
const REFUSED: Applied = Applied { kind: None, item: None };

/// `applyBiographyEffect`: one effect laid on the character record (skills, gold, reputations, the biography
/// mods). An IT command's piece is answered for the host to mint and add.
pub fn apply_biography_effect(entity: &mut Value, effect: &str, rules: &ItemRules) -> Applied {
    let Some(m) = entity.as_object_mut() else { return REFUSED };
    if effect.is_empty() {
        return REFUSED;
    }
    ensure_reaction_state(m);
    let t = tokens(effect);
    let first = t.first().copied().unwrap_or("");
    if is_whole_numeral(first) && parse_int(Some(first)).is_finite() {
        let n = parse_int(Some(first));
        let by = parse_int(t.get(1).copied());
        if !by.is_finite() || !(0.0..SKILL_COUNT).contains(&n) {
            return REFUSED;
        }
        add_at(m.get_mut("skills"), n as usize, by);
        return done("skill");
    }
    if effect.starts_with("GP") {
        let arg = if t.len() > 2 { Some(format!("{}{}", t[1], t[2])) } else { t.get(1).map(|s| s.to_string()) };
        let v = parse_int(arg.as_deref());
        if !v.is_finite() {
            return REFUSED;
        }
        let gold = m.get("goldPieces").and_then(Value::as_f64).unwrap_or(0.0);
        match arg.as_deref().and_then(|a| a.bytes().next()) {
            Some(b'+') => {
                m.insert("goldPieces".into(), Value::from(gold + v.abs()));
            }
            Some(b'-') => {
                m.insert("goldPieces".into(), Value::from((gold - v.abs()).max(0.0)));
            }
            _ => {}
        }
        return done("gold");
    }
    if effect.starts_with("IT") {
        let [g, gi, mat] = [1, 2, 3].map(|i| parse_int(t.get(i).copied()));
        if ![g, gi, mat].iter().all(|x| x.is_finite()) {
            return REFUSED;
        }
        let group = (g.fract() == 0.0 && (0.0..29.0).contains(&g)).then(|| ITEM_GROUP_BY_ID[g as usize]);
        let row = group.and_then(|grp| {
            let j = (gi >= 0.0 && gi.fract() == 0.0).then_some(gi as usize)?;
            rules.book.template_for(grp, j).map(|t| (grp, t.index))
        });
        let Some((group, ti)) = row else { return REFUSED };
        let material = match group {
            "Weapons" if ti == ARROW_TEMPLATE => Some(0.0),
            "Weapons" => Some(mat),
            "Armor" => Some(weapon_to_armor_material(mat)),
            _ => None,
        };
        return Applied { kind: Some("item"), item: Some(BioItem { group, template_index: ti, material }) };
    }
    if effect.starts_with('r') {
        let amount = parse_int(t.get(1).copied());
        if !amount.is_finite() {
            return REFUSED;
        }
        if effect.as_bytes().get(1) == Some(&b'f') {
            let id = parse_int(first.split('f').nth(1));
            if !id.is_finite() {
                return REFUSED;
            }
            let list = m.entry("pendingFactionRep").or_insert_with(|| Value::Array(Vec::new()));
            if let Value::Array(a) = list {
                a.push(serde_json::json!({ "id": id, "amount": amount }));
            }
            return done("factionRep");
        }
        let id = parse_int(first.split('r').nth(1));
        let len = m.get("sGroupReputations").and_then(Value::as_array).map_or(0, Vec::len) as f64;
        if !id.is_finite() || id < 0.0 || id >= len {
            return REFUSED;
        }
        add_at(m.get_mut("sGroupReputations"), id as usize, amount);
        return done("socialRep");
    }
    for (cmd, field) in MODS {
        if !effect.starts_with(cmd) {
            continue;
        }
        let v = parse_int(t.get(1).copied());
        if !v.is_finite() {
            return REFUSED;
        }
        m.insert(field.into(), Value::from(v));
        return done(cmd);
    }
    if is_text_effect(effect) {
        return done("text");
    }
    if ["AE", "AF", "AO"].iter().any(|p| effect.starts_with(p)) {
        return done("unimplemented");
    }
    REFUSED
}

/// `digestRepChanges`: what the effects add to each of the first `groups` social groups' standing.
pub fn digest_rep_changes(effects: &[String], groups: usize) -> Vec<f64> {
    let mut out = vec![0.0; groups];
    for e in effects {
        let t = tokens(e);
        if !e.starts_with('r') || e.as_bytes().get(1) == Some(&b'f') || t.len() < 2 {
            continue;
        }
        let id = parse_int(t[0].split('r').nth(1));
        let amount = parse_int(Some(t[1]));
        if id.is_finite() && amount.is_finite() && id >= 0.0 && id < groups as f64 {
            out[id as usize] += amount;
        }
    }
    out
}

/// `biographySkillBonuses`: what the effects add to each skill.
pub fn biography_skill_bonuses(effects: &[String]) -> Vec<f64> {
    let mut out = vec![0.0; SKILL_COUNT as usize];
    for e in effects {
        let t = tokens(e);
        let first = t.first().copied().unwrap_or("");
        if !is_whole_numeral(first) {
            continue;
        }
        let (id, by) = (parse_int(Some(first)), parse_int(t.get(1).copied()));
        if id.fract() == 0.0 && (0.0..SKILL_COUNT).contains(&id) && by.is_finite() {
            out[id as usize] += by;
        }
    }
    out
}
