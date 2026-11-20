//! The Firmament's law (src/net/firmament/firmamentLaw.js): what a star gives, what a character may spend, which allocations are whole,
//! what a refund costs, the budget every channel is capped to, the row's packing and the shared build code. Both ends
//! read the same law: the account service validates and applies, the client draws and predicts.
//!
//! Full paths of the JS this module ports: `src/net/firmament/firmamentLaw.js`.

use std::collections::HashSet;

use serde_json::Value;

use super::tree::{firm_node, sky, Kind, Ring, START_KEYS};
use super::{Stats, Tree};
use crate::js::{clamp, jsmath, num_str, to_int32, trim};

// ─── the purses ─────────────────────────────────────────────────────

/// Stars a Renown level brings (`STARS_PER_RENOWN`).
pub const STARS_PER_RENOWN: f64 = 2.0;
/// The highest Renown the purse reads (`FIRM_RENOWN_MAX`).
pub const FIRM_RENOWN_MAX: f64 = 50.0;
/// Profession ranks, summed over the ten tracks, for one Craft point (`CRAFT_RANKS_PER_POINT`).
pub const CRAFT_RANKS_PER_POINT: f64 = 8.0;
/// The most ranks a track gives the purse (`CRAFT_RANK_MAX`).
pub const CRAFT_RANK_MAX: f64 = 100.0;

/// `clampInt(v, lo, hi)`: `Math.trunc(Number(v) || 0)` held inside `lo..hi`.
fn clamp_int(v: f64, lo: f64, hi: f64) -> f64 {
    let t = if v.is_nan() || v == 0.0 { 0.0 } else { v.trunc() };
    jsmath::max(lo, jsmath::min(hi, t))
}

/// `starsFor(renown)`: the Stars a Renown level gives, 0 at Renown 1 and 98 at 50 (`None` reads as 1).
pub fn stars_for(renown: Option<f64>) -> f64 {
    STARS_PER_RENOWN * (clamp_int(renown.unwrap_or(1.0), 1.0, FIRM_RENOWN_MAX) - 1.0)
}

/// `craftPointsFor(ranks)`: the Craft points a character's profession ranks give.
pub fn craft_points_for(ranks: &[f64]) -> f64 {
    let sum: f64 = ranks.iter().fold(0.0, |s, &r| s + clamp_int(r, 0.0, CRAFT_RANK_MAX));
    (sum / CRAFT_RANKS_PER_POINT).floor()
}

// ─── the channels ───────────────────────────────────────────────────

/// The attributes; Personality is a life channel, the rest are a fight's (`ATTRIBUTES`).
pub const ATTRIBUTES: [&str; 8] =
    ["strength", "intelligence", "willpower", "agility", "endurance", "personality", "speed", "luck"];
/// The skills a fight reads (`COMBAT_SKILLS`).
pub const COMBAT_SKILLS: [&str; 18] = [
    "ShortBlade",
    "LongBlade",
    "Axe",
    "BluntWeapon",
    "HandToHand",
    "Archery",
    "CriticalStrike",
    "Backstabbing",
    "Dodging",
    "Stealth",
    "Running",
    "Jumping",
    "Destruction",
    "Restoration",
    "Illusion",
    "Alteration",
    "Thaumaturgy",
    "Mysticism",
];
/// The skills a life reads (`LIFE_SKILLS`).
pub const LIFE_SKILLS: [&str; 8] =
    ["Mercantile", "Etiquette", "Streetwise", "Swimming", "Climbing", "Medical", "Lockpicking", "Pickpocket"];
/// The five elements a saving throw is read against (`FIRM_ELEMENTS`).
pub const FIRM_ELEMENTS: [&str; 5] = ["fire", "frost", "poison", "shock", "magic"];
/// The six schools a spell's price is read in (`SCHOOLS`).
pub const SCHOOLS: [&str; 6] = ["Destruction", "Restoration", "Illusion", "Alteration", "Thaumaturgy", "Mysticism"];
/// The gathering professions (`GATHERING`).
pub const GATHERING: [&str; 5] = ["mining", "logging", "herbalism", "hunting", "fishing"];
/// The crafting professions (`CRAFTING`).
pub const CRAFTING: [&str; 5] = ["smithing", "building", "outfitting", "provisioning", "enchanting"];
/// The gathering acts whose window a star widens (`ACTS`).
pub const ACTS: [&str; 2] = ["herbalism", "fishing"];

/// A channel's budget (`StatDef` without its words; `stat_words` says them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatDef {
    /// Whose channel: a fight's or a life's.
    pub kind: Ring,
    /// The most the whole sky may add.
    pub max: f64,
    /// The most the whole sky may take.
    pub min: f64,
}

const fn d(kind: Ring, max: f64, min: f64) -> StatDef {
    StatDef { kind, max, min }
}

