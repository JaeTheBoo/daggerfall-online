//! The Inspect card's words (`src/ui/profileWindow.js`): what a player wears in its parts, the note under the card,
//! and the account record's lines. The card's layout, badges and buttons are the drawing thread's.

use serde_json::{json, Value};

use crate::js::{is_safe_integer, number_to_string, t};

/// `EQUIP_SLOTS` (src/characters/paperdoll/paperdoll.js) by the slots the card names, with each slot's word
/// (`GEAR_ROWS`), in the order a reader looks a figure over.
pub const GEAR_ROWS: [(i64, &str); 25] = [
    (12, "Head"),
    (14, "Cloak"),
    (16, "Cloak"),
    (13, "Right arm"),
    (15, "Left arm"),
    (18, "Chest"),
    (17, "Clothes"),
    (20, "Hands"),
    (23, "Legs"),
    (24, "Legs"),
    (26, "Feet"),
    (19, "Right hand"),
    (21, "Left hand"),
    (0, "Amulet"),
    (1, "Amulet"),
    (2, "Bracelet"),
    (3, "Bracelet"),
    (6, "Bracer"),
    (7, "Bracer"),
    (4, "Ring"),
    (5, "Ring"),
    (8, "Mark"),
    (9, "Mark"),
    (10, "Crystal"),
    (11, "Crystal"),
];

/// `GEAR_PARTS`: the parts in the card's order, with their heads.
pub const GEAR_PARTS: [(&str, &str); 4] =
    [("hand", "In hand"), ("armour", "Armour"), ("clothing", "Clothing"), ("jewellery", "Jewellery")];

/// `gearPartOf(slot, it)`: the part a worn piece stands in. A hand's piece is in hand whatever it is.
pub fn gear_part_of(slot: i64, it: &Value) -> &'static str {
    let group = it.get("group").and_then(Value::as_str);
    if slot == 19 || slot == 21 || group == Some("Weapons") {
        "hand"
    } else if group == Some("Armor") {
        "armour"
    } else if group == Some("Jewellery") {
        "jewellery"
    } else {
        "clothing"
    }
}

/// One worn piece's row: the slot's word, the item's long name, its part.
#[derive(Debug, Clone, PartialEq)]
pub struct GearRow {
    pub slot: String,
    pub name: String,
    pub part: &'static str,
}

/// `gearRows(look)`: the look's worn items in `GEAR_ROWS` order, the first item a slot names standing. `name` is
/// `itemLongName` (dfo-items' namer, which needs the loaded templates), passed in by the host.
pub fn gear_rows(look: &Value, name: impl Fn(&Value) -> String) -> Vec<GearRow> {
    let empty = Vec::new();
    let items = look.get("items").and_then(Value::as_array).unwrap_or(&empty);
    let mut by_slot: Vec<(i64, &Value)> = Vec::new();
    for it in items {
        let slot = it.get("equipSlot").and_then(Value::as_f64).filter(|x| x.is_finite() && x.fract() == 0.0);
        // `it &&`: any value but null/false/0/"" stands; a non-object has no equipSlot anyway
        if let Some(s) = slot {
            if by_slot.iter().all(|(k, _)| *k as f64 != s) {
                by_slot.push((s as i64, it));
            }
        }
    }
    GEAR_ROWS
        .iter()
        .filter_map(|&(slot, label)| {
            let it = by_slot.iter().find(|(k, _)| *k == slot)?.1;
            Some(GearRow { slot: label.into(), name: name(it), part: gear_part_of(slot, it) })
        })
        .collect()
}

/// A part's row: the slot's word (plural for a pair) and the names worn there.
#[derive(Debug, Clone, PartialEq)]
pub struct GearGroupRow {
    pub slot: String,
    pub names: Vec<String>,
}

/// A part's rows, each with the singular word the pair check reads.
type PartRows = Vec<(String, GearGroupRow)>;

