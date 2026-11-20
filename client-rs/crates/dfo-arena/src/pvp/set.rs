//! The PvP set's law (src/systems/wild/pvpSet.js): while my flag is up in the zone the hotbar shows a second set of
//! slots, toolkit spells made in the PvP menu and items; the saved record, an old save's bar, and a slot's marks.

use serde_json::Value;

use super::js::{ceil, js_string, max, min};
use super::kit::{is_kit_id, kit_bar_of, kit_def, kit_slot_name, kit_slot_of, kit_slot_value, KitSlot};
use super::text::Text;

/// `PVP_SET` (src/systems/wild/pvpSet.js): the set's slots, the most made spells, the slot the old bar's first spell lands on.
pub const PVP_SET_SLOTS: usize = 16;
/// `PVP_SET.made` (src/systems/wild/pvpSet.js).
pub const PVP_SET_MADE: usize = 24;
/// `PVP_SET.kitFrom` (src/systems/wild/pvpSet.js).
pub const PVP_SET_KIT_FROM: usize = 2;

/// A set entry as saved (src/systems/wild/pvpSet.js `kitEntry` / `entryOf`).
#[derive(Debug, Clone, PartialEq)]
pub enum SetEntry {
    /// A made toolkit spell, with its name.
    Kit {
        /// The slot.
        kit: KitSlot,
        /// Its name on the bar.
        name: String,
    },
    /// An item kind.
    Item {
        /// The item's kind.
        kind: String,
        /// Its key.
        key: String,
        /// Its name.
        name: String,
    },
}

/// A made spell as the hotbar keeps it (src/systems/wild/pvpSet.js `kitEntry`).
pub fn kit_entry(slot: &Value) -> SetEntry {
    let kit = kit_slot_of(slot, 0);
    let name = kit_slot_name(&kit_slot_value(&kit));
    SetEntry::Kit { kit, name }
}

fn same_kit(a: &KitSlot, b: &KitSlot) -> bool {
    a.id == b.id && a.pick == b.pick && a.icon == b.icon
}

fn is_kit(raw: &Value) -> bool {
    raw.get("id").and_then(Value::as_str).is_some_and(is_kit_id)
}

/// The menu's made spells as saved: toolkit spells only, each once, at most `PVP_SET_MADE` (src/systems/wild/pvpSet.js
/// `kitMadeOf`).
pub fn kit_made_of(raw: &Value) -> Vec<KitSlot> {
    let mut out: Vec<KitSlot> = Vec::new();
    for r in raw.as_array().into_iter().flatten() {
        if !is_kit(r) {
            continue;
        }
        let s = kit_slot_of(r, 0);
        if !out.iter().any(|o| same_kit(o, &s)) && out.len() < PVP_SET_MADE {
            out.push(s);
        }
    }
    out
}

/// Make a spell: the list with it at the end, or None when full (src/systems/wild/pvpSet.js `makeKit`).
pub fn make_kit(made: &[KitSlot], slot: &Value) -> Option<Vec<KitSlot>> {
    let s = kit_slot_of(slot, 0);
    if made.iter().any(|o| same_kit(o, &s)) {
        return Some(made.to_vec());
    }
    (made.len() < PVP_SET_MADE).then(|| made.iter().cloned().chain(std::iter::once(s)).collect())
}

/// The list without made spell `i` (src/systems/wild/pvpSet.js `unmakeKit`).
pub fn unmake_kit(made: &[KitSlot], i: f64) -> Vec<KitSlot> {
    made.iter().enumerate().filter(|(j, _)| *j as f64 != i).map(|(_, s)| s.clone()).collect()
}

/// A set entry as saved, or None: a toolkit spell, or an item kind (src/systems/wild/pvpSet.js `entryOf`).
pub fn entry_of(raw: &Value) -> Option<SetEntry> {
    let ty = raw.get("type").and_then(Value::as_str);
    if ty == Some("kit") {
        let kit = raw.get("kit").unwrap_or(&Value::Null);
        if is_kit(kit) {
            return Some(kit_entry(kit));
        }
    }
    if ty == Some("item") {
        if let (Some(Value::String(key)), Some(Value::String(kind))) = (raw.get("key"), raw.get("kind")) {
            let name = match raw.get("name") {
                None | Some(Value::Null) => String::new(),
                Some(v) => js_string(v),
            };
            return Some(SetEntry::Item { kind: kind.clone(), key: key.clone(), name });
        }
    }
    None
}

/// The saved PvP set (src/systems/wild/pvpSet.js `pvpStoreOf`'s answer).
#[derive(Debug, Clone, PartialEq)]
pub struct PvpStore {
    /// The set's sixteen slots.
    pub set: Vec<Option<SetEntry>>,
    /// The made spells.
    pub made: Vec<KitSlot>,
}