const C: Ring = Ring::Combat;
const L: Ring = Ring::Life;

/// `STAT_DEFS[key]`: the fixed channels.
fn fixed_def(key: &str) -> Option<StatDef> {
    if ATTRIBUTES.contains(&key) {
        return Some(d(if key == "personality" { L } else { C }, 15.0, -15.0));
    }
    Some(match key {
        "weaponDmg" | "meleeDmg" | "spellPower" => d(C, 30.0, -20.0),
        "bowDmg" | "fistDmg" | "shortDmg" | "longDmg" | "axeDmg" | "bluntDmg" | "undeadDmg" | "daedraDmg"
        | "beastDmg" => d(C, 30.0, -30.0),
        "unawareDmg" => d(C, 40.0, 0.0),
        "rageDmg" | "castCost" => d(C, 25.0, if key == "castCost" { -20.0 } else { 0.0 }),
        "spellPierce" | "hpRegen" | "mpRegen" | "evade" => d(C, 10.0, 0.0),
        "castSpeed" => d(C, 15.0, -15.0),
        "blowTaken" | "spellTaken" => d(C, 30.0, -15.0),
        "armor" => d(C, 10.0, -10.0),
        "hp" | "mp" => d(C, 75.0, 0.0),
        "hpPct" | "mpPct" | "absorb" => d(C, 15.0, 0.0),
        "killHeal" | "killMana" => d(C, 6.0, 0.0),
        "carry" => d(L, 40.0, -25.0),
        "warmth" => d(L, 6.0, 0.0),
        "coldDegrees" | "heatDegrees" | "standing" => d(L, 10.0, 0.0),
        "dry" | "fatigueLess" | "fallLess" => d(L, 40.0, 0.0),
        "sailSpeed" => d(L, 15.0, 0.0),
        _ => return None,
    })
}

/// `statDef(key)`: a channel's budget — the fixed ones, and the families named by a dot (`skill.LongBlade`,
/// `resist.fire`, `castCost.Destruction`, `yield.mining`, `xp.smithing`, `act.herbalism`, `pct.strength`,
/// `skillPct.LongBlade`). `None` for a key no channel is.
pub fn stat_def(key: &str) -> Option<StatDef> {
    if let Some(def) = fixed_def(key) {
        return Some(def);
    }
    let (fam, arg) = key.split_once('.')?;
    let combat_skill = COMBAT_SKILLS.contains(&arg);
    let life_skill = LIFE_SKILLS.contains(&arg);
    match fam {
        "skill" if combat_skill => Some(d(C, 15.0, -15.0)),
        "skill" if life_skill => Some(d(L, 20.0, -20.0)),
        "resist" if FIRM_ELEMENTS.contains(&arg) => Some(d(C, 20.0, 0.0)),
        "castCost" if SCHOOLS.contains(&arg) => Some(d(C, 20.0, 0.0)),
        "yield" if GATHERING.contains(&arg) => Some(d(L, 30.0, -30.0)),
        "xp" if GATHERING.contains(&arg) || CRAFTING.contains(&arg) => Some(d(L, 35.0, -30.0)),
        "act" if ACTS.contains(&arg) => Some(d(L, 40.0, -30.0)),
        "pct" if ATTRIBUTES.contains(&arg) => Some(d(if arg == "personality" { L } else { C }, 15.0, 0.0)),
        "skillPct" if combat_skill => Some(d(C, 20.0, 0.0)),
        "skillPct" if life_skill => Some(d(L, 25.0, 0.0)),
        _ => None,
    }
}

/// `pctOf(base, pct)`: the raw points a share of `base` comes to, whole, toward nothing.
pub fn pct_of(base: f64, pct: f64) -> f64 {
    if base.is_finite() && base > 0.0 && pct > 0.0 {
        ((base * pct) / 100.0).floor()
    } else {
        0.0
    }
}

fn skill_words(n: &str) -> String {
    if n == "HandToHand" {
        return "Hand-to-Hand".into();
    }
    let mut out = String::new();
    let b = n.as_bytes();
    for (i, ch) in n.char_indices() {
        if i > 0 && b[i - 1].is_ascii_lowercase() && ch.is_ascii_uppercase() {
            out.push(' ');
        }
        out.push(ch);
    }
    out
}

