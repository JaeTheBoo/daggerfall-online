//! The objective sheets (`src/systems/questlines/qlSheets.js`), the families they are filed by (`src/systems/questlines/qlFamilies.js`) and the flagship quests'
//! branches as text patches (`src/systems/questlines/qlPatches.js`). The data is the JS's own files, read in at build time with
//! `include_str!` from `src/systems/questlines/{sheets,patches}` and parsed once on first use.
//!
//! Full paths of the JS this module ports: `src/systems/questlines/patches/commoners.json`,
//! `src/systems/questlines/patches/darkBrotherhood.json`, `src/systems/questlines/patches/fightersGuild.json`,
//! `src/systems/questlines/patches/holyOrders.json`, `src/systems/questlines/patches/knightlyOrders.json`,
//! `src/systems/questlines/patches/magesGuild.json`, `src/systems/questlines/patches/merchants.json`,
//! `src/systems/questlines/patches/nobility.json`, `src/systems/questlines/patches/thievesGuild.json`,
//! `src/systems/questlines/patches/vampires.json`, `src/systems/questlines/patches/witches.json`,
//! `src/systems/questlines/qlPatches.js`, `src/systems/questlines/qlSheets.js`,
//! `src/systems/questlines/sheets/commoners.json`, `src/systems/questlines/sheets/daedra.json`,
//! `src/systems/questlines/sheets/darkBrotherhood.json`, `src/systems/questlines/sheets/fightersGuild.json`,
//! `src/systems/questlines/sheets/holyOrders.json`, `src/systems/questlines/sheets/knightlyOrders.json`,
//! `src/systems/questlines/sheets/magesGuild.json`, `src/systems/questlines/sheets/mainQuest.json`,
//! `src/systems/questlines/sheets/merchants.json`, `src/systems/questlines/sheets/mods.json`,
//! `src/systems/questlines/sheets/nobility.json`, `src/systems/questlines/sheets/questlines.json`,
//! `src/systems/questlines/sheets/thievesGuild.json`, `src/systems/questlines/sheets/vampires.json`,
//! `src/systems/questlines/sheets/witches.json`.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

/// The families, in the order the waves write them (`QL_FAMILY_NAMES`).
pub const QL_FAMILY_NAMES: [&str; 15] = [
    "FightersGuild",
    "KnightlyOrders",
    "MagesGuild",
    "ThievesGuild",
    "DarkBrotherhood",
    "HolyOrders",
    "Nobility",
    "Merchants",
    "Commoners",
    "Witches",
    "Vampires",
    "Daedra",
    "MainQuest",
    "Mods",
    "Questlines",
];

/// The pays an outcome may name (`PAY_NAMES`).
pub const PAY_NAMES: [&str; 7] = ["standard", "lesser", "greater", "double", "betrayal", "own", "none"];

/// The first message id a branch's own words may take (`QL_MESSAGE_BASE`).
pub const QL_MESSAGE_BASE: i32 = 1900;

macro_rules! data {
    ($dir:literal, $($f:literal),*) => {
        [$(include_str!(concat!("../../../../../src/systems/questlines/", $dir, "/", $f, ".json"))),*]
    };
}

const SHEET_FILES: [&str; 15] = data!(
    "sheets",
    "fightersGuild",
    "knightlyOrders",
    "magesGuild",
    "thievesGuild",
    "darkBrotherhood",
    "holyOrders",
    "nobility",
    "merchants",
    "commoners",
    "witches",
    "vampires",
    "daedra",
    "mainQuest",
    "mods",
    "questlines"
);

const PATCH_FILES: [&str; 11] = data!(
    "patches",
    "fightersGuild",
    "knightlyOrders",
    "magesGuild",
    "thievesGuild",
    "darkBrotherhood",
    "holyOrders",
    "nobility",
    "merchants",
    "commoners",
    "witches",
    "vampires"
);

/// A JSON object read in its source order (`Object.entries`), which a `serde_json::Map` would sort.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ordered<T>(pub Vec<(String, T)>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Ordered<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct V<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for V<T> {
            type Value = Ordered<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an object")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Self::Value, A::Error> {
                let mut out = Vec::new();
                while let Some((k, v)) = m.next_entry::<String, T>()? {
                    out.push((k, v));
                }
                Ok(Ordered(out))
            }
        }
        d.deserialize_map(V(std::marker::PhantomData))
    }
}

