//! The arcane paths' choice and words: `src/systems/arcanePaths.js` pathWords, isPathId, pathOfPair,
//! pathOfSignatureIndex, isSignatureSpell (of a record as a Value), pathSchoolsText, pathPossible, masteredSchools,
//! pathOf, pathChoices, pathRefusal, choosePath, the two declined lines, nextPathChoice, pathPowerRows,
//! pathChoiceRows, pathsOpenRows, pathAboutRows, PATH_SPELL_MOST, pathFindings and pathWitnessed.
//!
//! Already ported elsewhere: PATHS (ids, schools, signature index) in dfo-magic `power::paths`, pathHeld (and
//! pathAwake, which answers it) and pathCastSchool in dfo-magic `power`, the passives' numbers (PATH_NUMBERS) in
//! dfo-sysa `arcane_powers`, SPEC_RESET_GOLD in dfo-sysb `sw::spec_reset`, the signature records in dfo-sysb
//! `sw::signature_spells`. The words are English (the text core's fallback with the path numbers said); a locale's own
//! table is the drawing thread's text loader's.
//!
//! The path a character chose rides beside its sheet (`entity.arcanePath`, `entity.pathPrompted`), so each function
//! takes it as an argument. choosePath writes the choice the client asks for: the judge rules the save's path
//! (pathFindings is the judge's own word, ported for the client's warning).

use dfo_magic::power::{paths, Path};
use dfo_sheet::character::Character;
use dfo_sheet::master;
use dfo_sheet::skills::{MAGIC_SKILLS, SKILL_NAMES_EN};
use serde_json::{json, Value};

/// A path's words, as `pathWords(id)` answers them in English.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathWords {
    /// The path's id.
    pub id: &'static str,
    /// The path's name.
    pub name: &'static str,
    /// Its signature spell's name.
    pub spell: &'static str,
    /// Its passive's name.
    pub passive_name: &'static str,
    /// What the passive does.
    pub passive: &'static str,
    /// What the signature spell's rider does.
    pub rider: &'static str,
}

