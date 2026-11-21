//! Martial specialisations' law (`src/systems/martialPaths.js`): the fifteen paths, one for each pair of the six
//! weapon skills; every number their passives and riders name; the signature techniques' forms; the words a player
//! reads; who may choose a path, and when one acts.

use std::f64::consts::PI;

use serde_json::{json, Value};

use dfo_sheet::character::Character;
use dfo_sheet::master::{is_mastered_skill, master_skills_active, masterable_count, mastered_skills};
use dfo_sheet::skills::{id as sk, SKILL_NAMES_EN};

use crate::js::{round, t, truthy, Arg};

/// The six weapon skills, in the order the paths are tabled.
pub const MARTIAL_SKILLS: [usize; 6] =
    [sk::LONG_BLADE, sk::SHORT_BLADE, sk::AXE, sk::BLUNT_WEAPON, sk::ARCHERY, sk::HAND_TO_HAND];

/// `MARTIAL_FAMILY`: a weapon skill's technique family.
pub fn martial_family(skill: usize) -> Option<&'static str> {
    Some(match skill {
        sk::LONG_BLADE => "longBlade",
        sk::SHORT_BLADE => "shortBlade",
        sk::AXE => "axe",
        sk::BLUNT_WEAPON => "blunt",
        sk::ARCHERY => "archery",
        sk::HAND_TO_HAND => "handToHand",
        _ => return None,
    })
}

/// `MARTIAL_NUMBERS`: every passive's and rider's number, by name and field.
pub fn martial_numbers() -> Value {
    json!({
        "flowingSteel": { "pct": 3, "stacks": 5, "seconds": 4 },
        "warRhythm": { "pct": 15, "seconds": 10 },
        "ironDiscipline": { "lighter": 10 },
        "huntersInstinct": { "pct": 20 },
        "dancersStep": { "oneIn": 10 },
        "bloodlust": { "health": 5 },
        "cheapShot": { "pct": 25 },
        "openingStrike": { "pct": 30 },
        "lightStep": { "agility": 10, "dodging": 15 },
        "standFirm": { "below": 0.3, "heal": 20, "recover": 180 },
        "tireless": { "fatigue": 15 },
        "frenzy": { "below": 0.5, "pct": 20, "pace": 10 },
        "purge": { "pct": 20 },
        "grit": { "health": 1, "fatigue": 2 },
        "windborne": { "speed": 10, "running": 15, "jumping": 15 },
        "thousandCuts": { "share": 0.5 },
        "rallyingCleave": { "pct": 15, "seconds": 8 },
        "judgement": { "heal": 4, "foes": 3 },
        "huntersMark": { "pct": 20, "seconds": 12 },
        "cyclone": { "pace": 20, "seconds": 6 },
        "guttingLunge": { "below": 0.25 },
        "blackjack": { "times": 2 },
        "vanishingStrike": { "rounds": 4 },
        "phantomStrike": { "oneIn": 3, "seconds": 6 },
        "earthsplitter": { "lighter": 25, "seconds": 10 },
        "fellingStrike": { "heal": 10 },
        "savageWhirl": { "leech": 10, "seconds": 8 },
        "hallowedStrike": { "share": 0.5 },
        "knockout": { "lighter": 30, "seconds": 8 },
        "windstrike": { "fatigue": 5, "foes": 3 },
    })
}

/// One of the numbers (`MARTIAL_NUMBERS[name][field]`).
pub fn n(name: &str, field: &str) -> f64 {
    martial_numbers()[name][field].as_f64().unwrap_or(f64::NAN)
}

/// A share as the percent the words print.
fn pc(x: f64) -> f64 {
    round(x * 100.0)
}

const DEG: f64 = PI / 180.0;

/// The forms' ids, in the table's order.
pub const SIGNATURE_IDS: [&str; 20] = [
    "thousandCuts",
    "rallyingCleave",
    "judgement",
    "huntersMark",
    "huntersPounce",
    "cyclone",
    "guttingLunge",
    "blackjack",
    "vanishingShot",
    "vanishingStrike",
    "phantomStrike",
    "earthsplitter",
    "fellingVolley",
    "fellingStrike",
    "savageWhirl",
    "hallowedShot",
    "hallowedStrike",
    "knockout",
    "windVolley",
    "windKick",
];

