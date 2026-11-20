//! A mounted trophy's numbers and words (`src/systems/hunt/trophies.js`, `src/net/trophyLaw.js`), and what a character
//! has gathered (`src/systems/hunt/gatheredLog.js`).
//!
//! Skipped: the trophy's picture (`trophyArchiveOf`, `TROPHY_BEASTS`: the beast's front frame, drawn on a plaque) is
//! the drawing side's; [`mint_trophy`] takes its archive from there.
//!
//! CLIENT-DECIDES: `mintTrophy` (src/systems/hunt/trophies.js:72) mints the piece on the page where no home holds the rules (a named
//! mark's payday, a Trophy Hunter's clean pelt); the server should mint it and hand the page its numbers.

use std::collections::BTreeMap;

use dfo_arena::arena::ladder::enemy_display_name;
use serde::Serialize;
use serde_json::{json, Map, Value};

use super::law::HUNT_MARK_NAMES;
use crate::bounty::js::{safe_int, truthy};

pub const TROPHY_TEMPLATE: i64 = 601;
pub const TROPHY_GROUP: &str = "UselessItems2";

/// `trophyBeastName(foe)`: a beast's name ("Grizzly Bear"), "?" for one the game does not name.
pub fn trophy_beast_name(foe: i64) -> String {
    enemy_display_name(foe).unwrap_or("?").into()
}

/// `trophyTitle(foe, nameIndex)`: "Gorefang the Grizzly Bear" for a mark's, the beast's own name otherwise.
pub fn trophy_title(foe: i64, name_index: Option<i64>) -> String {
    let beast = trophy_beast_name(foe);
    match name_index.and_then(|i| usize::try_from(i).ok()).and_then(|i| HUNT_MARK_NAMES.get(i)) {
        Some(name) => format!("{name} the {beast}"),
        None => beast,
    }
}

/// `trophyItemName(foe, nameIndex)`: "Trophy: Gorefang the Grizzly Bear".
pub fn trophy_item_name(foe: i64, name_index: Option<i64>) -> String {
    format!("Trophy: {}", trophy_title(foe, name_index))
}

fn is_trophy(item: &Value) -> bool {
    item.get("templateIndex").and_then(Value::as_f64) == Some(TROPHY_TEMPLATE as f64)
}

/// `trophyFoeOf(item)`: the beast a trophy is of.
pub fn trophy_foe_of(item: &Value) -> Option<i64> {
    is_trophy(item).then(|| safe_int(item.get("message"))).flatten()
}

/// `trophyNameIndexOf(item)`: a named mark's name, its index.
pub fn trophy_name_index_of(item: &Value) -> Option<i64> {
    is_trophy(item).then(|| safe_int(item.get("variant")).filter(|v| *v > 0).map(|v| v - 1)).flatten()
}

/// `trophyTitleOf(item)`.
pub fn trophy_title_of(item: &Value) -> Option<String> {
    trophy_foe_of(item).map(|f| trophy_title(f, trophy_name_index_of(item)))
}

/// A trophy's own numbers (`mintTrophy`'s fields before the template fills the rest).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrophyMint {
    pub group: &'static str,
    pub template_index: i64,
    pub variant: i64,
    pub message: i64,
    pub name: String,
    pub world_texture_archive: i64,
}

/// `mintTrophy(foe, { nameIndex })`: `None` for a beast with no picture (`archive`) or a bad id.
pub fn mint_trophy(foe: i64, name_index: Option<i64>, archive: Option<i64>) -> Option<TrophyMint> {
    let archive = archive?;
    if foe < 0 {
        return None;
    }
    let named = name_index.filter(|i| (0..HUNT_MARK_NAMES.len() as i64).contains(i));
    Some(TrophyMint {
        group: TROPHY_GROUP,
        template_index: TROPHY_TEMPLATE,
        variant: named.map_or(0, |i| i + 1),
        message: foe,
        name: trophy_item_name(foe, named),
        world_texture_archive: archive,
    })
}

/// src/scenes/huntHost.js `trophyLine(foe)`: the line a Trophy Hunter's trophy is told in.
pub fn trophy_line(foe: i64) -> String {
    format!("A trophy of the {}. It is in your pack.", trophy_beast_name(foe))
}

pub const GATHERED_VENDOR: &str = "gatheredLog";
pub const GATHERED_KINDS: [&str; 2] = ["fish", "trophies"];

/// One gathered row: how many, and the UTC day of the first.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Gathered {
    pub n: i64,
    pub day: i64,
}

/// What a character has gathered: the fish by item template, the trophies by beast.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GatheredLog {
    pub fish: BTreeMap<i64, Gathered>,
    pub trophies: BTreeMap<i64, Gathered>,
}

impl GatheredLog {
    /// `readGathered(rec)`: whole-number keys of up to five digits, each `{ n >= 1, day >= 0 }`.
    pub fn read(rec: &Value) -> Self {
        let mut out = GatheredLog::default();
        for kind in GATHERED_KINDS {
            let Some(src) = rec.get(kind).and_then(Value::as_object) else { continue };
            let into = if kind == "fish" { &mut out.fish } else { &mut out.trophies };
            for (k, v) in src {
                if k.is_empty() || k.len() > 5 || !k.bytes().all(|b| b.is_ascii_digit()) {
                    continue;
                }
                let (Some(n), Some(day)) = (safe_int(v.get("n")), safe_int(v.get("day"))) else { continue };
                if n >= 1 && day >= 0 && truthy(Some(v)) {
                    into.insert(k.parse().unwrap_or(0), Gathered { n, day });
                }
            }
        }
        out
    }

    /// `noteGathered(kind, key, day)`: one more of `key` on UTC day `day`, the first's day kept.
    pub fn note(&mut self, kind: &str, key: f64, day: f64) -> bool {
        if !GATHERED_KINDS.contains(&kind) || !crate::bounty::js::is_safe_integer(key) || key < 0.0 {
            return false;
        }
        let d = if crate::bounty::js::is_safe_integer(day) && day >= 0.0 { day as i64 } else { 0 };
        let into = if kind == "fish" { &mut self.fish } else { &mut self.trophies };
        let row = into.entry(key as i64).or_insert(Gathered { n: 0, day: d });
        row.n += 1;
        true
    }

    /// A kind's rows as the save writes them (`{ key: { n, day } }`).
    pub fn of(&self, kind: &str) -> Value {
        let rows = if kind == "fish" { &self.fish } else { &self.trophies };
        Value::Object(
            rows.iter().map(|(k, g)| (k.to_string(), json!({ "n": g.n, "day": g.day }))).collect::<Map<_, _>>(),
        )
    }

    /// The save's record.
    pub fn to_json(&self) -> Value {
        json!({ "fish": self.of("fish"), "trophies": self.of("trophies") })
    }
}