/// The fifteen paths' words, in PATHS order, with PATH_NUMBERS said.
pub const WORDS: [PathWords; 15] = [
    PathWords {
        id: "battlemage",
        name: "Battlemage",
        spell: "Aegis Bolt",
        passive_name: "Spellsteel",
        passive: "While your Shield holds, your damage spells deal 15% more damage.",
        rider: "Gives you a Shield worth 2 times the damage dealt (up to 20% of your health) for 8 rounds.",
    },
    PathWords {
        id: "trickster",
        name: "Trickster",
        spell: "Fleeting Hold",
        passive_name: "Slip Away",
        passive: "When damage drops you below 33% health, you turn invisible for 5 rounds. This can happen once every 2 minutes.",
        rider: "If it takes hold, you gain Chameleon for 6 rounds.",
    },
    PathWords {
        id: "riftwalker",
        name: "Riftwalker",
        spell: "Rift Lance",
        passive_name: "Between Moments",
        passive: "You cast spells 20% faster.",
        rider: "Other enemies within 4 meters of the target take 33% of the damage.",
    },
    PathWords {
        id: "warden",
        name: "Warden",
        spell: "Living Aegis",
        passive_name: "Steadfast",
        passive: "While your Shield holds, you regain 1% of your health each round.",
        rider: "For 30 seconds, enemy blows deal 20% less damage to you.",
    },
    PathWords {
        id: "wardwright",
        name: "Wardwright",
        spell: "Prismatic Ward",
        passive_name: "Attuned Wards",
        passive: "Your Alteration and Thaumaturgy spells cost 20% less magicka.",
        rider: "For 30 seconds, each Destruction spell that hits you has a 40% chance to be absorbed, if you have room for the magicka.",
    },
    PathWords {
        id: "shadowcaster",
        name: "Shadowcaster",
        spell: "Shadow Bolt",
        passive_name: "Unseen Strike",
        passive: "While you have Invisibility, Chameleon or Shadow, your damage spells deal 25% more damage.",
        rider: "On a hit, you gain Shadow for 3 rounds.",
    },
    PathWords {
        id: "spellbreaker",
        name: "Spellbreaker",
        spell: "Unravel",
        passive_name: "Sunder",
        passive: "Enemies' saving throws against your damage spells are 10 lower.",
        rider: "On a hit, refunds 33% of its magicka cost.",
    },
    PathWords {
        id: "bloodmage",
        name: "Bloodmage",
        spell: "Blood Boil",
        passive_name: "Sanguine Tide",
        passive: "Your damage spells deal 1% more damage for every 2% of health you are missing, up to 25%.",
        rider: "If the target is below 30% health after the hit, it takes the same damage again.",
    },
    PathWords {
        id: "elementalist",
        name: "Elementalist",
        spell: "Chain Lightning",
        passive_name: "Conflux",
        passive: "Each of your damage spells that hits adds 3% to your spell damage for 10 seconds, building up to 5 times.",
        rider: "Jumps to up to 2 other enemies within 8 meters, dealing 50% of the damage.",
    },
    PathWords {
        id: "seer",
        name: "Seer",
        spell: "Psychic Lance",
        passive_name: "Foresight",
        passive: "One enemy blow in 8 misses you.",
        rider: "For 12 seconds, the target's saving throws against your damage spells are 20 lower.",
    },
    PathWords {
        id: "lightbringer",
        name: "Lightbringer",
        spell: "Dawnbolt",
        passive_name: "Dawn's Ward",
        passive: "Your damage spells deal 20% more damage to undead and daedra.",
        rider: "Heals you for 20% of the damage dealt. Undead and daedra take an extra 50% of the damage.",
    },
    PathWords {
        id: "enchanter",
        name: "Enchanter",
        spell: "Beguile",
        passive_name: "Glamour",
        passive: "+10 Personality, +15 Etiquette and +15 Streetwise.",
        rider: "If it calms the target, its magicka cost is refunded.",
    },
    PathWords {
        id: "necromancer",
        name: "Necromancer",
        spell: "Siphon Life",
        passive_name: "Death's Due",
        passive: "Each kill restores 5% of your health and 5% of your magicka.",
        rider: "Heals you for 50% of the damage dealt.",
    },
    PathWords {
        id: "soulbinder",
        name: "Soulbinder",
        spell: "Soul Lance",
        passive_name: "Soul Well",
        passive: "Each kill restores 10% of your magicka (20% if your Soul Trap was on the target).",
        rider: "Restores magicka equal to 25% of the damage dealt.",
    },
    PathWords {
        id: "hierophant",
        name: "Hierophant",
        spell: "Sanctify",
        passive_name: "Absolution",
        passive: "When damage drops you below 30% health, you heal 25% of your health. This can happen once every 3 minutes.",
        rider: "Gives you 30% Spell Resistance for 6 rounds.",
    },
];

/// `PATH_SPELL_MOST`: the most each path's passive adds to a damage spell, per cent (the paths with spell power).
pub const PATH_SPELL_MOST: [(&str, f64); 5] =
    [("battlemage", 15.0), ("shadowcaster", 25.0), ("bloodmage", 25.0), ("elementalist", 15.0), ("lightbringer", 20.0)];

/// The line said when the choice is declined (`PATH_DECLINED_TEXT`, `pathDeclinedText`).
pub const PATH_DECLINED_TEXT: &str = "You can choose a specialization later in your skill screen.";
/// The declined line where the enhanced pause window stands (`PATH_DECLINED_GROWTH_TEXT`).
pub const PATH_DECLINED_GROWTH_TEXT: &str =
    "You can choose a specialization later on the Growth tab of the pause menu.";

/// The reset's price as the rows say it (`{gold, number}` of SPEC_RESET_GOLD, 200000).
const RESET_ROW: &str = "Resetting it later costs 200,000 gold.";

/// `pathWords(id)`: a path's words, or None for no such path.
pub fn path_words(id: &str) -> Option<&'static PathWords> {
    WORDS.iter().find(|w| w.id == id)
}

fn words_of(p: &Path) -> &'static PathWords {
    path_words(&p.0).unwrap_or(&WORDS[0])
}

