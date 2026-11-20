//! The affix lines (`src/systems/loot/lootRarity.js` "the affixes"): each kind's name slot, words and label, the draws over the lines a
//! piece may still take, the leans (a skill to the item's own, a garment's standing to its dress, an armour family's
//! weights), and `rollAffixes`.
// The JS's comparisons are kept as written: a NaN reads false through them, as it does there.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use std::collections::HashSet;

use dfo_items::lawdata::LawData;
use dfo_items::Item;
use dfo_sheet::skills::id as sk;
use serde_json::{json, Value};

use super::{dress_class_of, is_garment, Ladder};
use crate::shared::js;

/// The kinds the ladder's pools draw from, in their order (every kind but a technique).
pub const AFFIX_IDS: [&str; 17] = [
    "damage",
    "armor",
    "weight",
    "stat",
    "resist",
    "skill",
    "elemental",
    "leech",
    "thorns",
    "focus",
    "slayer",
    "standing",
    "warmth",
    "dry",
    "castSpeed",
    "potency",
    "wellspring",
];

/// The five elements a resistance line names.
pub const RESIST_ELEMENTS: [&str; 5] = ["fire", "frost", "shock", "poison", "magic"];
/// The elements a weapon's blow may carry.
pub const PROC_ELEMENTS: [&str; 3] = ["fire", "frost", "shock"];
/// The kinds of foe a slayer's edge is for.
pub const SLAYER_FOES: [&str; 4] = ["undead", "daedra", "humanoid", "animal"];
/// The five social groups a standing line names (FactionFile.SocialGroups 0..4).
pub const STANDING_GROUPS: [&str; 5] = ["commoners", "merchants", "scholars", "nobility", "underworld"];

/// A kind's name slot: "prefix", "suffix", or none (a technique).
pub fn slot(id: &str) -> Option<&'static str> {
    Some(match id {
        "damage" | "armor" | "weight" | "elemental" | "thorns" | "focus" | "warmth" | "dry" | "potency" => "prefix",
        "stat" | "resist" | "skill" | "leech" | "slayer" | "standing" | "castSpeed" | "wellspring" => "suffix",
        _ => return None,
    })
}

/// A kind that does something (the powers' and the casters'): never in the roll's own draw, never names a piece.
pub fn is_proc(id: &str) -> bool {
    LawData::get().affix_kinds.get(id).is_some_and(|k| k.proc)
}

/// A technique's kind.
pub fn is_technique(id: &str) -> bool {
    LawData::get().affix_kinds.get(id).is_some_and(|k| k.technique)
}

/// A kind whose reader is Climates & Calories'.
pub fn is_survival(id: &str) -> bool {
    matches!(id, "warmth" | "dry")
}

/// A kind's groups.
pub fn groups(id: &str) -> &'static [String] {
    LawData::get().affix_kinds.get(id).map_or(&[], |k| k.groups.as_slice())
}

/// A kind's whole param list (`AFFIX_KINDS[id].params`), `None` for a kind with none.
pub fn params(id: &str) -> Option<&'static [Value]> {
    LawData::get().affix_kinds.get(id).and_then(|k| k.params.as_deref())
}

/// `AFFIX_RANGES[id][tier]`.
pub fn band(id: &str, tier: &str) -> Option<[f64; 2]> {
    LawData::get().affix_ranges.get(id).and_then(|m| m.get(tier)).copied()
}

/// `BAND[tier] ?? 0`.
pub fn band_index(tier: &str) -> usize {
    match tier {
        "rare" => 1,
        "legendary" => 2,
        _ => 0,
    }
}

