//! `src/net/armoryLaw.js`: the Aura Armory - its pieces, and the kit a token carries (one character a slot).

use serde_json::{Map, Value};

/// src/net/armoryLaw.js `ARMORY_SLOTS`: the slots, in the kit's order.
pub const ARMORY_SLOTS: [&str; 5] = ["head", "torso", "arms", "legs", "weapon"];
/// src/net/armoryLaw.js `ARMORY_EMPTY`: an empty slot in a kit.
pub const ARMORY_EMPTY: char = '0';
/// src/net/armoryLaw.js `ARMORY_LINES`.
pub const ARMORY_LINES: [&str; 4] = ["dagonfire", "eternal", "guild", "crystal"];

/// One piece (src/net/armoryLaw.js `ARMORY_PIECES` row).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArmoryPiece {
    /// Its key.
    pub key: &'static str,
    /// Its slot.
    pub slot: &'static str,
    /// Its character in a kit.
    pub code: char,
    /// Its line.
    pub line: &'static str,
}

const fn p(key: &'static str, slot: &'static str, code: char, line: &'static str) -> ArmoryPiece {
    ArmoryPiece { key, slot, code, line }
}

/// src/net/armoryLaw.js `ARMORY_PIECES`: every piece, in the catalogue's order.
pub const ARMORY_PIECES: [ArmoryPiece; 12] = [
    p("burningcrown", "head", 'a', "dagonfire"),
    p("emberheart", "torso", 'a', "dagonfire"),
    p("ashbound", "arms", 'a', "dagonfire"),
    p("cinderstride", "legs", 'a', "dagonfire"),
    p("breachbrand", "weapon", 'a', "dagonfire"),
    p("eternalhalo", "head", 'b', "eternal"),
    p("eternalsigil", "torso", 'b', "eternal"),
    p("eternalarmlets", "arms", 'b', "eternal"),
    p("eternalgreaves", "legs", 'b', "eternal"),
    p("eternaledge", "weapon", 'b', "eternal"),
    p("insigniaarmlet", "arms", 'c', "guild"),
    p("crystalspurs", "arms", 'd', "crystal"),
];

/// src/net/armoryLaw.js `ARMORY_SOURCE`: how a line's pieces are had.
pub fn armory_source(line: &str) -> Option<&'static str> {
    match line {
        "dagonfire" => Some("broker"),
        "eternal" => Some("shop"),
        "guild" => Some("guild"),
        "crystal" => Some("gift"),
        _ => None,
    }
}

/// src/net/armoryLaw.js `ARMORY_NAME`: a piece's (or a set's) English name.
pub fn armory_name(key: &str) -> Option<&'static str> {
    Some(match key {
        "burningcrown" => "Crown of the Burning Door",
        "emberheart" => "Ember Heart",
        "ashbound" => "Ashbound Bracers",
        "cinderstride" => "Cinderstride",
        "breachbrand" => "Brand of the Breach",
        "eternalhalo" => "Eternal Halo",
        "eternalsigil" => "Eternal Sigil",
        "eternalarmlets" => "Eternal Armlets",
        "eternalgreaves" => "Eternal Greaves",
        "eternaledge" => "Eternal Edge",
        "insigniaarmlet" => "Insignia Armlet",
        "crystalspurs" => "Crystal Spurs",
        "eternalset" => "The Eternal Set",
        _ => return None,
    })
}

/// src/net/armoryLaw.js `armoryLinePieces`: a line's pieces, in the catalogue's order.
pub fn armory_line_pieces(line: &str) -> Vec<&'static ArmoryPiece> {
    ARMORY_PIECES.iter().filter(|p| p.line == line).collect()
}

/// src/net/armoryLaw.js `armoryPieceOf`: a piece by its key.
pub fn armory_piece_of(key: Option<&Value>) -> Option<&'static ArmoryPiece> {
    let k = key?.as_str()?;
    ARMORY_PIECES.iter().find(|p| p.key == k)
}

/// src/net/armoryLaw.js `armoryWarePieces`: a piece itself, or a set's (`eternalset`) every piece; none for anything else.
pub fn armory_ware_pieces(key: Option<&Value>) -> Vec<&'static str> {
    if let Some(p) = armory_piece_of(key) {
        return vec![p.key];
    }
    match key.and_then(Value::as_str) {
        Some("eternalset") => armory_line_pieces("eternal").iter().map(|p| p.key).collect(),
        _ => vec![],
    }
}

/// src/net/armoryLaw.js `armoryPieceAt`: the piece a slot's character names, or None.
pub fn armory_piece_at(slot: &str, code: char) -> Option<&'static ArmoryPiece> {
    if code == ARMORY_EMPTY {
        return None;
    }
    ARMORY_PIECES.iter().find(|p| p.slot == slot && p.code == code)
}