/// `gearGroups(rows)`: the rows in their parts (empty parts left out), a pair in two slots of one word one row
/// under the plural with both names.
pub fn gear_groups(rows: &[GearRow]) -> Vec<(&'static str, Vec<GearGroupRow>)> {
    // (one, row) per part, `one` the singular word the pair check reads
    let mut parts: Vec<(&str, &str, PartRows)> = GEAR_PARTS.iter().map(|&(k, h)| (k, h, Vec::new())).collect();
    for r in rows {
        let at = parts.iter().position(|p| p.0 == r.part).unwrap_or(2);
        let part = &mut parts[at].2;
        if let Some((one, last)) = part.last_mut() {
            if *one == r.slot {
                last.names.push(r.name.clone());
                last.slot = format!("{}s", r.slot);
                continue;
            }
        }
        part.push((r.slot.clone(), GearGroupRow { slot: r.slot.clone(), names: vec![r.name.clone()] }));
    }
    parts
        .into_iter()
        .filter(|p| !p.2.is_empty())
        .map(|(_, head, rows)| (head, rows.into_iter().map(|(_, r)| r).collect()))
        .collect()
}

/// `PROFILE_STATES`.
pub const PROFILE_STATES: [&str; 4] = ["asking", "answered", "silent", "unsupported"];

/// `profileNote(state, who)`: the line under the card for its state, None when it answered.
pub fn profile_note(state: &str, who: &str) -> Option<String> {
    match state {
        "asking" => Some(format!("Asking {who} for their card...")),
        "silent" => Some(format!("{who} did not answer. This is what they are wearing.")),
        "unsupported" => Some(format!("Their card is not available yet. This is what {who} is wearing.")),
        _ => None,
    }
}

/// `DUEL_RECORD_ASKING`.
pub const DUEL_RECORD_ASKING: &str = "Duels: asking...";

/// `profileDuelLine(record)`: "asking" (a string) answers the asking line; else the duelling record's words.
pub fn profile_duel_line(record: &Value) -> Option<String> {
    if record.as_str() == Some("asking") {
        return Some(DUEL_RECORD_ASKING.into());
    }
    dfo_arena::duel::record::duel_record_text(record).map(|w| format!("Duels: {w}"))
}

/// A record's `<group>.<field>` count, when it is a whole positive number.
fn count(record: &Value, group: &str, field: &str) -> Option<f64> {
    let n = record.as_object()?.get(group)?.get(field)?.as_f64()?;
    (is_safe_integer(n) && n > 0.0).then_some(n)
}

/// `profileGateLine` .. `profileKetchLine`: the record's lines, each said only once there is one. The keys are
/// `profileRecordLines`' (gates, raids, serpents, dragons, hours, stars, voyages).
pub fn profile_record_line(key: &str, record: &Value) -> Option<String> {
    let (group, field, key_t, en) = match key {
        "gates" => ("gates", "closed", "", "Breaches closed: {n}"),
        "raids" => ("raids", "defended", "", "Towns defended: {n}"),
        "serpents" => ("serpents", "slain", "", "Serpents slain: {n}"),
        "dragons" => ("dragons", "slain", "dragon.card.profile", "Dragons slain: {n}"),
        "hours" => ("sds", "broken", "", "Hours broken: {n}"),
        "stars" => ("stars", "held", "starfall.card.profile", "Stars held: {n}"),
        "voyages" => ("ketch", "sailed", "ketch.card.profile", "Voyages sailed: {n}"),
        _ => return None,
    };
    let n = count(record, group, field)?;
    Some(if key_t.is_empty() { en.replace("{n}", &number_to_string(n)) } else { t(key_t, en, &json!({ "n": n })) })
}

/// `profileRecordLines(record)`'s keys, in its order.
pub const RECORD_LINES: [&str; 7] = ["gates", "raids", "serpents", "dragons", "hours", "stars", "voyages"];

/// `profileRenown(v, lv)`: the view's level and its title as the session knows them now; None keeps the view's.
pub fn profile_renown(view_level: Option<&str>, lv: f64) -> Option<(String, String)> {
    let text = dfo_netrest::laws::renown::renown_text(lv)?;
    (view_level != Some(text.as_str())).then(|| (text, format!("Renown {}", number_to_string(lv))))
}