/// A form's own fields (its path, families, mechanic and numbers), as the table writes them.
fn form(id: &str) -> Option<Value> {
    Some(match id {
        "thousandCuts" => {
            json!({ "path": "blademaster", "families": ["longBlade", "shortBlade"], "mech": "dash", "aim": "lane", "base": 1.0, "fatigue": 5, "cooldown": 12, "length": 5, "halfW": 0.9, "strike": "StrikeDown", "toHit": 15, "fx": "lunge" })
        }
        "rallyingCleave" => {
            json!({ "path": "warblade", "families": ["longBlade", "axe"], "mech": "swing", "aim": null, "base": 1.1, "fatigue": 5, "cooldown": 12, "reach": 3.2, "arc": 80.0 * DEG, "strike": "StrikeRight", "toHit": 15, "fx": "cleave" })
        }
        "judgement" => {
            json!({ "path": "vanguard", "families": ["longBlade", "blunt"], "mech": "leap", "aim": "target", "base": 1.3, "fatigue": 6, "cooldown": 14, "range": [3, 8], "apex": 1.5, "radius": 2.5, "strike": "StrikeDown", "toHit": 20, "fx": "leap" })
        }
        "huntersMark" => {
            json!({ "path": "ranger", "families": ["archery"], "mech": "pierce", "aim": "lane", "base": 1.2, "fatigue": 4, "cooldown": 12, "through": 3, "length": 30, "speed": 1.6, "fx": "pierce" })
        }
        "huntersPounce" => {
            json!({ "path": "ranger", "families": ["longBlade"], "mech": "leap", "aim": "target", "base": 1.3, "fatigue": 5, "cooldown": 12, "range": [3, 8], "apex": 1.4, "radius": 1.5, "strike": "StrikeDown", "toHit": 20, "fx": "leap" })
        }
        "cyclone" => {
            json!({ "path": "bladedancer", "families": ["longBlade", "handToHand"], "mech": "swing", "aim": null, "base": 1.0, "fatigue": 5, "cooldown": 10, "reach": 3.0, "arc": "all", "strike": "StrikeLeft", "toHit": 15, "fx": "whirlwind" })
        }
        "guttingLunge" => {
            json!({ "path": "bloodletter", "families": ["shortBlade", "axe"], "mech": "dash", "aim": "lane", "base": 1.2, "fatigue": 5, "cooldown": 11, "length": 5, "halfW": 0.9, "strike": "StrikeDown", "toHit": 15, "fx": "lunge" })
        }
        "blackjack" => {
            json!({ "path": "cutthroat", "families": ["shortBlade", "blunt"], "mech": "swing", "aim": null, "base": 1.4, "fatigue": 4, "cooldown": 10, "reach": 2.5, "arc": "view", "single": true, "strike": "StrikeDown", "toHit": 30, "fx": "crush" })
        }
        "vanishingShot" => {
            json!({ "path": "assassin", "families": ["archery"], "mech": "pierce", "aim": "lane", "base": 1.6, "fatigue": 4, "cooldown": 14, "through": 1, "length": 30, "speed": 1.6, "fx": "pierce" })
        }
        "vanishingStrike" => {
            json!({ "path": "assassin", "families": ["shortBlade"], "mech": "dash", "aim": "foe", "base": 1.3, "fatigue": 5, "cooldown": 14, "range": [2, 8], "behind": 1.0, "reach": 2.2, "arc": "view", "strike": "StrikeRight", "toHit": 20, "fx": "shadowstep" })
        }
        "phantomStrike" => {
            json!({ "path": "shadowdancer", "families": ["shortBlade", "handToHand"], "mech": "dash", "aim": "foe", "base": 1.2, "fatigue": 4, "cooldown": 12, "range": [2, 8], "behind": 1.0, "reach": 2.2, "arc": "view", "strike": "StrikeRight", "toHit": 20, "fx": "shadowstep" })
        }
        "earthsplitter" => {
            json!({ "path": "juggernaut", "families": ["axe", "blunt"], "mech": "swing", "aim": null, "base": 1.0, "fatigue": 6, "cooldown": 14, "reach": 3.5, "arc": "all", "strike": "StrikeDown", "toHit": 15, "fx": "slam" })
        }
        "fellingVolley" => {
            json!({ "path": "woodsman", "families": ["archery"], "mech": "rain", "aim": "ground", "base": 0.6, "fatigue": 6, "cooldown": 14, "arrows": 5, "radius": 3, "range": [6, 28], "height": 16, "delay": 0.55, "spread": 1.2, "fx": "volley" })
        }
        "fellingStrike" => {
            json!({ "path": "woodsman", "families": ["axe"], "mech": "leap", "aim": "target", "base": 1.3, "fatigue": 5, "cooldown": 14, "range": [3, 8], "apex": 1.5, "radius": 2.0, "strike": "StrikeDown", "toHit": 20, "fx": "leap" })
        }
        "savageWhirl" => {
            json!({ "path": "berserker", "families": ["axe", "handToHand"], "mech": "swing", "aim": null, "base": 1.2, "fatigue": 6, "cooldown": 14, "reach": 3.0, "arc": "all", "strike": "StrikeLeft", "toHit": 15, "fx": "whirlwind" })
        }
        "hallowedShot" => {
            json!({ "path": "crusader", "families": ["archery"], "mech": "pierce", "aim": "lane", "base": 1.2, "fatigue": 4, "cooldown": 12, "through": 3, "length": 30, "speed": 1.6, "fx": "pierce" })
        }
        "hallowedStrike" => {
            json!({ "path": "crusader", "families": ["blunt"], "mech": "swing", "aim": null, "base": 1.5, "fatigue": 5, "cooldown": 12, "reach": 2.5, "arc": "view", "single": true, "strike": "StrikeDown", "toHit": 25, "fx": "crush" })
        }
        "knockout" => {
            json!({ "path": "brawler", "families": ["blunt", "handToHand"], "mech": "swing", "aim": null, "base": 1.6, "fatigue": 5, "cooldown": 11, "reach": 2.5, "arc": "view", "single": true, "strike": "StrikeRight", "toHit": 30, "fx": "haymaker" })
        }
        "windVolley" => {
            json!({ "path": "windrunner", "families": ["archery"], "mech": "rain", "aim": "ground", "base": 0.5, "fatigue": 6, "cooldown": 16, "arrows": 6, "radius": 3.5, "range": [6, 28], "height": 16, "delay": 0.55, "spread": 1.35, "fx": "volley" })
        }
        "windKick" => {
            json!({ "path": "windrunner", "families": ["handToHand"], "mech": "leap", "aim": "target", "base": 1.2, "fatigue": 4, "cooldown": 11, "range": [2, 7], "apex": 1.2, "radius": 2.0, "strike": "StrikeDown", "toHit": 20, "airborne": true, "fx": "kick" })
        }
        _ => return None,
    })
}