/// The kit's characters as JS indexes them (UTF-16 units; a unit that is half a pair is no piece's).
fn units(kit: &str) -> Vec<Option<char>> {
    kit.encode_utf16().map(|u| char::from_u32(u32::from(u))).collect()
}

/// src/net/armoryLaw.js `armoryKitOk`: five characters, a slot each, `0` empty - never all empty.
pub fn armory_kit_ok(kit: Option<&Value>) -> bool {
    kit.and_then(Value::as_str).is_some_and(kit_ok)
}

fn kit_ok(kit: &str) -> bool {
    let u = units(kit);
    if u.len() != ARMORY_SLOTS.len() {
        return false;
    }
    let mut any = false;
    for (i, c) in u.iter().enumerate() {
        if *c == Some(ARMORY_EMPTY) {
            continue;
        }
        if c.and_then(|c| armory_piece_at(ARMORY_SLOTS[i], c)).is_none() {
            return false;
        }
        any = true;
    }
    any
}

/// src/net/armoryLaw.js `armoryKitPieces`: a kit as its pieces' keys by slot; a kit that is not one reads all empty.
pub fn armory_kit_pieces(kit: Option<&Value>) -> Vec<(&'static str, Option<&'static str>)> {
    let s = kit.and_then(Value::as_str).filter(|k| kit_ok(k));
    let u = s.map(units).unwrap_or_default();
    ARMORY_SLOTS
        .iter()
        .enumerate()
        .map(|(i, slot)| (*slot, u.get(i).copied().flatten().and_then(|c| armory_piece_at(slot, c)).map(|p| p.key)))
        .collect()
}

/// src/net/armoryLaw.js `armoryKitOf`: the kit that wears these pieces (`{ slot: key }`, or a list of keys), or None.
pub fn armory_kit_of(worn: Option<&Value>) -> Option<String> {
    let keys: Vec<&Value> = match worn {
        Some(Value::Array(a)) => a.iter().collect(),
        Some(Value::Object(m)) => m.values().collect(),
        _ => vec![],
    };
    kit_of_keys(&keys)
}

fn kit_of_keys(keys: &[&Value]) -> Option<String> {
    let mut chars = [ARMORY_EMPTY; 5];
    for k in keys {
        if let Some(p) = armory_piece_of(Some(k)) {
            if let Some(i) = ARMORY_SLOTS.iter().position(|s| *s == p.slot) {
                chars[i] = p.code;
            }
        }
    }
    let kit: String = chars.iter().collect();
    kit_ok(&kit).then_some(kit)
}

/// src/net/armoryLaw.js `armoryLineKit`: the kit that wears a line's every piece, or None.
pub fn armory_line_kit(line: &str) -> Option<String> {
    let keys: Vec<Value> = armory_line_pieces(line).iter().map(|p| Value::from(p.key)).collect();
    kit_of_keys(&keys.iter().collect::<Vec<_>>())
}

/// src/net/armoryLaw.js `armoryKitWith`: the kit with one slot changed (`key` None empties it); None for a kit left empty.
pub fn armory_kit_with(kit: Option<&Value>, slot: &str, key: Option<&Value>) -> Option<String> {
    let base = kit.and_then(Value::as_str).filter(|k| kit_ok(k)).map_or_else(|| "00000".to_string(), str::to_string);
    let keep = || kit_ok(&base).then(|| base.clone());
    let Some(i) = ARMORY_SLOTS.iter().position(|s| *s == slot) else { return keep() };
    let p = match key {
        None | Some(Value::Null) => None,
        k => match armory_piece_of(k) {
            Some(p) if p.slot == slot => Some(p),
            _ => return keep(),
        },
    };
    let mut chars: Vec<char> = base.chars().collect();
    chars[i] = p.map_or(ARMORY_EMPTY, |p| p.code);
    let next: String = chars.into_iter().collect();
    kit_ok(&next).then_some(next)
}

/// src/net/armoryLaw.js `armoryKitHeld`: the kit less every piece not in `held`; None when nothing held is left.
pub fn armory_kit_held(kit: Option<&Value>, held: &[&str]) -> Option<String> {
    let keys: Vec<Value> = armory_kit_pieces(kit)
        .into_iter()
        .filter_map(|(_, k)| k.filter(|k| held.contains(k)).map(Value::from))
        .collect();
    kit_of_keys(&keys.iter().collect::<Vec<_>>())
}

/// The pieces as the JS's records (key, slot, code, line, source).
pub fn armory_pieces_value() -> Value {
    Value::Array(
        ARMORY_PIECES
            .iter()
            .map(|p| {
                let mut m = Map::new();
                m.insert("key".into(), p.key.into());
                m.insert("slot".into(), p.slot.into());
                m.insert("code".into(), p.code.to_string().into());
                m.insert("line".into(), p.line.into());
                m.insert("source".into(), armory_source(p.line).into());
                Value::Object(m)
            })
            .collect(),
    )
}