fn three(w: [&'static str; 3], band: usize) -> Option<String> {
    w.get(band).map(|s| s.to_string())
}

/// `AFFIX_KINDS[id].word(band, param)`: the name-word a line contributes.
pub fn word(id: &str, band: usize, param: Option<&Value>) -> Option<String> {
    let p = param.and_then(Value::as_str).unwrap_or("");
    let w: [&str; 3] = match (id, p) {
        ("damage", _) => ["Soldier's", "Warrior's", "Slayer's"],
        ("armor", _) => ["Sentinel's", "Guardian's", "Bulwark"],
        ("weight", _) => ["Porter's", "Mule's", "Giant's"],
        ("stat", "strength") => ["of the Ox", "of the Bear", "of the Titan"],
        ("stat", "intelligence") => ["of the Owl", "of the Sage", "of the Archmage"],
        ("stat", "willpower") => ["of the Oak", "of Iron Will", "of the Unbroken"],
        ("stat", "agility") => ["of the Cat", "of the Falcon", "of the Wind"],
        ("stat", "endurance") => ["of the Boar", "of the Mountain", "of the Ageless"],
        ("stat", "personality") => ["of the Peacock", "of the Silver Tongue", "of Kings"],
        ("stat", "speed") => ["of the Hare", "of the Stag", "of Lightning"],
        ("stat", "luck") => ["of the Fox", "of Fortune", "of the Gods"],
        ("resist", "fire") => ["of Embers", "of Flame", "of the Inferno"],
        ("resist", "frost") => ["of Rime", "of Winter", "of the Glacier"],
        ("resist", "shock") => ["of Sparks", "of Storms", "of the Tempest"],
        ("resist", "poison") => ["of Venom", "of the Serpent", "of the Antidote"],
        ("resist", "magic") => ["of Warding", "of the Ward", "of Negation"],
        ("skill", _) => ["of Practice", "of Skill", "of Mastery"],
        ("elemental", "fire") => ["Smouldering", "Burning", "Infernal"],
        ("elemental", "frost") => ["Chilling", "Freezing", "Glacial"],
        ("elemental", "shock") => ["Sparking", "Crackling", "Thundering"],
        ("leech", _) => ["of Leeching", "of the Leech", "of the Vampire"],
        ("thorns", _) => ["Barbed", "Spiked", "Thorned"],
        ("focus", _) => ["Adept's", "Magister's", "Sorcerer's"],
        ("slayer", "undead") => ["of Rest", "of the Gravewatch", "of Exorcism"],
        ("slayer", "daedra") => ["of Banishing", "of the Exile", "of Oblivion's Bane"],
        ("slayer", "humanoid") => ["of the Duelist", "of the Headsman", "of the Warlord"],
        ("slayer", "animal") => ["of the Hunt", "of the Huntsman", "of the Wild Hunt"],
        ("standing", "commoners") => ["of the Village", "of the Commons", "of the People"],
        ("standing", "merchants") => ["of Trade", "of the Market", "of the Guildhall"],
        ("standing", "scholars") => ["of Letters", "of the Library", "of the College"],
        ("standing", "nobility") => ["of the Court", "of the Peerage", "of the Crown"],
        ("standing", "underworld") => ["of the Alley", "of the Shadows", "of the Underworld"],
        ("warmth", _) => ["Lined", "Quilted", "Fur-lined"],
        ("dry", _) => ["Waxed", "Oiled", "Stormproof"],
        ("castSpeed", _) => ["of Quickening", "of Alacrity", "of the Swift Hand"],
        ("potency", _) => ["Evoker's", "Battlemage's", "Warlock's"],
        ("wellspring", _) => ["of the Spring", "of the Wellspring", "of the Font"],
        ("technique", _) => {
            return Some(
                dfo_combat::technique::roster::technique_by_id(p).map_or(String::new(), |t| t.name.to_string()),
            )
        }
        _ => return None,
    };
    three(w, band)
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// `AFFIX_KINDS[a.id].label(a)`: the tooltip line of a line (no validation: `affix_label` validates).
pub fn label_of(a: &Value) -> String {
    let id = a.get("id").and_then(Value::as_str).unwrap_or("");
    let v = js::template_string(a.get("value"));
    let pv = a.get("param");
    let p = pv.and_then(Value::as_str).unwrap_or("");
    match id {
        "damage" => format!("+{v}% damage"),
        "armor" => format!("+{v} armor"),
        "weight" => format!("+{v}% carrying capacity"),
        "stat" => format!("+{v} {}", cap(&js::template_string(pv))),
        "resist" => format!("+{v}% {} resistance", cap(&js::template_string(pv))),
        "skill" => {
            let name = pv
                .and_then(Value::as_f64)
                .and_then(js::index_of)
                .and_then(|i| dfo_sheet::skills::SKILL_NAMES_EN.get(i as usize))
                .copied()
                .unwrap_or("Skill");
            format!("+{v} {name}")
        }
        "elemental" => format!("+{v} {} damage", cap(&js::template_string(pv))),
        "leech" => format!("{v}% life leech on this weapon's own blows"),
        "thorns" => format!("{v} thorns"),
        "focus" => format!("-{v}% spell cost"),
        "slayer" => {
            let noun = match p {
                "undead" => "the undead",
                "daedra" => "daedra",
                "humanoid" => "humanoids",
                "animal" => "animals",
                _ => "undefined",
            };
            format!("+{v}% damage vs {noun}")
        }
        "standing" => {
            let name = match p {
                "commoners" => "Commoners",
                "merchants" => "Merchants",
                "scholars" => "Scholars",
                "nobility" => "the Nobility",
                "underworld" => "the Underworld",
                _ => "undefined",
            };
            format!("+{v} standing with {name}")
        }
        "warmth" => format!("+{v} warmth"),
        "dry" => format!("{v}% weatherproof"),
        "castSpeed" => format!("+{v}% casting speed"),
        "potency" => format!("+{v}% spell damage"),
        "wellspring" => format!("{v}% magicka on a kill"),
        "technique" => {
            let name = dfo_combat::technique::roster::technique_by_id(p).map_or("Technique", |t| t.name);
            format!("{name} +{v}%")
        }
        _ => String::new(),
    }
}

/// `validAffix(a)`.
pub fn valid_affix(a: &Value) -> bool {
    dfo_items::rarity::valid_affix(Some(a))
}

/// `affixLabel(a)`: '' for a malformed line.
pub fn affix_label(a: &Value) -> String {
    if valid_affix(a) {
        label_of(a)
    } else {
        String::new()
    }
}

/// `affixWord(a, tier)`: '' for a malformed line.
pub fn affix_word(a: &Value, tier: &str) -> String {
    if !valid_affix(a) {
        return String::new();
    }
    let id = a.get("id").and_then(Value::as_str).unwrap_or("");
    word(id, band_index(tier), a.get("param")).unwrap_or_default()
}

/// `rangeInt(min, max, rolls)`: one roll.
pub fn range_int(min: f64, max: f64, rolls: &mut dyn FnMut() -> f64) -> f64 {
    min + (rolls() * (max + 1.0 - min)).floor()
}

/// `pick(list, rolls)`: one roll; `None` for an empty list.
pub fn pick<T: Clone>(list: &[T], rolls: &mut dyn FnMut() -> f64) -> Option<T> {
    let r = rolls();
    list.get((r * list.len() as f64).floor() as usize).cloned()
}

/// `pickByLines(pool, linesOf, rolls)`: one roll over the kinds weighed by their lines.
pub fn pick_by_lines(
    pool: &[&'static str],
    lines_of: impl Fn(&str) -> f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<&'static str> {
    let weights: Vec<f64> = pool.iter().map(|id| js::max(0.0, lines_of(id))).collect();
    let mut r = rolls() * weights.iter().sum::<f64>();
    let mut last = pool.len().checked_sub(1)?;
    // the roll is taken first, as the JS takes it even from an empty pool
    for (i, w) in weights.iter().enumerate() {
        if *w > 0.0 {
            last = i;
        }
        if r < *w {
            return Some(pool[i]);
        }
        r -= w;
    }
    Some(pool[last])
}

/// `pickWeighted(list, weightOf, rolls)`: one roll spread over the weights; the even pick when none weighs.
pub fn pick_weighted(
    list: &[Value],
    weight_of: impl Fn(&Value) -> f64,
    rolls: &mut dyn FnMut() -> f64,
) -> Option<Value> {
    let r = rolls();
    let w: Vec<f64> = list.iter().map(|x| js::max(0.0, weight_of(x))).collect();
    let sum: f64 = w.iter().sum();
    if !(sum > 0.0) {
        return list.get((r * list.len() as f64).floor() as usize).cloned();
    }
    let mut at = r * sum;
    for (i, x) in list.iter().enumerate() {
        if at < w[i] {
            return Some(x.clone());
        }
        at -= w[i];
    }
    list.last().cloned()
}

/// An armour family's lean: the first line's chance to be the armour, a weight per kind, a weight per attribute and
/// per element.
#[derive(Clone, Copy, Debug)]
pub struct Lean {
    pub own: f64,
    pub kinds: &'static [(&'static str, f64)],
    pub stat: &'static [(&'static str, f64)],
    pub resist: &'static [(&'static str, f64)],
}