fn cap1(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn signed(v: f64) -> String {
    if v >= 0.0 {
        format!("+{}", num_str(v))
    } else {
        num_str(v)
    }
}

fn pct_less(v: f64, what: &str) -> String {
    if v <= 0.0 {
        format!("Take {}% less {what}", num_str(-v))
    } else {
        format!("Take {}% more {what}", num_str(v))
    }
}

/// `statWords(key, v)`: a stat's line as a player reads it ("+6 Long Blade", "+5% damage with bows").
pub fn stat_words(key: &str, v: f64) -> String {
    let n = num_str;
    let fallback = || format!("{key} {}", signed(v));
    if stat_def(key).is_none() {
        return fallback();
    }
    if ATTRIBUTES.contains(&key) {
        return format!("{} {}", signed(v), cap1(key));
    }
    let s = signed(v);
    let fixed = match key {
        "weaponDmg" => Some(format!("{s}% damage with all weapons")),
        "meleeDmg" => Some(format!("{s}% melee weapon damage")),
        "bowDmg" => Some(format!("{s}% damage with bows")),
        "fistDmg" => Some(format!("{s}% hand-to-hand damage")),
        "shortDmg" => Some(format!("{s}% damage with short blades")),
        "longDmg" => Some(format!("{s}% damage with long blades")),
        "axeDmg" => Some(format!("{s}% damage with axes")),
        "bluntDmg" => Some(format!("{s}% damage with blunt weapons")),
        "undeadDmg" => Some(format!("{s}% weapon damage against the undead")),
        "daedraDmg" => Some(format!("{s}% weapon damage against daedra")),
        "beastDmg" => Some(format!("{s}% weapon damage against animals")),
        "unawareDmg" => Some(format!("{s}% weapon damage against unaware foes")),
        "rageDmg" => Some(format!("{s}% weapon damage while below half Health")),
        "spellPower" => Some(format!("{s}% damage from your spells")),
        "spellPierce" => Some(format!("-{} to saving throws against your spells", n(v))),
        "castCost" if v >= 0.0 => Some(format!("Spells cost {}% fewer Spell Points", n(v))),
        "castCost" => Some(format!("Spells cost {}% more Spell Points", n(-v))),
        "castSpeed" => Some(format!("{s}% casting speed")),
        "blowTaken" => Some(pct_less(v, "damage from blows")),
        "spellTaken" => Some(pct_less(v, "damage from spells and other harm")),
        "armor" => Some(format!("{s} to Armor Rating")),
        "hp" => Some(format!("{s} maximum Health")),
        "mp" => Some(format!("{s} maximum Spell Points")),
        "hpPct" => Some(format!("{s}% maximum Health")),
        "mpPct" => Some(format!("{s}% maximum Spell Points")),
        "hpRegen" => Some(format!("{}% of Health restored each round", to_fixed1(v / 10.0))),
        "mpRegen" => Some(format!("{}% of Spell Points restored each round", to_fixed1(v / 10.0))),
        "killHeal" => Some(format!("Slaying a foe restores {}% of your Health", n(v))),
        "killMana" => Some(format!("Slaying a foe restores {}% of your Spell Points", n(v))),
        "evade" => Some(format!("{}% chance to avoid a blow entirely", n(v))),
        "absorb" => Some(format!("{}% chance to absorb Destruction spells", n(v))),
        "carry" => Some(format!("Carry {}% {} weight", n(v.abs()), if v < 0.0 { "less" } else { "more" })),
        "warmth" => Some(format!("{s} warmth")),
        "coldDegrees" => Some(format!("You feel the cold {} degrees less", n(v))),
        "heatDegrees" => Some(format!("You feel the heat {} degrees less", n(v))),
        "dry" => Some(format!("{}% less soaked by rain and snow", n(v))),
        "fatigueLess" => Some(format!("{}% less Fatigue when traveling", n(v))),
        "fallLess" => Some(format!("{}% less damage from falling", n(v))),
        "standing" => Some(format!("{s} reputation with every social group")),
        "sailSpeed" => Some(format!("{s}% speed under sail")),
        _ => None,
    };
    if let Some(words) = fixed {
        return words;
    }
    let Some((fam, arg)) = key.split_once('.') else { return fallback() };
    match fam {
        "skill" => format!("{s} {}", skill_words(arg)),
        "skillPct" => format!("{s}% {}", skill_words(arg)),
        "pct" => format!("{s}% {}", cap1(arg)),
        "resist" => format!("{s}% chance to resist {arg}"),
        "castCost" => format!("{arg} spells cost {}% less", n(v)),
        "yield" => format!("{s}% {} yield", cap1(arg)),
        "xp" => format!("{s}% {} experience", cap1(arg)),
        "act" if arg == "herbalism" && v >= 0.0 => format!("A steadier hand when picking herbs (+{}%)", n(v)),
        "act" if arg == "herbalism" => format!("A clumsier hand when picking herbs ({}%)", n(v)),
        "act" => format!("{s}% more time to set the hook"),
        _ => fallback(),
    }
}

/// `x.toFixed(1)`: the exact decimal value rounded half away from zero, as JavaScript does.
fn to_fixed1(x: f64) -> String {
    if !x.is_finite() || x.abs() >= 1e21 {
        return num_str(x);
    }
    // Rust prints a double's exact expansion at any precision, so the tie test reads the true digits
    let exact = format!("{:.1100}", x.abs());
    let (int, frac) = exact.split_once('.').unwrap_or((&exact, ""));
    let mut digits: Vec<u8> = int.bytes().chain(frac.bytes().take(1)).map(|b| b - b'0').collect();
    if frac.as_bytes().get(1).is_some_and(|&b| b >= b'5') {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, 1);
                break;
            }
            i -= 1;
            if digits[i] == 9 {
                digits[i] = 0;
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let (ip, fp) = digits.split_at(digits.len() - 1);
    let body = format!("{}.{}", ip.iter().map(|d| char::from(b'0' + d)).collect::<String>(), char::from(b'0' + fp[0]));
    if x < 0.0 {
        format!("-{body}")
    } else {
        body
    }
}

// ─── the groups read at the blow and the cast ───────────────────────

/// The most the sky adds to one weapon blow from its general channels (`BLOW_CAP`).
pub const BLOW_CAP: f64 = 30.0;
/// The most it takes away (`BLOW_FLOOR`).
pub const BLOW_FLOOR: f64 = -20.0;
/// The most from everything, the blow's conditions with it (`BLOW_TOTAL_CAP`).
pub const BLOW_TOTAL_CAP: f64 = 50.0;
/// The most the sky takes off a spell's price (`CAST_COST_CAP`).
pub const CAST_COST_CAP: f64 = 25.0;

/// A sky's capped channels as every reader reads them (`treeStats`'s answer): the channels, and apart from them the
/// price each channel paid after its gains were capped (`PRICES`), so a group read at the blow or the cast pays it
/// after its own cap too. A sky from the wire or at a scale carries no prices, as in the JS.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Capped {
    pub stats: Stats,
    pub prices: Stats,
}