/// `isPathId(id)`.
pub fn is_path_id(id: &str) -> bool {
    path_by_id(id).is_some()
}

fn path_by_id(id: &str) -> Option<&'static Path> {
    paths().iter().find(|p| p.0 == id)
}

/// `pathOfPair(a, b)`: the path two schools name (either order), or None (the same school twice names none).
pub fn path_of_pair(a: usize, b: usize) -> Option<&'static Path> {
    if a == b {
        return None;
    }
    paths().iter().find(|p| (p.1[0] == a && p.1[1] == b) || (p.1[0] == b && p.1[1] == a))
}

/// `pathOfSignatureIndex(index)`: the path a signature spell's index names, or None.
pub fn path_of_signature_index(index: f64) -> Option<&'static Path> {
    paths().iter().find(|p| p.2 == index)
}

/// `isSignatureSpell(sp)` of a spell record as a Value: its path is a path's and its index is that path's own.
pub fn is_signature_spell(sp: &Value) -> bool {
    let Some(p) = sp.get("path").and_then(Value::as_str).and_then(path_by_id) else {
        return false;
    };
    sp.get("index").and_then(Value::as_f64) == Some(p.2)
}

fn school_name(id: usize) -> &'static str {
    SKILL_NAMES_EN.get(id).copied().unwrap_or("")
}

/// `pathSchoolsText(p)`: the two schools as one line ("Alteration and Destruction").
pub fn path_schools_text(p: &Path) -> String {
    format!("{} and {}", school_name(p.1[0]), school_name(p.1[1]))
}

/// `pathPossible(entity)`: two of the six schools mastered, or masterable in the slots the career has left.
pub fn path_possible(e: &Character) -> bool {
    master::masterable_count(e, &MAGIC_SKILLS) >= 2
}

/// `masteredSchools(entity)`: the schools mastered, in MAGIC_SKILLS order.
pub fn mastered_schools(e: &Character) -> Vec<usize> {
    MAGIC_SKILLS.iter().copied().filter(|&id| master::is_mastered_skill(e, id)).collect()
}

/// `pathOf(entity)`: the path `arcane_path` names, or None.
pub fn path_of(arcane_path: Option<&str>) -> Option<&'static Path> {
    arcane_path.and_then(path_by_id)
}

/// `pathChoices(entity)`: the paths open now, in PATHS order - Master Skills in force, no path yet, both schools
/// mastered.
pub fn path_choices(e: &Character, arcane_path: Option<&str>) -> Vec<&'static Path> {
    if path_of(arcane_path).is_some() || !master::master_skills_active(e) {
        return Vec::new();
    }
    let have = mastered_schools(e);
    paths().iter().filter(|p| have.contains(&p.1[0]) && have.contains(&p.1[1])).collect()
}

/// `pathRefusal(entity, id)`: why `id` cannot be chosen now, or None when it can.
pub fn path_refusal(e: &Character, arcane_path: Option<&str>, id: &str) -> Option<String> {
    let Some(p) = path_by_id(id) else {
        return Some("No such specialization.".into());
    };
    if let Some(held) = path_of(arcane_path) {
        return Some(format!("Your specialization is already chosen: {}.", words_of(held).name));
    }
    if !master::master_skills_active(e) {
        return Some("Master Skills is off.".into());
    }
    if !p.1.iter().all(|&s| master::is_mastered_skill(e, s)) {
        return Some(format!("Master {} and {} first.", school_name(p.1[0]), school_name(p.1[1])));
    }
    None
}

/// `choosePath(entity, id)`: on Ok the path is written into `arcane_path`; the answer is `{ ok, text }`.
pub fn choose_path(e: &Character, arcane_path: &mut Option<String>, id: &str) -> (bool, String) {
    if let Some(why) = path_refusal(e, arcane_path.as_deref(), id) {
        return (false, why);
    }
    *arcane_path = Some(id.to_string());
    let name = path_words(id).map_or("", |w| w.name);
    (true, format!("Specialization chosen: {name}."))
}

/// `nextPathChoice(entity)`: the first path still owed an ask (asked once a character), or None.
pub fn next_path_choice(e: &Character, arcane_path: Option<&str>, path_prompted: bool) -> Option<&'static Path> {
    if path_prompted {
        return None;
    }
    path_choices(e, arcane_path).into_iter().next()
}