fn get(t: &[(&str, f64)], k: &str) -> Option<f64> {
    t.iter().find(|(x, _)| *x == k).map(|(_, v)| *v)
}

/// `ARMOR_LEAN` by family: leather, chain, plate.
pub const ARMOR_LEAN: [Lean; 3] = [
    Lean {
        own: 0.35,
        kinds: &[("armor", 0.5), ("weight", 2.0), ("stat", 1.5), ("resist", 0.75)],
        stat: &[("agility", 3.0), ("speed", 3.0), ("luck", 1.5), ("strength", 0.5), ("endurance", 0.5)],
        resist: &[("poison", 2.0), ("frost", 1.5)],
    },
    Lean {
        own: 0.5,
        kinds: &[("resist", 2.0)],
        stat: &[("endurance", 2.0), ("agility", 1.5), ("willpower", 1.5)],
        resist: &[("magic", 2.0), ("fire", 1.5), ("frost", 1.5), ("shock", 0.5)],
    },
    Lean {
        own: 0.65,
        kinds: &[("armor", 3.0), ("weight", 2.0), ("stat", 1.25), ("resist", 0.75)],
        stat: &[("strength", 3.0), ("endurance", 3.0), ("agility", 0.4), ("speed", 0.4)],
        resist: &[("fire", 2.0), ("frost", 1.5), ("shock", 0.5), ("magic", 0.75)],
    },
];