/// A form's number.
fn fnum(id: &str, field: &str) -> f64 {
    form(id).and_then(|f| f[field].as_f64()).unwrap_or(f64::NAN)
}
/// A form's range's far end.
fn far(id: &str) -> f64 {
    form(id).and_then(|f| f["range"][1].as_f64()).unwrap_or(f64::NAN)
}

/// The signature's English name, by path.
pub fn signature_en(path: &str) -> Option<&'static str> {
    Some(match path {
        "blademaster" => "Thousand Cuts",
        "warblade" => "Rallying Cleave",
        "vanguard" => "Judgement",
        "ranger" => "Mark of the Hunt",
        "bladedancer" => "Cyclone",
        "bloodletter" => "Gutting Lunge",
        "cutthroat" => "Blackjack",
        "assassin" => "Vanishing Strike",
        "shadowdancer" => "Phantom Strike",
        "juggernaut" => "Earthsplitter",
        "woodsman" => "Felling Strike",
        "berserker" => "Savage Whirl",
        "crusader" => "Hallowed Strike",
        "brawler" => "Knockout",
        "windrunner" => "Windstrike",
        _ => return None,
    })
}

/// `signatureById(id)`: the form with its `id`, `en` (the English name) and `name` (the player's language).
pub fn signature_by_id(id: &str) -> Option<Value> {
    let mut f = form(id)?;
    let path = f["path"].as_str().unwrap_or_default().to_string();
    f["id"] = Value::from(id);
    f["en"] = Value::from(signature_en(&path));
    f["name"] = Value::from(martial_words(&path).map(|w| w.technique));
    Some(f)
}