impl Capped {
    /// Channels with no prices (a served sky, a scaled one).
    pub fn plain(stats: Stats) -> Self {
        Self { stats, prices: Stats::new() }
    }

    /// `c[key] ?? 0`.
    pub fn or0(&self, key: &str) -> f64 {
        self.stats.or0(key)
    }
}

/// What one weapon blow is struck with and at (`blowPct`'s second argument).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Blow<'a> {
    /// The weapon skill's name (`HandToHand` for fists, `Archery` for a bow), or `None`.
    pub skill: Option<&'a str>,
    /// The foe's kind (`undead`, `daedra`, `animal`, `humanoid`), or `None`.
    pub group: Option<&'a str>,
    /// The foe had not noticed the striker.
    pub unaware: bool,
    /// The striker is below half health.
    pub wounded: bool,
}

fn family_of_skill(skill: &str) -> Option<&'static str> {
    Some(match skill {
        "ShortBlade" => "shortDmg",
        "LongBlade" => "longDmg",
        "Axe" => "axeDmg",
        "BluntWeapon" => "bluntDmg",
        "Archery" => "bowDmg",
        "HandToHand" => "fistDmg",
        _ => return None,
    })
}

fn group_key(group: &str) -> Option<&'static str> {
    Some(match group {
        "undead" => "undeadDmg",
        "daedra" => "daedraDmg",
        "animal" => "beastDmg",
        _ => return None,
    })
}

/// The group's gains capped at `cap`, then its prices paid.
fn group_sum(c: &Capped, chans: &[String], cap: f64) -> f64 {
    let mut gain = 0.0;
    let mut price = 0.0;
    for k in chans {
        let paid = c.prices.or0(k);
        gain += c.or0(k) - paid;
        price += paid;
    }
    jsmath::min(cap, gain) + price
}

/// `blowPct(c, blow)`: the percent the sky adds to one weapon blow.
pub fn blow_pct(c: &Capped, blow: Blow) -> f64 {
    let mut chans = vec!["weaponDmg".to_string()];
    let skill = blow.skill.filter(|s| !s.is_empty());
    if skill.is_some_and(|s| s != "Archery") {
        chans.push("meleeDmg".into());
    }
    if let Some(fam) = skill.and_then(family_of_skill) {
        chans.push(fam.into());
    }
    if let Some(g) = blow.group.filter(|g| !g.is_empty()).and_then(group_key) {
        chans.push(g.into());
    }
    let mut pct = jsmath::max(BLOW_FLOOR, group_sum(c, &chans, BLOW_CAP));
    if blow.unaware {
        pct += c.or0("unawareDmg");
    }
    if blow.wounded {
        pct += c.or0("rageDmg");
    }
    jsmath::min(BLOW_TOTAL_CAP, pct)
}

