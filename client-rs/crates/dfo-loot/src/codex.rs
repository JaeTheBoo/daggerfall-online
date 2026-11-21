//! The codex (`src/systems/loot/lootCodex.js`): every Legendary, Aetheric and Gilded record a character has found and
//! the day it first did; the rows its page lists, a found record whole and an unfound one by its hint. The codex is
//! the character's state ([`Codex`]), saved under `CODEX_SAVE_VENDOR`; the day comes from the world's clock, and the
//! words and sound of a first find are the caller's to show.

use dfo_items::Item;
use serde_json::{json, Map, Value};

use crate::imprint::{codex_id_ok, whole_day};
use crate::rarity::{data::LadderData, Ladder, LegendaryRec};

pub use crate::imprint::CODEX_SAVE_VENDOR;
/// The take listener's and the round hook's name.
pub const CODEX: &str = "lootCodex";
/// The three kinds the codex keeps.
pub const KINDS: [&str; 3] = ["legendary", "aetheric", "gilded"];
/// Where a Gilded record is said to be, when it says nothing of its own.
pub const GILDED_HINT: &str = "Said to lie in the brass of the Hour, once in a long while";

/// `FAMILY_HINT[family]`.
pub fn family_hint(family: &str) -> Option<&'static str> {
    Some(match family {
        "undead" => "Said to be carried by the undead",
        "daedra" => "Said to be held by the daedra",
        "dragon" => "Said to lie in a dragon's hoard",
        "beast" => "Said to be found among the beasts of the wild",
        "brute" => "Said to be carried by orcs and giants",
        "caster" => "Said to be kept by mages and witches",
        "rogue" => "Said to pass among thieves and assassins",
        "warrior" => "Said to be borne by warriors and knights",
        _ => return None,
    })
}

/// `CODEX_FIND(name, kind)`: a first find's words.
pub fn codex_find_words(name: &str, kind: &str) -> String {
    let what = match kind {
        "gilded" => "a Gilded piece",
        "aetheric" => "an Aetheric piece",
        _ => "a Legendary",
    };
    format!("{name} - {what}! Added to your codex.")
}

/// Whether a kind's record exists (`RECORD_OF[kind](id)`).
fn record_exists(ladder: &Ladder, kind: &str, id: &str) -> bool {
    let d = LadderData::get();
    match kind {
        "legendary" => ladder.legendary_by_id(id).is_some(),
        "aetheric" => d.aetheric.iter().any(|r| r.id == id),
        "gilded" => d.gilded.iter().any(|r| r.id == id),
        _ => false,
    }
}

fn record_name(ladder: &Ladder, kind: &str, id: &str) -> Option<String> {
    let d = LadderData::get();
    match kind {
        "legendary" => ladder.legendary_by_id(id).map(|r| r.name.clone()),
        "aetheric" => d.aetheric.iter().find(|r| r.id == id).map(|r| r.name.clone()),
        "gilded" => d.gilded.iter().find(|r| r.id == id).map(|r| r.name.clone()),
        _ => None,
    }
}

/// `codexKey(item)`: what a piece is to the codex - `(kind, id)` - or `None`.
pub fn codex_key(ladder: &Ladder, item: &Item) -> Option<(&'static str, String)> {
    for kind in KINDS {
        if item.str("rarity") == Some(kind) {
            if let Some(id) = item.str(kind).filter(|id| record_exists(ladder, kind, id)) {
                return Some((kind, id.to_string()));
            }
        }
    }
    None
}

/// The day a world minute falls on (`_day()`).
pub fn day_of(world_minutes: f64) -> f64 {
    let m = if world_minutes.is_nan() { 0.0 } else { world_minutes };
    0f64.max((m / 1440.0).floor())
}

/// A character's codex: each kind's found ids and the day each was first found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Codex {
    pub legendary: Map<String, Value>,
    pub aetheric: Map<String, Value>,
    pub gilded: Map<String, Value>,
    /// A save without the codex fills it silently at its first sweep.
    pub backfill: bool,
}

/// A first find the codex just took: its kind and the words the page says (unless quiet).
#[derive(Clone, Debug, PartialEq)]
pub struct Find {
    pub kind: &'static str,
    pub id: String,
    pub words: Option<String>,
}

impl Codex {
    fn kind(&self, kind: &str) -> Option<&Map<String, Value>> {
        match kind {
            "legendary" => Some(&self.legendary),
            "aetheric" => Some(&self.aetheric),
            "gilded" => Some(&self.gilded),
            _ => None,
        }
    }

    fn kind_mut(&mut self, kind: &str) -> Option<&mut Map<String, Value>> {
        match kind {
            "legendary" => Some(&mut self.legendary),
            "aetheric" => Some(&mut self.aetheric),
            "gilded" => Some(&mut self.gilded),
            _ => None,
        }
    }

    /// `foundDay(kind, id)`.
    pub fn found_day(&self, kind: &str, id: &str) -> Option<f64> {
        self.kind(kind)?.get(id).and_then(Value::as_f64)
    }

    /// `foundIds(kind)`.
    pub fn found_ids(&self, kind: &str) -> Vec<String> {
        self.kind(kind).map(|m| m.keys().cloned().collect()).unwrap_or_default()
    }