pub const SKILL_OWN_SHARE: f64 = 0.5;
pub const SKILL_KIN_SHARE: f64 = 0.85;
pub const STANDING_OWN_SHARE: f64 = 0.5;

const STRIKE_KIN: &[usize] = &[sk::CRITICAL_STRIKE, sk::BACKSTABBING, sk::DODGING];
const BODY_KIN: &[usize] = &[
    sk::SHORT_BLADE,
    sk::LONG_BLADE,
    sk::HAND_TO_HAND,
    sk::AXE,
    sk::BLUNT_WEAPON,
    sk::ARCHERY,
    sk::CRITICAL_STRIKE,
    sk::DODGING,
    sk::RUNNING,
    sk::JUMPING,
    sk::CLIMBING,
    sk::SWIMMING,
];
const MIND_KIN: &[usize] = &[
    sk::DESTRUCTION,
    sk::RESTORATION,
    sk::ILLUSION,
    sk::ALTERATION,
    sk::THAUMATURGY,
    sk::MYSTICISM,
    sk::ETIQUETTE,
    sk::STREETWISE,
    sk::MERCANTILE,
    sk::LOCKPICKING,
    sk::PICKPOCKET,
    sk::STEALTH,
    sk::MEDICAL,
];
const JEWEL_KIN: &[usize] = &[
    sk::DESTRUCTION,
    sk::RESTORATION,
    sk::ILLUSION,
    sk::ALTERATION,
    sk::THAUMATURGY,
    sk::MYSTICISM,
    sk::ETIQUETTE,
    sk::STREETWISE,
    sk::MERCANTILE,
    sk::LOCKPICKING,
    sk::PICKPOCKET,
    sk::STEALTH,
    sk::MEDICAL,
    sk::HAND_TO_HAND,
    sk::CRITICAL_STRIKE,
];
const STREET_KIN: &[usize] =
    &[sk::ETIQUETTE, sk::STREETWISE, sk::MERCANTILE, sk::STEALTH, sk::PICKPOCKET, sk::LOCKPICKING, sk::MEDICAL];
const FEET_KIN: &[usize] = &[sk::RUNNING, sk::JUMPING, sk::CLIMBING, sk::SWIMMING, sk::STEALTH];

fn includes(list: &[Value], v: &Value) -> bool {
    list.iter().any(|x| js::strict_eq(Some(x), Some(v)))
}

fn key(id: &str, p: &Value) -> String {
    format!("{id}:{}", js::value_to_string(p))
}

/// `within(list, from, to)` of the one-roll pickers.
fn within(list: &[Value], r: f64, from: f64, to: f64) -> Option<Value> {
    let n = list.len() as f64;
    let i = js::min(n - 1.0, (((r - from) / (to - from)) * n).floor());
    if i < 0.0 {
        return None;
    }
    list.get(i as usize).cloned()
}