/// `castCostPct(c, schools)`: the percent the sky takes off one spell's price; a school's own channel counts only
/// where every effect is that school's. Negative is a dearer spell.
pub fn cast_cost_pct(c: &Capped, schools: &[&str]) -> f64 {
    let mut chans = vec!["castCost".to_string()];
    let mut set: Vec<&str> = Vec::new();
    for s in schools {
        if !set.contains(s) {
            set.push(s);
        }
    }
    if set.len() == 1 {
        chans.push(format!("castCost.{}", set[0]));
    }
    group_sum(c, &chans, CAST_COST_CAP)
}

// ─── an allocation ──────────────────────────────────────────────────

/// `isStart(key)`.
pub fn is_start(key: &str) -> bool {
    START_KEYS.contains(&key)
}

/// `cleanKeys(keys)`: keys the sky holds, no start, no repeat, sorted. A key no star has (a star taken out of the
/// sky) drops, which is its refund.
pub fn clean_keys<K: AsRef<str>>(keys: &[K]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for k in keys {
        let k = k.as_ref();
        if sky().has(k) && !is_start(k) && !out.iter().any(|o| o == k) {
            out.push(k.to_string());
        }
    }
    out.sort();
    out
}

/// What an allocation costs, by purse ring (`firmCostOf`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cost {
    pub combat: f64,
    pub life: f64,
}

/// `firmCostOf(keys)`: a start is free; an unknown key costs nothing.
pub fn firm_cost_of<K: AsRef<str>>(keys: &[K]) -> Cost {
    let mut c = Cost::default();
    for k in keys {
        match firm_node(k.as_ref()) {
            Some(n) if n.kind != Kind::Start => {
                if n.ring == Ring::Life {
                    c.life += 1.0;
                } else {
                    c.combat += 1.0;
                }
            }
            _ => {}
        }
    }
    c
}

/// `fits(keys, stars, craft)`: the combat stars within the Stars, all of it within both purses together.
pub fn fits<K: AsRef<str>>(keys: &[K], stars: f64, craft: f64) -> bool {
    let c = firm_cost_of(keys);
    c.combat <= stars && c.combat + c.life <= stars + craft
}

/// What is left in each purse (`pointsLeft`'s answer).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Left {
    pub stars: f64,
    pub craft: f64,
}

/// `pointsLeft(keys, stars, craft)`: the Craft purse is spent on the life ring first.
pub fn points_left<K: AsRef<str>>(keys: &[K], stars: f64, craft: f64) -> Left {
    let c = firm_cost_of(keys);
    let craft_used = jsmath::min(craft, c.life);
    Left { stars: stars - c.combat - (c.life - craft_used), craft: craft - craft_used }
}

/// A star a path may walk through: anything but another sign's start, and never a keystone (it ends a path).
fn passable(key: &str, start: &str) -> bool {
    firm_node(key).is_some_and(|n| n.kind != Kind::Keystone && (n.kind != Kind::Start || key == start))
}

/// `reachFrom(start, set)`: the stars of `set` reachable from `start` through `set` alone.
fn reach_from(start: &str, set: &HashSet<&str>) -> HashSet<String> {
    let mut seen: HashSet<String> = HashSet::from([start.to_string()]);
    let mut q = vec![start.to_string()];
    while let Some(k) = q.pop() {
        if k != start && !passable(&k, start) {
            continue;
        }
        for nb in sky().adj(&k) {
            if set.contains(nb.as_str()) && !seen.contains(nb) {
                seen.insert(nb.clone());
                q.push(nb.clone());
            }
        }
    }
    seen.remove(start);
    seen
}

/// `treeFault(tree, stars, craft)`: why an allocation from anywhere (the wire, a save) is not whole, or `None` when it
/// is — `firm-start`, `firm-key`, `firm-path` or `firm-points`.
pub fn tree_fault(tree: &Value, stars: f64, craft: f64) -> Option<&'static str> {
    let Some(keys) = tree.get("keys").and_then(Value::as_array) else { return Some("firm-key") };
    let start = match tree.get("start") {
        None | Some(Value::Null) => return (!keys.is_empty()).then_some("firm-start"),
        Some(s) => match s.as_str().filter(|s| is_start(s)) {
            Some(s) => s,
            None => return Some("firm-start"),
        },
    };
    let strs: Vec<&str> = keys.iter().filter_map(Value::as_str).collect();
    let clean = clean_keys(&strs);
    if clean.len() != keys.len() {
        return Some("firm-key");
    }
    let set: HashSet<&str> = clean.iter().map(String::as_str).collect();
    if reach_from(start, &set).len() != set.len() {
        return Some("firm-path");
    }
    if !fits(&clean, stars, craft) {
        return Some("firm-points");
    }
    None
}