/// `isSignatureTechnique(id)`.
pub fn is_signature_technique(id: &str) -> bool {
    form(id).is_some()
}

/// A path's words in the player's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    pub name: String,
    pub passive_name: String,
    pub passive: String,
    pub technique: String,
    pub technique_text: String,
    pub rider: String,
}

fn a(k: &'static str, v: f64) -> (&'static str, Arg) {
    (k, Arg::Num(v))
}

/// `martialWords(id)`.
pub fn martial_words(id: &str) -> Option<Words> {
    let w = |name: &str, passive_name: &str, passive: String, technique_text: String, rider: String| Words {
        name: t(name, &[]),
        passive_name: t(passive_name, &[]),
        passive,
        technique: t(signature_en(id).unwrap_or_default(), &[]),
        technique_text,
        rider,
    };
    Some(match id {
        "blademaster" => w(
            "Blademaster",
            "Flowing Steel",
            t("Each of your blows or arrows that lands adds {pct}% to your damage for {seconds} seconds, building up to {stacks} times.", &[a("seconds", n("flowingSteel", "seconds")), a("pct", n("flowingSteel", "pct")), a("stacks", n("flowingSteel", "stacks"))]),
            t("Dash {metres} meters, hitting every enemy you pass.", &[a("metres", fnum("thousandCuts", "length"))]),
            t("Each enemy it hits takes an extra {pct}% of the damage.", &[a("pct", pc(n("thousandCuts", "share")))]),
        ),
        "warblade" => w(
            "Warblade",
            "War Rhythm",
            t("Each kill makes you swing {pct}% faster for {seconds} seconds.", &[a("pct", n("warRhythm", "pct")), a("seconds", n("warRhythm", "seconds"))]),
            t("Hit every enemy in a wide arc in front of you.", &[]),
            t("For {seconds} seconds, your blows and arrows deal {pct}% more damage.", &[a("pct", n("rallyingCleave", "pct")), a("seconds", n("rallyingCleave", "seconds"))]),
        ),
        "vanguard" => w(
            "Vanguard",
            "Iron Discipline",
            t("Enemy blows deal {pct}% less damage to you.", &[a("pct", n("ironDiscipline", "lighter"))]),
            t("Leap up to {metres} meters onto an enemy and hit every enemy within {radius} meters of where you land.", &[a("metres", far("judgement")), a("radius", fnum("judgement", "radius"))]),
            t("Each enemy it hits restores {pct}% of your health (up to {foes} enemies).", &[a("pct", n("judgement", "heal")), a("foes", n("judgement", "foes"))]),
        ),
        "ranger" => w(
            "Ranger",
            "Hunter's Instinct",
            t("Your blows and arrows deal {pct}% more damage to beasts.", &[a("pct", n("huntersInstinct", "pct"))]),
            t("Bow: a shot that passes through up to {through} enemies. Long blade: leap at an enemy up to {metres} meters away.", &[a("through", fnum("huntersMark", "through")), a("metres", far("huntersPounce"))]),
            t("Each enemy it hits is marked for {seconds} seconds: your blows and arrows deal {pct}% more damage to it.", &[a("seconds", n("huntersMark", "seconds")), a("pct", n("huntersMark", "pct"))]),
        ),
        "bladedancer" => w(
            "Skirmisher",
            "Dancer's Step",
            t("One enemy blow in {n} misses you.", &[a("n", n("dancersStep", "oneIn"))]),
            t("Hit every enemy within {metres} meters.", &[a("metres", fnum("cyclone", "reach"))]),
            t("You swing {pct}% faster for {seconds} seconds.", &[a("pct", n("cyclone", "pace")), a("seconds", n("cyclone", "seconds"))]),
        ),
        "bloodletter" => w(
            "Bloodletter",
            "Bloodlust",
            t("Each kill restores {pct}% of your health.", &[a("pct", n("bloodlust", "health"))]),
            t("Dash {metres} meters, hitting every enemy you pass.", &[a("metres", fnum("guttingLunge", "length"))]),
            t("An enemy already below {pct}% health takes the blow twice.", &[a("pct", pc(n("guttingLunge", "below")))]),
        ),
        "cutthroat" => w(
            "Cutthroat",
            "Cheap Shot",
            t("Your blows and arrows deal {pct}% more damage to enemies that haven't noticed you.", &[a("pct", n("cheapShot", "pct"))]),
            t("A heavy blow at the nearest enemy in front of you, +{toHit} to hit.", &[a("toHit", fnum("blackjack", "toHit"))]),
            t("An enemy that hadn't noticed you takes the blow twice.", &[]),
        ),
        "assassin" => w(
            "Assassin",
            "Opening Strike",
            t("Your first blow or arrow at each enemy deals {pct}% more damage.", &[a("pct", n("openingStrike", "pct"))]),
            t("Bow: one heavy shot. Short blade: dash behind an enemy and strike.", &[]),
            t("On a hit, you gain Chameleon for {rounds} rounds.", &[a("rounds", n("vanishingStrike", "rounds"))]),
        ),
        "shadowdancer" => w(
            "Shadowdancer",
            "Light Step",
            t("+{agility} Agility and +{dodging} Dodging.", &[a("agility", n("lightStep", "agility")), a("dodging", n("lightStep", "dodging"))]),
            t("Dash behind an enemy up to {metres} meters away and strike.", &[a("metres", far("phantomStrike"))]),
            t("For {seconds} seconds, one enemy blow in {n} misses you.", &[a("seconds", n("phantomStrike", "seconds")), a("n", n("phantomStrike", "oneIn"))]),
        ),
        "juggernaut" => w(
            "Juggernaut",
            "Stand Firm",
            t("When damage drops you below {below}% health, you heal {pct}% of your health. This can happen once every {minutes} minutes.", &[a("below", pc(n("standFirm", "below"))), a("pct", n("standFirm", "heal")), a("minutes", n("standFirm", "recover") / 60.0)]),
            t("Hit every enemy within {metres} meters.", &[a("metres", fnum("earthsplitter", "reach"))]),
            t("For {seconds} seconds, enemy blows deal {pct}% less damage to you.", &[a("seconds", n("earthsplitter", "seconds")), a("pct", n("earthsplitter", "lighter"))]),
        ),
        "woodsman" => w(
            "Woodsman",
            "Tireless",
            t("Each kill restores {pct}% of your fatigue.", &[a("pct", n("tireless", "fatigue"))]),
            t("Bow: {arrows} arrows rain down on a spot. Axe: leap onto an enemy up to {metres} meters away.", &[a("arrows", fnum("fellingVolley", "arrows")), a("metres", far("fellingStrike"))]),
            t("Each enemy it kills restores {pct}% of your health.", &[a("pct", n("fellingStrike", "heal"))]),
        ),
        "berserker" => w(
            "Berserker",
            "Frenzy",
            t("Below {below}% health, your blows and arrows deal {pct}% more damage and you swing {pace}% faster.", &[a("below", pc(n("frenzy", "below"))), a("pct", n("frenzy", "pct")), a("pace", n("frenzy", "pace"))]),
            t("Hit every enemy within {metres} meters.", &[a("metres", fnum("savageWhirl", "reach"))]),
            t("For {seconds} seconds, every blow or arrow you land heals you for {pct}% of its damage.", &[a("seconds", n("savageWhirl", "seconds")), a("pct", n("savageWhirl", "leech"))]),
        ),
        "crusader" => w(
            "Crusader",
            "Purge",
            t("Your blows and arrows deal {pct}% more damage to undead and daedra.", &[a("pct", n("purge", "pct"))]),
            t("Bow: a shot that passes through up to {through} enemies. Blunt weapon: a heavy blow at the nearest enemy in front of you, +{toHit} to hit.", &[a("through", fnum("hallowedShot", "through")), a("toHit", fnum("hallowedStrike", "toHit"))]),
            t("Undead and daedra it hits take an extra {pct}% of the damage.", &[a("pct", pc(n("hallowedStrike", "share")))]),
        ),
        "brawler" => w(
            "Brawler",
            "Grit",
            t("Each round, you regain {health}% of your health and {fatigue}% of your fatigue.", &[a("health", n("grit", "health")), a("fatigue", n("grit", "fatigue"))]),
            t("A heavy blow at the nearest enemy in front of you, +{toHit} to hit.", &[a("toHit", fnum("knockout", "toHit"))]),
            t("For {seconds} seconds, blows from the enemy it hits deal {pct}% less damage to you.", &[a("seconds", n("knockout", "seconds")), a("pct", n("knockout", "lighter"))]),
        ),
        "windrunner" => w(
            "Strider",
            "Windborne",
            t("+{speed} Speed, +{running} Running and +{jumping} Jumping.", &[a("speed", n("windborne", "speed")), a("running", n("windborne", "running")), a("jumping", n("windborne", "jumping"))]),
            t("Bow: {arrows} arrows rain down on a spot. Bare hands: a flying kick at an enemy up to {metres} meters away, even in mid-air.", &[a("arrows", fnum("windVolley", "arrows")), a("metres", far("windKick"))]),
            t("Each enemy it hits restores {pct}% of your fatigue (up to {foes} enemies).", &[a("pct", n("windstrike", "fatigue")), a("foes", n("windstrike", "foes"))]),
        ),
        _ => return None,
    })
}

