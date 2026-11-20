//! One's own things set down in a room: which items are furniture and the looks they may take
//! (`src/systems/decor/decorFurnish.js`), an item's descriptor as the decor law carries it and the lines said when
//! things come back (`src/systems/decor/decorItems.js`, `src/systems/decor/homeStranded.js`). An item is read as its JSON record.

use serde_json::{json, Value};

use super::law::{decor_item_of, DECOR_ARTIFACT_UNKNOWN, TROPHY_TEMPLATE};
use super::val::{get, is_num, is_str, num_str, safe_int, truthy};
use crate::js::{num, to_int32};

/// Daggerfall's Furniture group's templates, 217 to 245 (`GROUP_TEMPLATE_INDICES.Furniture`).
pub fn furniture_template(t: f64) -> bool {
    (217.0..=245.0).contains(&t) && t.fract() == 0.0
}
/// `src/net/recipeLaw.js` STONE_DECOR: the Sculptor's four pieces and the one model each stands as.
pub const STONE_DECOR: [(f64, f64); 4] = [(696.0, 62315.0), (697.0, 62322.0), (698.0, 41220.0), (699.0, 74091.0)];
/// `stoneDecorModel(templateIndex)`.
pub fn stone_decor_model(t: Option<&Value>) -> Option<f64> {
    let t = t?.as_f64()?;
    STONE_DECOR.iter().find(|(s, _)| *s == t).map(|(_, m)| *m)
}
/// The beds, the tables and chairs, and the two pillows with a picture of their own.
pub const FURNISH_BEDS: [f64; 4] = [217.0, 218.0, 219.0, 220.0];
pub const FURNISH_TABLES_AND_CHAIRS: [f64; 12] =
    [221.0, 222.0, 223.0, 224.0, 225.0, 226.0, 227.0, 228.0, 229.0, 230.0, 231.0, 232.0];
pub const FURNISH_PILLOWS: [f64; 2] = [235.0, 236.0];

/// `isFurnishing(item)`: a piece of Daggerfall's Furniture group, or a Sculptor's stone piece.
pub fn is_furnishing(item: Option<&Value>) -> bool {
    let t = get(item, "templateIndex").and_then(Value::as_f64);
    is_str(get(item, "group"), "Furniture")
        && t.is_some_and(|t| furniture_template(t) || STONE_DECOR.iter().any(|s| s.0 == t))
}
/// `furnishingKinds(item)`: the catalogue kinds a furnishing takes its look from, or None.
pub fn furnishing_kinds(item: Option<&Value>) -> Option<&'static [&'static str]> {
    if !is_furnishing(item) {
        return None;
    }
    let tv = get(item, "templateIndex");
    let t = tv.and_then(Value::as_f64)?;
    if FURNISH_PILLOWS.contains(&t) || stone_decor_model(tv).is_some() {
        return None;
    }
    if FURNISH_BEDS.contains(&t) {
        return Some(&["bed"]);
    }
    if FURNISH_TABLES_AND_CHAIRS.contains(&t) {
        return Some(&["furniture"]);
    }
    Some(&["furniture", "decor"])
}
/// `furnishingLooks(item, entries)`: the catalogue entries a furnishing may become.
pub fn furnishing_looks<'a>(item: Option<&Value>, entries: &'a [Value]) -> Vec<&'a Value> {
    let Some(kinds) = furnishing_kinds(item) else { return Vec::new() };
    entries.iter().filter(|e| kinds.iter().any(|k| is_str(get(Some(*e), "kind"), k))).collect()
}
/// `furnishingBackLine(n)`.
pub fn furnishing_back_line(n: f64) -> String {
    if n == 1.0 {
        "A piece of your furniture came back to Your things.".into()
    } else {
        format!("{} pieces of your furniture came back to Your things.", num_str(n))
    }
}
/// `ownBackLines(items, packLine)`: the pack's line, then the furniture's.
pub fn own_back_lines(items: &[Value], pack_line: &dyn Fn(f64) -> String) -> String {
    let furn = items.iter().filter(|i| is_furnishing(Some(*i))).count() as f64;
    let rest = items.len() as f64 - furn;
    let mut out = Vec::new();
    if rest > 0.0 {
        out.push(pack_line(rest));
    }
    if furn > 0.0 {
        out.push(furnishing_back_line(furn));
    }
    out.retain(|s| !s.is_empty());
    out.join(" ")
}
/// `furnishingDeliveredLine(names)`.
pub fn furnishing_delivered_line(names: &[String]) -> String {
    if names.len() == 1 {
        format!("The {} will be delivered. Place it from the Decorate panel in any room you can decorate.", names[0])
    } else {
        format!(
            "{} pieces of furniture will be delivered. Place them from the Decorate panel in any room you can decorate.",
            names.len()
        )
    }
}
/// `decorOwnBackLine(n)`: what a sale says of the owner's own things back in the pack.
pub fn decor_own_back_line(n: f64) -> String {
    if n == 1.0 {
        "One of your things that stood in it came back to your pack.".into()
    } else {
        format!("{} of your things that stood in it came back to your pack.", num_str(n))
    }
}
/// `strandedBackLine(n)`: stranded goods back in the home's chests.
pub fn stranded_back_line(n: f64) -> String {
    if n.abs() == 1.0 {
        "One thing your home's chest had lost was found and put back in it.".into()
    } else {
        format!("{} things your home's chests had lost were found and put back in them.", num_str(n))
    }
}