/// `refundTakes(tree, key)`: the stars a refund of `key` takes with it — `key` and every star that reached the start
/// only through it, sorted.
pub fn refund_takes(tree: &Tree, key: &str) -> Vec<String> {
    let Some(start) = tree.start.as_deref().filter(|s| !s.is_empty()) else { return Vec::new() };
    if !tree.keys.iter().any(|k| k == key) {
        return Vec::new();
    }
    let rest: HashSet<&str> = tree.keys.iter().map(String::as_str).filter(|k| *k != key).collect();
    let kept = reach_from(start, &rest);
    let mut out = vec![key.to_string()];
    out.extend(tree.keys.iter().filter(|k| *k != key && !kept.contains(*k)).cloned());
    out.sort();
    out
}

/// `pathTo(tree, target)`: the shortest way from what is allocated to `target`, nearest first, ending with it; empty
/// when it is allocated already, no way is open, or no sign is chosen.
pub fn path_to(tree: &Tree, target: &str) -> Vec<String> {
    let Some(start) = tree.start.as_deref().filter(|s| !s.is_empty()) else { return Vec::new() };
    if !sky().has(target) || is_start(target) {
        return Vec::new();
    }
    // the set in insertion order: the breadth-first walk starts from it in that order
    let mut have: Vec<&str> = vec![start];
    for k in &tree.keys {
        if !have.contains(&k.as_str()) {
            have.push(k);
        }
    }
    if have.contains(&target) {
        return Vec::new();
    }
    let mut from: std::collections::HashMap<String, Option<String>> = std::collections::HashMap::new();
    let mut q: Vec<String> = Vec::new();
    for &k in &have {
        if passable(k, start) {
            from.insert(k.to_string(), None);
            q.push(k.to_string());
        }
    }
    let mut i = 0;
    while i < q.len() {
        let k = q[i].clone();
        i += 1;
        for nb in sky().adj(&k) {
            if from.contains_key(nb) || is_start(nb) {
                continue;
            }
            from.insert(nb.clone(), Some(k.clone()));
            if nb == target {
                let mut path = Vec::new();
                let mut at = Some(nb.clone());
                while let Some(a) = at.filter(|a| !have.contains(&a.as_str())) {
                    at = from.get(&a).cloned().flatten();
                    path.push(a);
                }
                path.reverse();
                return path;
            }
            if passable(nb, start) {
                q.push(nb.clone());
            }
        }
    }
    Vec::new()
}

/// The keys one tree adds to another and takes away (`treeDiff`'s answer).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Diff {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub start_changed: bool,
}