/// An objective: when it shows (`open`, from the start without one), when it is done, when it failed.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Objective {
    /// Its id, unique in its sheet's objectives.
    pub id: String,
    /// Its words (the sheet's English).
    pub text: String,
    /// The binding that shows it.
    pub open: Option<Value>,
    /// The binding that does it.
    pub done: Value,
    /// The binding that fails it.
    pub fail: Option<Value>,
    /// Optional.
    pub optional: bool,
    /// Its group, passed through to the window.
    pub group: Option<Value>,
    /// Its `any` mark, passed through to the window.
    pub any: Option<Value>,
    /// The symbol its map mark names.
    pub mark: Option<String>,
    /// The mend its binding took (`reread`).
    pub reread: Option<String>,
}

/// A questline ending's named piece (`named`).
#[derive(Clone, Debug, Default, Deserialize, serde::Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct Named {
    /// The piece's name.
    pub name: String,
    /// `weapon`, `armor` or `jewel`.
    pub kind: String,
    /// The item template's name it is made from.
    pub base: String,
}

/// An outcome: the binding that reaches it, its words and what it pays.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Outcome {
    /// Its id.
    pub id: String,
    /// Its words.
    pub text: String,
    /// The binding that reaches it.
    pub on: Value,
    /// The pay it names (`PAY_NAMES`).
    pub pay: Option<String>,
    /// A failure.
    pub failure: bool,
    /// The standing it moves, faction name to amount, in the sheet's order.
    pub standing: Ordered<Value>,
    /// A questline ending's named piece.
    pub named: Option<Named>,
    /// The legal reputation it moves.
    pub legal: Option<Value>,
}

/// One choice of a branch: the task the script sets when it is taken.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Choice {
    /// Its id.
    pub id: String,
    /// Its words.
    pub text: String,
    /// The task it sets.
    pub sets: String,
}

/// A branch: a choice the quest asks.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Branch {
    /// Its id.
    pub id: String,
    /// Its words.
    pub text: String,
    /// Its choices.
    pub choices: Vec<Choice>,
}

/// A quest's objective sheet.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sheet {
    /// The quest's name.
    pub quest: String,
    /// The tier it names for itself.
    pub tier: Option<Value>,
    /// Its objectives.
    pub objectives: Vec<Objective>,
    /// Its outcomes, first holding first.
    pub outcomes: Vec<Outcome>,
    /// Its branches.
    pub branches: Vec<Branch>,
    /// The outcome a success with none latched reads as (else `done`).
    pub success: Option<String>,
    /// The family it is filed under.
    #[serde(skip)]
    pub family: String,
}

#[derive(Deserialize)]
struct FamilyFile {
    family: String,
    #[serde(default)]
    sheets: Vec<Sheet>,
}

/// One text patch: `old` found exactly `count` times, each made `new`.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct TextPatch {
    /// The text found.
    pub old: String,
    /// The text put in its place.
    pub new: String,
    /// How many times it must be found.
    pub count: usize,
}

#[derive(Deserialize)]
struct PatchFile {
    family: String,
    #[serde(default)]
    patches: Ordered<Vec<TextPatch>>,
}

struct Registry {
    sheets: Vec<Sheet>,
    by_name: HashMap<String, usize>,
    patches: HashMap<String, Vec<TextPatch>>,
    faults: Vec<String>,
}