/// `DECOR_OWN_NEVER_GROUPS`: the groups whose items never stand as themselves.
pub const DECOR_OWN_NEVER_GROUPS: [&str; 6] = ["Weapons", "Armor", "Transportation", "Currency", "Deeds", "QuestItems"];
/// `src/net/recipeLaw.js` MASTERWORK.
pub const MASTERWORK: f64 = 4.0;

/// `decorDescriptorOf(item)`: which item it is, as the game's own numbers (the decor law's `{ t, g, m, v, a, p, pv?,
/// mk? }`), or None.
pub fn decor_descriptor_of(item: Option<&Value>) -> Option<Value> {
    if !truthy(item) {
        return None;
    }
    let group = get(item, "group");
    let g = group
        .and_then(Value::as_str)
        .and_then(|gr| dfo_items::loot::ITEM_GROUP_NAME_BY_CLASS.iter().position(|n| *n == gr))
        .map_or(Value::Null, |i| Value::from(i as u64));
    let bits = match get(item, "artifactIndexBitfield") {
        None | Some(Value::Null) => 0,
        v => to_int32(super::val::js_number(v)),
    };
    let a = if truthy(get(item, "artifact")) {
        if bits & 1 != 0 {
            Value::from(bits >> 1)
        } else {
            num(DECOR_ARTIFACT_UNKNOWN)
        }
    } else {
        Value::Null
    };
    let shown =
        is_str(group, "Paintings") || is_str(group, "Books") || is_num(get(item, "templateIndex"), TROPHY_TEMPLATE);
    let p = match safe_int(get(item, "message")) {
        Some(m) if shown => num(m),
        _ => Value::Null,
    };
    let pv = get(item, "provenance").and_then(Value::as_str).filter(|s| super::law::provenance_ok(s));
    let mk = match pv {
        Some(_) if get(item, "marked") == Some(&Value::Bool(true)) || is_num(get(item, "quality"), MASTERWORK) => {
            dfo_items::naming::maker_mark(get(item, "maker").unwrap_or(&Value::Null)).map_or(Value::Null, Value::String)
        }
        _ => Value::Null,
    };
    let pos = |k: &str| safe_int(get(item, k)).filter(|x| *x > 0.0).map_or(Value::Null, num);
    let t = get(item, "templateIndex").cloned().unwrap_or(Value::Null);
    decor_item_of(Some(&json!({
        "t": t, "g": g, "m": pos("material"), "v": pos("variant"), "a": a, "p": p,
        "pv": pv.map_or(Value::Null, Value::from), "mk": mk,
    })))
}