fn dedup(keys: &[String]) -> Vec<&String> {
    let mut out: Vec<&String> = Vec::new();
    for k in keys {
        if !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// `treeDiff(prev, next)`: a changed sign adds every star and takes every star.
pub fn tree_diff(prev: &Tree, next: &Tree) -> Diff {
    let start_changed = prev.start != next.start;
    let (p, n) = (dedup(&prev.keys), dedup(&next.keys));
    let mut added: Vec<String> = n.iter().filter(|k| start_changed || !p.contains(k)).map(|k| k.to_string()).collect();
    let mut removed: Vec<String> =
        p.iter().filter(|k| start_changed || !n.contains(k)).map(|k| k.to_string()).collect();
    added.sort();
    removed.sort();
    Diff { added, removed, start_changed }
}

// ─── refunds ────────────────────────────────────────────────────────

/// A refund is free below this Renown (`REFUND_FREE_BELOW_RENOWN`).
pub const REFUND_FREE_BELOW_RENOWN: f64 = 10.0;
/// And then costs this much silver a star (`REFUND_SILVER_PER_STAR`).
pub const REFUND_SILVER_PER_STAR: f64 = 10.0;
/// The whole sky taken back at once, for this much gold (`FIRM_RESPEC_GOLD`).
pub const FIRM_RESPEC_GOLD: f64 = 10_000.0;

/// `refundSilver(removed, renown)`: what taking `removed` stars back costs at `renown` (`None` reads as 1).
pub fn refund_silver(removed: f64, renown: Option<f64>) -> f64 {
    if clamp_int(renown.unwrap_or(1.0), 1.0, FIRM_RENOWN_MAX) < REFUND_FREE_BELOW_RENOWN {
        0.0
    } else {
        jsmath::max(0.0, f64::from(to_int32(removed))) * REFUND_SILVER_PER_STAR
    }
}

// ─── what the sky adds ──────────────────────────────────────────────

fn sky_keys(tree: &Tree) -> Option<impl Iterator<Item = &str>> {
    let start = tree.start.as_deref().filter(|s| !s.is_empty())?;
    Some(std::iter::once(start).chain(tree.keys.iter().map(String::as_str)))
}

/// `totals(tree)`: every channel's raw sum over the start and the stars.
pub fn totals(tree: &Tree) -> Stats {
    let mut out = Stats::new();
    for k in sky_keys(tree).into_iter().flatten() {
        if let Some(n) = firm_node(k) {
            for (s, v) in n.stats.iter() {
                out.add(s, v);
            }
        }
    }
    out
}

/// `isPrice(key, v)`: a value against its holder — less of a good thing, or more damage taken.
pub fn is_price(key: &str, v: f64) -> bool {
    if key.ends_with("Taken") {
        v > 0.0
    } else {
        v < 0.0
    }
}

/// `treeParts(tree)`: the sums, the gains and the prices apart.
pub fn tree_parts(tree: &Tree) -> (Stats, Stats) {
    let (mut gains, mut prices) = (Stats::new(), Stats::new());
    for k in sky_keys(tree).into_iter().flatten() {
        if let Some(n) = firm_node(k) {
            for (s, v) in n.stats.iter() {
                if is_price(s, v) { &mut prices } else { &mut gains }.add(s, v);
            }
        }
    }
    (gains, prices)
}

/// `capped(raw)`: the budget — every channel held inside its range; a key no channel is, a zero and a non-finite
/// value drop.
pub fn capped(raw: &Stats) -> Stats {
    let mut out = Stats::new();
    for (k, v) in raw.iter() {
        let Some(d) = stat_def(k) else { continue };
        if !v.is_finite() || v == 0.0 {
            continue;
        }
        out.set(k, clamp(v, d.min, d.max));
    }
    out
}

/// `treeStats(tree)`: the capped totals every reader reads — the gains capped, then the price paid.
pub fn tree_stats(tree: &Tree) -> Capped {
    let (gains, prices) = tree_parts(tree);
    let mut out = Capped::default();
    let mut keys: Vec<&str> = Vec::new();
    for (k, _) in gains.iter().chain(prices.iter()) {
        if !keys.contains(&k) {
            keys.push(k);
        }
    }
    for k in keys {
        let Some(d) = stat_def(k) else { continue };
        let g = clamp(gains.or0(k), d.min, d.max);
        let v = clamp(g + prices.or0(k), d.min, d.max);
        if v != 0.0 && v.is_finite() {
            out.stats.set(k, v);
        }
        if prices.or0(k) != 0.0 && v - g != 0.0 {
            out.prices.set(k, v - g);
        }
    }
    out
}

/// One channel the budget holds back (`overCap`'s rows).
#[derive(Clone, Debug, PartialEq)]
pub struct Held {
    pub key: String,
    pub raw: f64,
    pub held: f64,
}

/// `overCap(raw)`: the channels whose sum is past a cap, so the window can say so.
pub fn over_cap(raw: &Stats) -> Vec<Held> {
    raw.iter()
        .filter_map(|(k, v)| {
            let d = stat_def(k)?;
            (v > d.max || v < d.min).then(|| Held { key: k.to_string(), raw: v, held: clamp(v, d.min, d.max) })
        })
        .collect()
}

/// `yieldPct(c, profession)`.
pub fn yield_pct(c: &Stats, profession: &str) -> f64 {
    c.or0(&format!("yield.{profession}"))
}

/// `xpPct(c, profession)`.
pub fn xp_pct(c: &Stats, profession: &str) -> f64 {
    c.or0(&format!("xp.{profession}"))
}

/// `scaleQty(qty, pct, roll)`: `qty` with `pct` percent more (less), whole, the fraction a chance against `roll` in
/// [0, 1); never under 1 where it was at least 1.
pub fn scale_qty(qty: f64, pct: f64, roll: f64) -> f64 {
    let q = jsmath::max(0.0, if qty.is_nan() || qty == 0.0 { 0.0 } else { qty.trunc() });
    if q == 0.0 || pct == 0.0 || pct.is_nan() {
        return q;
    }
    let exact = (q * (100.0 + pct)) / 100.0;
    let whole = exact.floor();
    jsmath::max(1.0, whole + if roll < exact - whole { 1.0 } else { 0.0 })
}

/// `scaleXp(xp, pct)`: XP with `pct` percent more (less), whole.
pub fn scale_xp(xp: f64, pct: f64) -> f64 {
    let xp = if xp.is_nan() { 0.0 } else { xp };
    let pct = if pct.is_nan() { 0.0 } else { pct };
    jsmath::max(0.0, ((jsmath::max(0.0, xp) * (100.0 + pct)) / 100.0).floor())
}

// ─── the row ────────────────────────────────────────────────────────

/// `packTree(tree)`: "<start>|<key>,<key>,..." for the service's row and the wire; empty for no sign.
pub fn pack_tree(tree: &Tree) -> String {
    match tree.start.as_deref().filter(|s| !s.is_empty()) {
        Some(start) => format!("{start}|{}", clean_keys(&tree.keys).join(",")),
        None => String::new(),
    }
}

/// `unpackTree(s)`: a row's allocation made clean — a start the sky has not reads as none, and a star that reached
/// the start only through a star the sky no longer has drops with it.
pub fn unpack_tree(s: &str) -> Tree {
    let (start, rest) = match s.split_once('|') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    if !is_start(start) {
        return Tree::default();
    }
    let keys = clean_keys(&rest.map(|r| r.split(',').collect::<Vec<_>>()).unwrap_or_default());
    let reached = reach_from(start, &keys.iter().map(String::as_str).collect());
    Tree { start: Some(start.to_string()), keys: keys.into_iter().filter(|k| reached.contains(k)).collect() }
}

// ─── the build code ─────────────────────────────────────────────────

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-+";

fn sky_keys_sorted() -> &'static [String] {
    static KEYS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    KEYS.get_or_init(|| {
        let mut k: Vec<String> = sky().nodes.iter().map(|n| n.key.clone()).collect();
        k.sort();
        k
    })
}

/// `SKY_TAG`: four hex of the sky's key list (FNV-1a), so a code names the sky it was made under.
pub fn sky_tag() -> String {
    let mut h: u32 = 0x811c_9dc5;
    for ch in sky_keys_sorted().join(",").encode_utf16() {
        h ^= u32::from(ch);
        h = h.wrapping_mul(0x0100_0193);
    }
    format!("{:04x}", h >> 16)
}

/// `buildCode(tree)`: the line a player pastes, `FIRM-<sky>-<stars>`; `None` for a tree with no sign.
pub fn build_code(tree: &Tree) -> Option<String> {
    let start = tree.start.as_deref().filter(|s| is_start(s))?;
    let all = sky_keys_sorted();
    let mut bits = vec![0u8; all.len().div_ceil(6)];
    for k in std::iter::once(start.to_string()).chain(clean_keys(&tree.keys)) {
        if let Ok(i) = all.binary_search(&k) {
            bits[i / 6] |= 1 << (i % 6);
        }
    }
    let end = bits.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    let raw: Vec<u8> = bits[..end].iter().map(|&b| B64[b as usize]).collect();
    // each run of three or more empty letters, up to 63 at a time, written `.` and its length
    let mut out = String::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] != b'A' {
            out.push(char::from(raw[i]));
            i += 1;
            continue;
        }
        let mut run = raw[i..].iter().take_while(|&&c| c == b'A').count();
        i += run;
        while run >= 3 {
            let m = run.min(63);
            out.push('.');
            out.push(char::from(B64[m]));
            run -= m;
        }
        out.extend(std::iter::repeat_n('A', run));
    }
    Some(format!("FIRM-{}-{out}", sky_tag()))
}