/// One path: its id and its two skills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Path {
    pub id: &'static str,
    pub skills: [usize; 2],
}

use sk::{ARCHERY as AR, AXE as AX, BLUNT_WEAPON as BL, HAND_TO_HAND as HH, LONG_BLADE as LB, SHORT_BLADE as SB};

/// `MARTIAL_PATHS`: the fifteen, in the table's order.
pub const MARTIAL_PATHS: [Path; 15] = [
    Path { id: "blademaster", skills: [LB, SB] },
    Path { id: "warblade", skills: [LB, AX] },
    Path { id: "vanguard", skills: [LB, BL] },
    Path { id: "ranger", skills: [LB, AR] },
    Path { id: "bladedancer", skills: [LB, HH] },
    Path { id: "bloodletter", skills: [SB, AX] },
    Path { id: "cutthroat", skills: [SB, BL] },
    Path { id: "assassin", skills: [SB, AR] },
    Path { id: "shadowdancer", skills: [SB, HH] },
    Path { id: "juggernaut", skills: [AX, BL] },
    Path { id: "woodsman", skills: [AX, AR] },
    Path { id: "berserker", skills: [AX, HH] },
    Path { id: "crusader", skills: [BL, AR] },
    Path { id: "brawler", skills: [BL, HH] },
    Path { id: "windrunner", skills: [AR, HH] },
];