/// The saved record (`{ v: 2, set, made }`), or None (src/systems/wild/pvpSet.js `pvpStoreOf`).
pub fn pvp_store_of(raw: &Value) -> Option<PvpStore> {
    if raw.get("v").and_then(Value::as_f64) != Some(2.0) {
        return None;
    }
    let set = raw.get("set")?.as_array()?;
    Some(PvpStore {
        set: (0..PVP_SET_SLOTS).map(|i| set.get(i).and_then(entry_of)).collect(),
        made: kit_made_of(raw.get("made").unwrap_or(&Value::Null)),
    })
}

/// An old save's bar as a set: the spells where their keys were, the normal set's first two item slots kept
/// (src/systems/wild/pvpSet.js `pvpStoreFromV1`).
pub fn pvp_store_from_v1(v1: &Value, main: &[Value]) -> PvpStore {
    let bar = kit_bar_of(v1);
    let set = (0..PVP_SET_SLOTS)
        .map(|i| {
            if i < PVP_SET_KIT_FROM {
                let m = main.get(i)?;
                return if m.get("type").and_then(Value::as_str) == Some("item") { entry_of(m) } else { None };
            }
            bar.get(i - PVP_SET_KIT_FROM).map(|s| kit_entry(&kit_slot_value(s)))
        })
        .collect();
    let made = kit_made_of(&Value::Array(bar.iter().map(kit_slot_value).collect()));
    PvpStore { set, made }
}

/// A made spell's tag in the menu: where it lands (src/systems/wild/pvpSet.js `kitTag`).
pub fn kit_tag(id: &str) -> Text {
    match id {
        "damage" => Text::new("pvp.set.area", "Area"),
        "resurrect" => Text::new("pvp.set.touch", "Touch"),
        _ => Text::new("pvp.set.gift", "You or ally"),
    }
}

/// A made spell's cost as the menu lists it (src/systems/wild/pvpSet.js `kitCostLine`).
pub fn kit_cost_line(id: &str) -> Text {
    Text::num("pvp.set.cost", "{n}% magicka", "n", kit_def(id).map_or(0.0, |d| d.cost))
}

/// The refusal while the combat lock runs, `left_ms` of it left (src/systems/wild/pvpSet.js `pvpSetLockLine`).
pub fn pvp_set_lock_line(left_ms: f64) -> Text {
    Text::num(
        "pvp.set.locked",
        "You are in combat. You can change your PvP spells in {s} s.",
        "s",
        max(1.0, ceil(left_ms / 1000.0)),
    )
}

/// What a slot shows (src/systems/wild/pvpSet.js `pvpSlotMarks`'s argument).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotAsk {
    /// A toolkit spell's slot.
    pub kit: bool,
    /// What a cast charges now.
    pub cost: f64,
    /// My magicka.
    pub magicka: f64,
    /// The slot last cast.
    pub last: bool,
    /// When it was cast, ms.
    pub cast_at: f64,
    /// The cast clock, ms.
    pub recover_ms: f64,
    /// Now, ms.
    pub now: f64,
    /// The combat lock runs.
    pub locked: bool,
}

impl Default for SlotAsk {
    fn default() -> Self {
        SlotAsk {
            kit: false,
            cost: 0.0,
            magicka: 0.0,
            last: false,
            cast_at: f64::NEG_INFINITY,
            recover_ms: 0.0,
            now: 0.0,
            locked: false,
        }
    }
}

/// A slot's marks (src/systems/wild/pvpSet.js `pvpSlotMarks`): an item slot carries `lock` alone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotMarks {
    /// What a cast charges (a kit slot's).
    pub cost: Option<f64>,
    /// My magicka is under it.
    pub short: Option<bool>,
    /// The slot last cast.
    pub last: Option<bool>,
    /// The share of the cast clock left, 1 just cast, 0 ready.
    pub cd: Option<f64>,
    /// The combat lock.
    pub lock: bool,
}

/// A slot's marks on the bar (src/systems/wild/pvpSet.js `pvpSlotMarks`).
pub fn pvp_slot_marks(q: &SlotAsk) -> SlotMarks {
    if !q.kit {
        return SlotMarks { cost: None, short: None, last: None, cd: None, lock: q.locked };
    }
    let cd =
        if q.recover_ms > 0.0 { max(0.0, min(1.0, (q.cast_at + q.recover_ms - q.now) / q.recover_ms)) } else { 0.0 };
    SlotMarks { cost: Some(q.cost), short: Some(q.magicka < q.cost), last: Some(q.last), cd: Some(cd), lock: q.locked }
}