    /// `noteFind(item, {quiet})`: a record not yet in the codex taken in on `day`. Answers the find, with the words
    /// to say unless quiet (the banner's `presentCodexFind` may say them instead).
    pub fn note_find(&mut self, ladder: &Ladder, item: &Item, day: f64, quiet: bool) -> Option<Find> {
        if !ladder.on {
            return None;
        }
        let (kind, id) = codex_key(ladder, item)?;
        if self.found_day(kind, &id).is_some() {
            return None;
        }
        self.kind_mut(kind)?.insert(id.clone(), crate::shared::js::number(day));
        let words = (!quiet).then(|| {
            let name =
                record_name(ladder, kind, &id).or_else(|| item.str("name").map(String::from)).unwrap_or_default();
            codex_find_words(&name, kind)
        });
        Some(Find { kind, id, words })
    }

    /// `sweepCodex(entity)`: every piece of a pack and of what its wearer wears; a save's first sweep is quiet.
    pub fn sweep(&mut self, ladder: &Ladder, pack: &[Item], worn: &[Item], day: f64) -> Vec<Find> {
        if !ladder.on {
            return Vec::new();
        }
        let quiet = self.backfill;
        self.backfill = false;
        pack.iter().chain(worn.iter()).filter_map(|it| self.note_find(ladder, it, day, quiet)).collect()
    }

    /// `validCodexRecord(r)`: each kind a map of known ids to whole days; anything else dropped.
    pub fn valid_record(ladder: &Ladder, r: &Value) -> Codex {
        let mut out = Codex::default();
        for kind in KINDS {
            let Some(m) = r.get(kind).and_then(Value::as_object) else { continue };
            for (id, day) in m {
                if !codex_id_ok(id) || !whole_day(day) || !record_exists(ladder, kind, id) {
                    continue;
                }
                if let Some(k) = out.kind_mut(kind) {
                    k.insert(id.clone(), day.clone());
                }
            }
        }
        out
    }

    /// `restoreSaveData(r)`: the codex off a save; a save without one (or marked `fill`) backfills.
    pub fn restore(ladder: &Ladder, r: &Value) -> Codex {
        let mut c = Self::valid_record(ladder, r);
        c.backfill = !r.is_object() || r.get("fill") == Some(&Value::Bool(true));
        c
    }

    /// `getSaveData()`.
    pub fn save_data(&self) -> Value {
        json!({ "legendary": self.legendary, "aetheric": self.aetheric, "gilded": self.gilded })
    }

    /// `newSaveData()`: what a save without a codex is handed.
    pub fn new_save_data() -> Value {
        json!({ "legendary": {}, "aetheric": {}, "gilded": {}, "fill": true })
    }

    /// `codexRows()`: the Legendary rows, a found record whole, an unfound one's name withheld and its hint.
    pub fn rows(&self, ladder: &Ladder) -> Vec<Value> {
        ladder.all_legendaries().map(|r| self.row(ladder, r)).collect()
    }

    fn row(&self, ladder: &Ladder, r: &LegendaryRec) -> Value {
        let day = self.found_day("legendary", &r.id);
        let found = day.is_some();
        let hint =
            r.found.as_deref().and_then(family_hint).map(String::from).or_else(|| r.hint.clone()).unwrap_or_default();
        json!({
            "id": r.id, "kind": "legendary", "name": if found { Some(r.name.clone()) } else { None }, "group": r.group,
            "found": found, "day": day.map(crate::shared::js::number), "hint": hint,
            "power": if found { ladder.power_of(&r.id) } else { None }, "lore": if found { r.lore.clone() } else { None },
        })
    }

    /// `codexSets()`: the Aetheric sets' rows, in the records' order.
    pub fn sets(&self) -> Vec<Value> {
        let mut sets: Vec<(String, Vec<Value>)> = Vec::new();
        for r in &LadderData::get().aetheric {
            let day = self.found_day("aetheric", &r.id);
            let row = json!({ "id": r.id, "name": day.map(|_| r.name.clone()), "found": day.is_some(), "day": day.map(crate::shared::js::number) });
            match sets.iter_mut().find(|(s, _)| *s == r.set) {
                Some((_, p)) => p.push(row),
                None => sets.push((r.set.clone(), vec![row])),
            }
        }
        sets.into_iter().map(|(set, pieces)| json!({ "set": set, "pieces": pieces })).collect()
    }

    /// `codexGilded()`: the Gilded rows.
    pub fn gilded_rows(&self) -> Vec<Value> {
        LadderData::get()
            .gilded
            .iter()
            .map(|r| {
                let day = self.found_day("gilded", &r.id);
                let found = day.is_some();
                json!({
                    "id": r.id, "kind": "gilded", "name": if found { Some(r.name.clone()) } else { None }, "group": r.group,
                    "found": found, "day": day.map(crate::shared::js::number),
                    "hint": r.hint.clone().unwrap_or_else(|| GILDED_HINT.to_string()),
                    "power": if found { r.power.clone() } else { None }, "lore": if found { r.lore.clone() } else { None },
                })
            })
            .collect()
    }

    /// `codexCount()`: how many found, of how many.
    pub fn count(&self, ladder: &Ladder) -> Value {
        let d = LadderData::get();
        let found = ladder.all_legendaries().filter(|r| self.found_day("legendary", &r.id).is_some()).count();
        json!({
            "legendary": found, "legendaries": ladder.all_legendaries().count(),
            "aetheric": self.aetheric.len(), "aetherics": d.aetheric.len(),
            "gilded": self.gilded.len(), "gildeds": d.gilded.len(),
        })
    }

    /// `codexFound(id)`: whether this codex holds Legendary `id` (the imprint's `found`).
    pub fn found(&self, id: &str) -> bool {
        self.found_day("legendary", id).is_some()
    }
}