impl Path {
    /// The signature's forms by family: `{ family: form id }`, in the forms' order.
    pub fn forms(&self) -> Vec<(&'static str, &'static str)> {
        let mut out: Vec<(&'static str, &'static str)> = Vec::new();
        for id in SIGNATURE_IDS {
            let Some(f) = form(id).filter(|f| f["path"] == self.id) else { continue };
            for fam in f["families"].as_array().into_iter().flatten() {
                let fam = family_static(fam.as_str().unwrap_or_default());
                match out.iter_mut().find(|(k, _)| *k == fam) {
                    Some(e) => e.1 = id,
                    None => out.push((fam, id)),
                }
            }
        }
        out
    }

    /// The path's words (it always has them).
    pub fn words(&self) -> Words {
        martial_words(self.id).unwrap_or_else(|| unreachable!())
    }
}

fn family_static(f: &str) -> &'static str {
    ["longBlade", "shortBlade", "axe", "blunt", "archery", "handToHand"].into_iter().find(|x| *x == f).unwrap_or("")
}

/// `MARTIAL_BY_ID[id]`.
pub fn martial_by_id(id: &str) -> Option<&'static Path> {
    MARTIAL_PATHS.iter().find(|p| p.id == id)
}

/// `isMartialPathId(id)`.
pub fn is_martial_path_id(id: Option<&str>) -> bool {
    id.is_some_and(|i| martial_by_id(i).is_some())
}

/// `martialOfPair(a, b)`.
pub fn martial_of_pair(a: usize, b: usize) -> Option<&'static Path> {
    if a == b {
        return None;
    }
    MARTIAL_PATHS.iter().find(|p| (p.skills[0] == a && p.skills[1] == b) || (p.skills[0] == b && p.skills[1] == a))
}