fn registry() -> &'static Registry {
    static R: OnceLock<Registry> = OnceLock::new();
    R.get_or_init(|| {
        let mut r =
            Registry { sheets: Vec::new(), by_name: HashMap::new(), patches: HashMap::new(), faults: Vec::new() };
        for (i, text) in SHEET_FILES.iter().enumerate() {
            match serde_json::from_str::<FamilyFile>(text) {
                Ok(f) if f.family == QL_FAMILY_NAMES[i] => {
                    for mut s in f.sheets {
                        let key = s.quest.to_uppercase();
                        // a duplicate is the sheet law's to name; the first stands
                        if key.is_empty() || r.by_name.contains_key(&key) {
                            continue;
                        }
                        s.family = f.family.clone();
                        r.by_name.insert(key, r.sheets.len());
                        r.sheets.push(s);
                    }
                }
                Ok(f) => r.faults.push(format!("sheets: {} out of order", f.family)),
                Err(e) => r.faults.push(format!("sheets {}: {e}", QL_FAMILY_NAMES[i])),
            }
        }
        for text in PATCH_FILES {
            match serde_json::from_str::<PatchFile>(text) {
                Ok(f) if QL_FAMILY_NAMES.contains(&f.family.as_str()) => {
                    for (name, list) in f.patches.0 {
                        let key = name.to_uppercase();
                        if r.patches.contains_key(&key) {
                            r.faults.push(format!("qlPatches: {name} is patched by two families"));
                            continue;
                        }
                        r.patches.insert(key, list);
                    }
                }
                Ok(f) => r.faults.push(format!("qlPatches: {} is no family", f.family)),
                Err(e) => r.faults.push(format!("patches: {e}")),
            }
        }
        r
    })
}

/// The quest's sheet (`sheetFor`), `None` for DFU's journal alone.
pub fn sheet_for(quest_name: &str) -> Option<&'static Sheet> {
    let r = registry();
    r.by_name.get(&quest_name.to_uppercase()).and_then(|&i| r.sheets.get(i))
}

/// Every sheet, families in order, each family's in its file's order.
pub fn sheets() -> &'static [Sheet] {
    &registry().sheets
}

/// What went wrong reading the data (empty when every file read).
pub fn data_faults() -> &'static [String] {
    &registry().faults
}

/// The quest's branch patches (`QL_PATCHES`), `None` where it has none.
pub fn patches_for(name: &str) -> Option<&'static [TextPatch]> {
    registry().patches.get(&name.to_uppercase()).map(Vec::as_slice)
}

/// Whether a quest's branch is patched in (`hasQuestlinePatch`).
pub fn has_questline_patch(name: &str) -> bool {
    patches_for(name).is_some()
}

/// `applyTextPatches`: line ends made `\n`, then each patch's text found exactly its count of times and replaced.
pub fn apply_text_patches(label: &str, name: &str, patches: &[TextPatch], text: &str) -> Result<String, String> {
    let mut out = text.replace("\r\n", "\n").replace('\r', "\n");
    for p in patches {
        if p.old.is_empty() {
            return Err(format!("{label}: {name} has a patch of no text"));
        }
        let found = out.matches(p.old.as_str()).count();
        if found != p.count {
            return Err(format!("{label}: {name} holds \"{}\" {found} times, not {}", p.old.trim(), p.count));
        }
        out = out.replace(p.old.as_str(), &p.new);
    }
    Ok(out)
}

/// `applyQuestlinePatches`: the script's text with its branch patched in.
pub fn apply_questline_patches(name: &str, text: &str) -> Result<String, String> {
    match patches_for(name) {
        Some(p) => apply_text_patches("QL-PATCH", name, p, text),
        None => Ok(text.to_string()),
    }
}

/// `questlineLines`: the lines a quest is read with - its branch patched in while `on`, else as given. A patch that
/// no longer finds its text leaves the script as given.
pub fn questline_lines(name: &str, lines: Vec<String>, on: bool) -> Vec<String> {
    if !on || !has_questline_patch(name) {
        return lines;
    }
    match apply_questline_patches(name, &lines.join("\n")) {
        Ok(t) => t.split('\n').map(str::to_string).collect(),
        Err(_) => lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_reads() {
        assert!(data_faults().is_empty(), "{:?}", data_faults());
        assert!(sheets().len() >= 300);
        assert_eq!(sheet_for("qlbd01").map(|s| s.family.as_str()), Some("Questlines"));
        assert!(has_questline_patch("N0B40Y07"));
    }

    #[test]
    fn a_patch_that_misses_is_refused() {
        let p = [TextPatch { old: "a".into(), new: "b".into(), count: 2 }];
        assert!(apply_text_patches("T", "X", &p, "a").is_err());
        assert_eq!(apply_text_patches("T", "X", &p, "a\r\na").as_deref(), Ok("b\nb"));
    }
}