/// `treeOfCode(code)`: the tree a build code names, or why not — `build-code` (not one), `build-sky` (made under
/// another sky), `build-start` (no single sign in it). The tree is not judged here (`tree_fault` does that).
pub fn tree_of_code(code: &str) -> Result<Tree, &'static str> {
    let code = trim(code);
    let body = code.strip_prefix("FIRM-").ok_or("build-code")?;
    let (tag, stars) = body.split_at_checked(4).ok_or("build-code")?;
    let stars = stars.strip_prefix('-').ok_or("build-code")?;
    let tag_ok = tag.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    let stars_ok = stars.len() <= 120 && stars.bytes().all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b));
    if !tag_ok || !stars_ok {
        return Err("build-code");
    }
    if tag != sky_tag() {
        return Err("build-sky");
    }
    let src = stars.as_bytes();
    let mut raw: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < src.len() {
        if src[i] == b'.' && i + 1 < src.len() {
            let n = B64.iter().position(|&c| c == src[i + 1]).unwrap_or(0);
            raw.extend(std::iter::repeat_n(b'A', n));
            i += 2;
        } else {
            raw.push(src[i]);
            i += 1;
        }
    }
    if raw.contains(&b'.') {
        return Err("build-code");
    }
    let all = sky_keys_sorted();
    let mut keys: Vec<&String> = Vec::new();
    for (c, ch) in raw.iter().enumerate() {
        let v = B64.iter().position(|b| b == ch).unwrap_or(0);
        for b in 0..6 {
            if v & (1 << b) != 0 {
                keys.push(all.get(c * 6 + b).ok_or("build-code")?);
            }
        }
    }
    let starts: Vec<&&String> = keys.iter().filter(|k| is_start(k)).collect();
    if starts.len() != 1 {
        return Err("build-start");
    }
    let start = starts[0].to_string();
    let mut rest: Vec<String> = keys.iter().filter(|k| !is_start(k)).map(|k| k.to_string()).collect();
    rest.sort();
    Ok(Tree { start: Some(start), keys: rest })
}

/// `FIRM_RID_RE`: whether `rid` has a request id's shape.
pub fn is_firm_rid(rid: &str) -> bool {
    (8..=40).contains(&rid.len()) && rid.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}