fn skills_of(p: &Path) -> [(&'static str, Arg); 2] {
    [("a", Arg::Str(SKILL_NAMES_EN[p.skills[0]].into())), ("b", Arg::Str(SKILL_NAMES_EN[p.skills[1]].into()))]
}

/// `martialSkillsText(p)`.
pub fn martial_skills_text(p: &Path) -> String {
    t("{a} and {b}", &skills_of(p))
}

/// The entity as the paths read it: the sheet, the path chosen, the ask's mark and whose powers these are.
#[derive(Clone, Debug, Default)]
pub struct MartialEntity {
    pub sheet: Character,
    pub martial_path: Option<String>,
    pub martial_prompted: bool,
    /// `ownPowers(entity)`: a player's own entity.
    pub own: bool,
    pub present: bool,
}

impl MartialEntity {
    /// Read from the entity's JSON (null for none).
    pub fn of(v: &Value) -> Self {
        if !truthy(v) {
            return MartialEntity::default();
        }
        let own = v.get("isPlayer").is_some_and(truthy)
            && (!v.get("peer").is_some_and(truthy) || v.get("servedPlayer") == Some(&Value::Bool(true)));
        MartialEntity {
            sheet: serde_json::from_value(v.clone()).unwrap_or_default(),
            martial_path: v.get("martialPath").and_then(Value::as_str).map(str::to_string),
            martial_prompted: v.get("martialPrompted").is_some_and(truthy),
            own,
            present: true,
        }
    }
}

/// `martialPossible(entity)`: two weapon skills mastered, or masterable in the slots left.
pub fn martial_possible(e: &MartialEntity) -> bool {
    masterable_count(&e.sheet, &MARTIAL_SKILLS) >= 2
}

/// `masteredWeapons(entity)`: in MARTIAL_SKILLS order.
pub fn mastered_weapons(e: &MartialEntity) -> Vec<usize> {
    let have = mastered_skills(&e.sheet);
    MARTIAL_SKILLS
        .into_iter()
        .filter(|&id| have.iter().any(|v| v.strict_eq(&dfo_sheet::jsval::JsNum::Num(id as f64))))
        .collect()
}

/// `martialPathOf(entity)`.
pub fn martial_path_of(e: &MartialEntity) -> Option<&'static Path> {
    e.martial_path.as_deref().and_then(martial_by_id)
}

/// `martialChoices(entity)`: the paths open now, in table order.
pub fn martial_choices(e: &MartialEntity) -> Vec<&'static Path> {
    if !e.present || martial_path_of(e).is_some() || !master_skills_active(&e.sheet) {
        return Vec::new();
    }
    let have = mastered_weapons(e);
    MARTIAL_PATHS.iter().filter(|p| have.contains(&p.skills[0]) && have.contains(&p.skills[1])).collect()
}

/// `martialRefusal(entity, id)`: why it cannot be chosen now, or None.
pub fn martial_refusal(e: &MartialEntity, id: Option<&str>) -> Option<String> {
    let Some(p) = id.and_then(martial_by_id) else { return Some(t("No such specialization.", &[])) };
    if let Some(have) = martial_path_of(e) {
        return Some(t(
            "Your martial specialization is already chosen: {name}.",
            &[("name", Arg::Str(have.words().name))],
        ));
    }
    if !master_skills_active(&e.sheet) {
        return Some(t("Master Skills is off.", &[]));
    }
    if !p.skills.iter().all(|&s| is_mastered_skill(&e.sheet, s)) {
        return Some(t("Master {a} and {b} first.", &skills_of(p)));
    }
    None
}

/// `chooseMartialPath(entity, id)`: `(ok, text)`; on yes the entity's `martialPath` is set.
pub fn choose_martial_path(e: &mut MartialEntity, id: &str) -> (bool, String) {
    if let Some(why) = martial_refusal(e, Some(id)) {
        return (false, why);
    }
    e.martial_path = Some(id.into());
    let name = martial_by_id(id).map(|p| p.words().name).unwrap_or_default();
    (true, t("Martial specialization chosen: {name}.", &[("name", Arg::Str(name))]))
}