impl Ladder<'_> {
    /// `kindParams(id, item)`: the params a kind may name on this piece, `None` for a kind with none.
    pub fn kind_params(&self, id: &str, item: &Item) -> Option<Vec<Value>> {
        self.rules.kind_params(Some(&Value::from(id)), item)
    }

    /// `kindLines(id, item, held)`: the lines a kind may still give past those held.
    pub fn kind_lines(&self, id: &str, item: &Item, held: &[Value]) -> f64 {
        let is = |a: &Value| a.get("id").and_then(Value::as_str) == Some(id);
        match self.kind_params(id, item) {
            None => {
                if held.iter().any(is) {
                    0.0
                } else {
                    1.0
                }
            }
            Some(params) => {
                params.iter().filter(|p| !held.iter().any(|a| is(a) && js::strict_eq(a.get("param"), Some(p)))).count()
                    as f64
            }
        }
    }

    /// `drawWeight(id, item, held, lean)`: a number kind its lines (times its family's weight), a kind that does
    /// something one while it has a line to give.
    pub fn draw_weight(&self, id: &str, item: &Item, held: &[Value], lean: Option<&Lean>) -> f64 {
        let n = self.kind_lines(id, item, held);
        if is_proc(id) {
            n.min(1.0)
        } else {
            n * lean.and_then(|l| get(l.kinds, id)).unwrap_or(1.0)
        }
    }

    /// `armorLean(item)`: a piece of armour's family's lean, `None` for anything not armour.
    pub fn armor_lean(&self, item: &Item) -> Option<&'static Lean> {
        if !item.in_group("Armor") {
            return None;
        }
        let f = dfo_items::armor::family_of_native(self.rules.rri.native_material(item))?;
        ARMOR_LEAN.get(f as usize)
    }

    /// `skillKin(item, {fists})`: a weapon's own skill and its kin.
    pub fn skill_kin(&self, item: &Item, fists: bool) -> (Option<i64>, &'static [usize]) {
        if item.in_group("Weapons") {
            let ti = item.get("templateIndex").and_then(Value::as_f64);
            return (dfo_items::weapons::weapon_skill_used(ti, &self.rules.rri), STRIKE_KIN);
        }
        if item.in_group("Armor") {
            return (None, BODY_KIN);
        }
        if item.in_group("Jewellery") {
            return (None, if fists { JEWEL_KIN } else { MIND_KIN });
        }
        if is_garment(item) {
            return (None, if self.garment_on_feet(item) { FEET_KIN } else { STREET_KIN });
        }
        (None, &[])
    }

    /// `pickSkill(item, free, rolls, fists)`: one roll - the item's own skill, its kin, then any.
    pub fn pick_skill(
        &self,
        item: &Item,
        free: &[Value],
        rolls: &mut dyn FnMut() -> f64,
        fists: bool,
    ) -> Option<Value> {
        let r = rolls();
        let (own, kin) = self.skill_kin(item, fists);
        let own_v = own.map(Value::from);
        let own_free = own_v.as_ref().is_some_and(|o| includes(free, o));
        if own_free && r < SKILL_OWN_SHARE {
            return own_v;
        }
        let near: Vec<Value> = kin.iter().map(|s| Value::from(*s as i64)).filter(|s| includes(free, s)).collect();
        let lo = if own_free { SKILL_OWN_SHARE } else { 0.0 };
        if !near.is_empty() && r < SKILL_KIN_SHARE {
            return within(&near, r, lo, SKILL_KIN_SHARE);
        }
        within(free, r, if near.is_empty() { lo } else { SKILL_KIN_SHARE }, 1.0)
    }

    /// `pickStanding(item, free, rolls)`: one roll - the dress's own groups half the time, else any free group.
    pub fn pick_standing(&self, item: &Item, free: &[Value], rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
        let r = rolls();
        let lean: &[&str] = match dress_class_of(item) {
            Some("common") => &["commoners"],
            Some("fine") => &["nobility", "merchants"],
            Some("religious") => &["scholars"],
            _ => &[],
        };
        let lean: Vec<Value> = lean.iter().map(|g| Value::from(*g)).filter(|g| includes(free, g)).collect();
        if !lean.is_empty() && r < STANDING_OWN_SHARE {
            return within(&lean, r, 0.0, STANDING_OWN_SHARE);
        }
        within(free, r, if lean.is_empty() { 0.0 } else { STANDING_OWN_SHARE }, 1.0)
    }

    /// `leanedParam(lean, id, free, rolls)`: a stat's or a resistance's param on a family's lean, else the even pick.
    pub fn leaned_param(
        &self,
        lean: Option<&Lean>,
        id: &str,
        free: &[Value],
        rolls: &mut dyn FnMut() -> f64,
    ) -> Option<Value> {
        match (lean, id) {
            (Some(l), "stat") => pick_weighted(free, |p| get(l.stat, p.as_str().unwrap_or("")).unwrap_or(1.0), rolls),
            (Some(l), "resist") => {
                pick_weighted(free, |p| get(l.resist, p.as_str().unwrap_or("")).unwrap_or(1.0), rolls)
            }
            _ => pick(free, rolls),
        }
    }

    /// `lineParam(item, id, free, rolls)`: a param minted past the roll, on the roll's own leans.
    pub fn line_param(&self, item: &Item, id: &str, free: &[Value], rolls: &mut dyn FnMut() -> f64) -> Option<Value> {
        match id {
            "skill" => self.pick_skill(item, free, rolls, true),
            "standing" => self.pick_standing(item, free, rolls),
            _ => self.leaned_param(self.armor_lean(item), id, free, rolls),
        }
    }

    /// `rollAffixes(item, tier, rolls, {byLines, lean, fists, flat})`: a tier's lines for a piece.
    pub fn roll_affixes(&self, item: &Item, tier: &str, rolls: &mut dyn FnMut() -> f64, opts: RollOpts) -> Vec<Value> {
        let lean = if opts.lean && opts.by_lines && !opts.flat { self.armor_lean(item) } else { None };
        let group = item.group().unwrap_or("");
        let kinds: Vec<&'static str> =
            AFFIX_IDS.iter().copied().filter(|id| groups(id).iter().any(|g| g == group) && !is_proc(id)).collect();
        let [min, max] = LawData::get().affix_counts.get(tier).copied().unwrap_or([0.0, 0.0]);
        let count = range_int(min, max, rolls);
        let mut out: Vec<Value> = Vec::new();
        let mut taken: HashSet<String> = HashSet::new();
        let own = if item.in_group("Weapons") {
            Some("damage")
        } else if item.in_group("Armor") {
            Some("armor")
        } else if is_garment(item) {
            Some("standing")
        } else {
            None
        };
        let mut i = 0.0;
        while i < count {
            let mut pool: Vec<&'static str> = kinds
                .iter()
                .copied()
                .filter(|id| match self.kind_params(id, item) {
                    Some(ps) => ps.iter().any(|p| !taken.contains(&key(id, p))),
                    None => !taken.contains(*id),
                })
                .collect();
            if pool.is_empty() {
                break;
            }
            if !opts.by_lines && tier == "rare" && i == count - 1.0 {
                let has = |s: &str| out.iter().any(|a| a.get("id").and_then(Value::as_str).and_then(slot) == Some(s));
                let need = if !has("prefix") {
                    Some("prefix")
                } else if !has("suffix") {
                    Some("suffix")
                } else {
                    None
                };
                if let Some(need) = need {
                    let p: Vec<&'static str> = pool.iter().copied().filter(|id| slot(id) == Some(need)).collect();
                    if !p.is_empty() {
                        pool = p;
                    }
                }
            }
            let first_own = i == 0.0 && own.is_some_and(|o| !opts.flat && pool.contains(&o)) && {
                rolls() < lean.map_or(0.5, |l| l.own)
            };
            let id = if first_own {
                own
            } else if opts.by_lines {
                pick_by_lines(&pool, |k| self.draw_weight(k, item, &out, lean), rolls)
            } else {
                pick(&pool, rolls)
            };
            let Some(id) = id else { break };
            let [lo, hi] = band(id, tier).unwrap_or([0.0, 0.0]);
            let value = js::number(range_int(lo, hi, rolls));
            let line = match self.kind_params(id, item) {
                None => {
                    taken.insert(id.to_string());
                    json!({ "id": id, "value": value })
                }
                Some(ps) => {
                    let free: Vec<Value> = ps.into_iter().filter(|p| !taken.contains(&key(id, p))).collect();
                    let param = if id == "standing" {
                        if opts.flat {
                            pick(&free, rolls)
                        } else {
                            self.pick_standing(item, &free, rolls)
                        }
                    } else if id == "skill" && !opts.flat {
                        self.pick_skill(item, &free, rolls, opts.fists)
                    } else {
                        self.leaned_param(lean, id, &free, rolls)
                    };
                    let param = param.unwrap_or(Value::Null);
                    taken.insert(key(id, &param));
                    json!({ "id": id, "param": param, "value": value })
                }
            };
            out.push(line);
            i += 1.0;
        }
        out
    }
}

/// `rollAffixes`'s options: `byLines` false a crafted record's old law, `lean` false no armour family's weights,
/// `fists` false jewellery's old skill lean, `flat` no lean at all.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollOpts {
    pub by_lines: bool,
    pub lean: bool,
    pub fists: bool,
    pub flat: bool,
}

impl Default for RollOpts {
    fn default() -> Self {
        RollOpts { by_lines: true, lean: true, fists: true, flat: false }
    }
}
