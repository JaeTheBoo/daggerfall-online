//! The ladder's own tables, as the JS holds them: `data/ladder.json` is `conformance/loot/ladder.mjs`'s table dump
//! (every Legendary record the client boots with, the records' powers, the Rare flavours with their retired marks, the
//! dress class of each garment template). The item law's tables are `dfo_items::lawdata`.

use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;
use serde_json::{Map, Value};

/// The embedded copy of the fixture's table.
pub const LADDER_JSON: &str = include_str!("../../data/ladder.json");

/// A Legendary record: its name a player learns, its group and templates, its lines, its enchantment, the family it is
/// found among, its lore and its own power (a mod's record; the port's are in `powers`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct LegendaryRec {
    pub id: String,
    pub name: String,
    pub group: String,
    pub templates: Option<Vec<f64>>,
    #[serde(default)]
    pub exclusive: bool,
    /// A record its own source mints whole: no roll lands on it.
    #[serde(default)]
    pub unrolled: bool,
    pub affixes: Vec<Value>,
    pub enchantment: Option<Value>,
    pub found: Option<String>,
    pub lore: Option<String>,
    pub power: Option<Value>,
    /// Where a record of no family is said to be found.
    pub hint: Option<String>,
}

/// A Rare flavour: a DFU catalogue row; a retired one is never drawn.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Flavour {
    #[serde(rename = "type")]
    pub kind: f64,
    pub param: f64,
    #[serde(default)]
    pub retired: bool,
}

/// An Aetheric record as the codex names it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct AethericName {
    pub id: String,
    pub name: String,
    pub set: String,
}

/// A Gilded record as the codex shows it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct GildedRec {
    pub id: String,
    pub name: String,
    pub group: String,
    pub hint: Option<String>,
    pub power: Option<Value>,
    pub lore: Option<String>,
}

/// Every table the ladder reads beside the law's.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LadderData {
    pub legendaries: Vec<LegendaryRec>,
    pub powers: Map<String, Value>,
    pub rare_flavours: HashMap<String, Vec<Flavour>>,
    pub aetheric: Vec<AethericName>,
    pub gilded: Vec<GildedRec>,
    #[serde(deserialize_with = "keyed_by_index")]
    pub dress_class: HashMap<i64, String>,
}

fn keyed_by_index<'de, D: serde::Deserializer<'de>>(d: D) -> Result<HashMap<i64, String>, D::Error> {
    let m: HashMap<String, String> = HashMap::deserialize(d)?;
    Ok(m.into_iter().filter_map(|(k, v)| k.parse().ok().map(|k| (k, v))).collect())
}

impl LadderData {
    /// The embedded tables, read once.
    pub fn get() -> &'static LadderData {
        static DATA: OnceLock<LadderData> = OnceLock::new();
        DATA.get_or_init(|| serde_json::from_str(LADDER_JSON).unwrap_or_else(|e| panic!("data/ladder.json: {e}")))
    }

    /// `RARE_FLAVOURS[group] ?? RARE_FLAVOURS.Jewellery`.
    pub fn flavours(&self, group: Option<&str>) -> &[Flavour] {
        group
            .and_then(|g| self.rare_flavours.get(g))
            .or_else(|| self.rare_flavours.get("Jewellery"))
            .map_or(&[], Vec::as_slice)
    }
}