pub const MARTIAL_DECLINED_TEXT: &str = "You can choose a martial specialization later in your skill screen.";
pub const MARTIAL_DECLINED_GROWTH_TEXT: &str =
    "You can choose a martial specialization later on the Growth tab of the pause menu.";
/// `SPEC_RESET_GOLD` (src/systems/arcanePaths.js): either family's reset.
pub const SPEC_RESET_GOLD: f64 = 200_000.0;

/// `nextMartialChoice(entity)`: the first path still owed an ask.
pub fn next_martial_choice(e: &MartialEntity) -> Option<&'static Path> {
    if e.martial_prompted {
        return None;
    }
    martial_choices(e).first().copied()
}

/// `martialPowerRows(p)`.
pub fn martial_power_rows(p: &Path) -> [String; 2] {
    let w = p.words();
    [
        t("{name}: {text}", &[("name", Arg::Str(w.passive_name)), ("text", Arg::Str(w.passive))]),
        t(
            "{technique} (signature technique): {text} {rider}",
            &[("technique", Arg::Str(w.technique)), ("text", Arg::Str(w.technique_text)), ("rider", Arg::Str(w.rider))],
        ),
    ]
}

fn reset_row() -> String {
    t("Resetting it later costs {gold, number} gold.", &[("gold", Arg::Num(SPEC_RESET_GOLD))])
}

/// `martialChoiceRows(entity, id, { others })`.
pub fn martial_choice_rows(e: &MartialEntity, id: &str, others: bool) -> Vec<String> {
    let Some(p) = martial_by_id(id) else { return Vec::new() };
    let more = if others { martial_choices(e).len() as f64 - 1.0 } else { 0.0 };
    let mut rows = vec![
        t("Martial specialization: {name}?", &[("name", Arg::Str(p.words().name))]),
        martial_skills_text(p),
        String::new(),
    ];
    rows.extend(martial_power_rows(p));
    rows.push(String::new());
    rows.push(reset_row());
    if more > 0.0 {
        rows.push(t(
            "{n, plural, one {# other martial specialization is open to you.} other {# other martial specializations are open to you.}}",
            &[("n", Arg::Num(more))],
        ));
    }
    rows
}

/// `martialOpenRows(open, { growth })`.
pub fn martial_open_rows(open: &[&Path], growth: bool) -> Vec<String> {
    vec![
        t("Martial Specialization", &[]),
        String::new(),
        t(
            "{n, plural, one {# martial specialization is open to you:} other {# martial specializations are open to you:}}",
            &[("n", Arg::Num(open.len() as f64))],
        ),
        open.iter().map(|p| p.words().name).collect::<Vec<_>>().join(", "),
        String::new(),
        if growth {
            t("See them all and choose one on the Growth tab of the pause menu.", &[])
        } else {
            t("Choose one in your skill screen.", &[])
        },
        reset_row(),
    ]
}

/// `martialAboutRows(p)`.
pub fn martial_about_rows(p: Option<&Path>) -> Vec<String> {
    let Some(p) = p else { return Vec::new() };
    let [a, b] = skills_of(p);
    let mut rows = vec![t("{name} - {a} and {b}", &[("name", Arg::Str(p.words().name)), a, b]), String::new()];
    rows.extend(martial_power_rows(p));
    rows
}

/// `martialHeld(entity)`: my own entity's path, Master Skills in force and both its skills mastered.
pub fn martial_held(e: &MartialEntity) -> Option<&'static Path> {
    if !e.own {
        return None;
    }
    let p = martial_path_of(e)?;
    (master_skills_active(&e.sheet)
        && is_mastered_skill(&e.sheet, p.skills[0])
        && is_mastered_skill(&e.sheet, p.skills[1]))
    .then_some(p)
}

/// `martialAwake(entity)`: held.
pub fn martial_awake(e: &MartialEntity) -> Option<&'static Path> {
    martial_held(e)
}

/// `signatureFor(entity, family)`: the held path's form for a weapon of `family`.
pub fn signature_for(e: &MartialEntity, family: Option<&str>) -> Option<Value> {
    let p = martial_held(e)?;
    let fam = family?;
    let id = p.forms().into_iter().find(|(k, _)| *k == fam).map(|(_, id)| id)?;
    signature_by_id(id)
}