/// `pathPowerRows(p)`: the passive's row, then the signature spell's and its rider's.
pub fn path_power_rows(p: &Path) -> [String; 2] {
    let w = words_of(p);
    [format!("{}: {}", w.passive_name, w.passive), format!("{} (signature spell): {}", w.spell, w.rider)]
}

/// `pathChoiceRows(entity, id, { others })`: the choice box's rows; empty for no such path.
pub fn path_choice_rows(e: &Character, arcane_path: Option<&str>, id: &str, others: bool) -> Vec<String> {
    let Some(p) = path_by_id(id) else {
        return Vec::new();
    };
    let more = if others { path_choices(e, arcane_path).len() as i64 - 1 } else { 0 };
    let mut rows = vec![format!("Specialize as {}?", words_of(p).name), path_schools_text(p), String::new()];
    rows.extend(path_power_rows(p));
    rows.push(String::new());
    rows.push(RESET_ROW.into());
    if more > 0 {
        rows.push(if more == 1 {
            "1 other specialization is open to you.".into()
        } else {
            format!("{more} other specializations are open to you.")
        });
    }
    rows
}

/// `pathsOpenRows(open, { growth })`: the one ask when several paths are open.
pub fn paths_open_rows(open: &[&Path], growth: bool) -> Vec<String> {
    let n = open.len();
    vec![
        "Specialization".into(),
        String::new(),
        if n == 1 {
            "1 specialization is open to you:".into()
        } else {
            format!("{n} specializations are open to you:")
        },
        open.iter().map(|p| words_of(p).name).collect::<Vec<_>>().join(", "),
        String::new(),
        if growth {
            "See them all and choose one on the Growth tab of the pause menu.".into()
        } else {
            "Choose one in your skill screen.".into()
        },
        RESET_ROW.into(),
    ]
}

/// `pathAboutRows(p)`: a chosen path's description rows; empty for none.
pub fn path_about_rows(p: Option<&Path>) -> Vec<String> {
    let Some(p) = p else {
        return Vec::new();
    };
    let mut rows =
        vec![format!("{} - {} and {}", words_of(p).name, school_name(p.1[0]), school_name(p.1[1])), String::new()];
    rows.extend(path_power_rows(p));
    rows
}

/// `pathFindings(save)`: the judge's findings on a save's path - `{ code: 'path', at }` for a path no table holds
/// (`id`) or one whose schools are not both mastered (`schools`); none for a save with no path.
pub fn path_findings(save: &Value) -> Vec<Value> {
    let Some(o) = save.as_object() else {
        return Vec::new();
    };
    let raw = match o.get("arcanePath") {
        None | Some(Value::Null) => return Vec::new(),
        Some(v) => v,
    };
    let Some(p) = raw.as_str().and_then(path_by_id) else {
        return vec![json!({ "code": "path", "at": "id" })];
    };
    let mastered = o.get("masteredSkills").and_then(Value::as_array).cloned().unwrap_or_default();
    if p.1.iter().all(|&s| mastered.iter().any(|m| m.as_f64() == Some(s as f64))) {
        Vec::new()
    } else {
        vec![json!({ "code": "path", "at": "schools" })]
    }
}

/// `pathWitnessed(spells, masteredSkills)`: the one path a book's signature spells name, both its schools mastered;
/// else None.
pub fn path_witnessed(spells: &Value, mastered_skills: &Value) -> Option<&'static str> {
    let mut ids: Vec<&str> = Vec::new();
    for sp in spells.as_array().map(Vec::as_slice).unwrap_or(&[]) {
        if is_signature_spell(sp) {
            let id = sp["path"].as_str().unwrap_or("");
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    let [id] = ids.as_slice() else {
        return None;
    };
    let p = path_by_id(id)?;
    let mastered = mastered_skills.as_array().map(Vec::as_slice).unwrap_or(&[]);
    p.1.iter().all(|&s| mastered.iter().any(|m| m.as_f64() == Some(s as f64))).then_some(p.0.as_str())
}
