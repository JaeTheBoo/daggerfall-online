//! A ship's own marks as her word carries them: her name (`src/systems/fleet.js` shipNameVerdict), her flag
//! (`src/systems/naval/shipFlag.js`), her paint and sailcloth (`src/systems/naval/shipLivery.js`, `src/systems/naval/sailCloth.js`), her deck's fittings
//! (`src/systems/naval/deckFittings.js`) and her figurehead (`src/systems/naval/figurehead.js`). Each goes through its own door, as the JS's does: a mark
//! the door refuses is none, never a reason to drop the word it rides.

use serde::Serialize;
use serde_json::{Map, Value};

use crate::js::{num, round};

/// `src/systems/fleet.js` SHIP_NAME_MAX: the longest name a ship keeps.
pub const SHIP_NAME_MAX: usize = 24;

/// Her name through the ledger's law (`shipNameVerdict`): printable ASCII, runs of space made one, trimmed, cut to
/// SHIP_NAME_MAX, then held to the name filter. `Some("")` for no name, `None` for a name the law refuses.
pub fn ship_name_verdict(raw: &str) -> Option<String> {
    // `for (const ch of s)` walks code points: an astral one's first unit is a surrogate, never printable
    let printable: String = raw.chars().filter(|c| (' '..='~').contains(c)).collect();
    // only the space is left of the whitespace `\s+` matches
    let mut s = printable.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ");
    s.truncate(SHIP_NAME_MAX);
    let s = s.trim().to_string();
    if s.is_empty() {
        return Some(s);
    }
    if !matches!(dfo_items::namefilter::check_name(&s), dfo_items::namefilter::NameVerdict::Ok) {
        return None;
    }
    dfo_items::namefilter::text_caught(&s).is_none().then_some(s)
}

/// `src/net/heraldryLaw.js` HERALDRY_COLOURS' keys.
pub const COLOURS: [&str; 16] = [
    "azure", "crimson", "gold", "argent", "sable", "vert", "purpure", "tenne", "sanguine", "celeste", "murrey",
    "ochre", "teal", "rose", "ash", "umber",
];
/// `src/net/heraldryLaw.js` HERALDRY_DEVICES.
pub const DEVICES: [&str; 40] = [
    "wolf", "bear", "boar", "stag", "lion", "eagle", "raven", "dragon", "serpent", "fish", "tower", "gate", "crown",
    "sword", "axe", "hammer", "bow", "shield", "sun", "moon", "star", "eye", "rose", "tree", "skull", "key", "anchor",
    "ship", "horse", "spider", "hand", "flame", "scales", "book", "chalice", "dagger", "owl", "bat", "swords", "anvil",
];
/// `src/net/heraldryLaw.js` HERALDRY_DIVISIONS.
pub const DIVISIONS: [&str; 8] = ["plain", "pale", "fess", "bend", "bend-sinister", "quarterly", "chevron", "saltire"];
/// `src/systems/naval/shipFlag.js` FLAG_SHAPES, in their wire order.
pub const FLAG_SHAPES: [&str; 4] = ["flag", "swallowtail", "pennant", "burgee"];

/// A flag through its door (`shipFlagOf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Flag {
    pub shape: &'static str,
    pub field: &'static str,
    pub division: &'static str,
    pub field2: Option<&'static str>,
    pub border: Option<&'static str>,
    pub device: Option<&'static str>,
    pub charge: Option<&'static str>,
    pub guild: bool,
}

fn listed(list: &[&'static str], v: Option<&Value>) -> Option<&'static str> {
    let s = v?.as_str()?;
    list.iter().copied().find(|x| *x == s)
}
/// `x ?? null`: absent and null alike.
fn given(r: &Map<String, Value>, k: &str) -> Option<Value> {
    r.get(k).filter(|v| !v.is_null()).cloned()
}

/// A flag, or `None` for anything that is no flag (`shipFlagOf`).
pub fn ship_flag_of(raw: &Value) -> Option<Flag> {
    let r = raw.as_object()?;
    let colour = |k: &str| listed(&COLOURS, r.get(k));
    let shape = match given(r, "shape") {
        None => "flag",
        Some(v) => listed(&FLAG_SHAPES, Some(&v))?,
    };
    let field = colour("field")?;
    let division = match given(r, "division") {
        None => "plain",
        Some(v) => listed(&DIVISIONS, Some(&v))?,
    };
    let parted = division != "plain";
    let field2 = colour("field2");
    if parted {
        if field2.is_none_or(|c| c == field) {
            return None;
        }
    } else if given(r, "field2").is_some() {
        return None;
    }
    let border = match given(r, "border") {
        None => None,
        Some(v) => Some(listed(&COLOURS, Some(&v)).filter(|&c| c != field)?),
    };
    let device = match given(r, "device") {
        None => None,
        Some(v) => Some(listed(&DEVICES, Some(&v))?),
    };
    let mut charge = if device.is_some() { given(r, "charge") } else { None };
    if device.is_none() && given(r, "charge").is_some() {
        return None;
    }
    if device.is_some() && charge.is_none() {
        // `[border, ...].find(c => c && c !== field && c !== r.field2)`: a non-colour field2 never equals a colour
        let raw2 = r.get("field2");
        charge = [border, Some("argent"), Some("sable"), Some("gold")]
            .into_iter()
            .flatten()
            .find(|&c| c != field && raw2.and_then(Value::as_str) != Some(c))
            .map(Value::from);
    }
    let charge = match charge {
        None => None,
        Some(v) => {
            let c = listed(&COLOURS, Some(&v))?;
            if c == field || (parted && Some(c) == field2) {
                return None;
            }
            Some(c)
        }
    };
    let guild = match given(r, "guild") {
        None => false,
        Some(Value::Bool(b)) => b,
        Some(_) => return None,
    };
    Some(Flag { shape, field, division, field2: if parted { field2 } else { None }, border, device, charge, guild })
}

fn place(list: &[&str], v: Option<&str>) -> i64 {
    v.and_then(|v| list.iter().position(|x| *x == v)).map_or(-1, |i| i as i64)
}

/// A flag as the word's seven numbers, or 0 for no flag (`flagCode`).
pub fn flag_code(raw: &Value) -> Value {
    let Some(f) = ship_flag_of(raw) else { return Value::from(0) };
    Value::from(vec![
        place(&FLAG_SHAPES, Some(f.shape)),
        place(&COLOURS, Some(f.field)),
        place(&DIVISIONS, Some(f.division)),
        place(&COLOURS, f.field2),
        place(&COLOURS, f.border),
        place(&DEVICES, f.device),
        place(&COLOURS, f.charge),
    ])
}

/// A flag read back from the word, or `None` (`flagOfCode`).
pub fn flag_of_code(code: &Value) -> Option<Flag> {
    let c = code.as_array()?;
    if c.len() != 7 {
        return None;
    }
    let n: Vec<f64> =
        c.iter().map(|v| v.as_f64().filter(|&x| crate::js::int_in(x, -1.0, 63.0))).collect::<Option<_>>()?;
    // `-1` none; a place past the list's end is no flag's
    let pick = |list: &[&'static str], i: f64| -> Option<Option<&'static str>> {
        if i == -1.0 {
            Some(None)
        } else {
            list.get(i as usize).map(|s| Some(*s))
        }
    };
    let shape = pick(&FLAG_SHAPES, n[0])??;
    let field = pick(&COLOURS, n[1])??;
    let division = pick(&DIVISIONS, n[2])??;
    let field2 = pick(&COLOURS, n[3])?;
    let border = pick(&COLOURS, n[4])?;
    let device = pick(&DEVICES, n[5])?;
    let charge = pick(&COLOURS, n[6])?;
    if device.is_some() != charge.is_some() {
        return None;
    }
    let mut r = Map::new();
    r.insert("shape".into(), shape.into());
    r.insert("field".into(), field.into());
    r.insert("division".into(), division.into());
    r.insert("field2".into(), field2.map_or(Value::Null, Value::from));
    r.insert("border".into(), border.map_or(Value::Null, Value::from));
    r.insert("device".into(), device.map_or(Value::Null, Value::from));
    r.insert("charge".into(), charge.map_or(Value::Null, Value::from));
    ship_flag_of(&Value::Object(r))
}

/// `src/systems/naval/shipLivery.js` PAINT_MAX: the paints' last index (0 is none, as built).
pub const PAINT_MAX: f64 = 14.0;
/// `src/systems/naval/sailCloth.js` SAIL_PATTERNS, in their wire order.
pub const SAIL_PATTERNS: [&str; 8] =
    ["plain", "stripes", "bands", "quartered", "chevron", "cross", "border", "saltire"];
/// `src/systems/naval/sailCloth.js` SAIL_SECOND_MAX.
pub const SAIL_SECOND_MAX: f64 = 14.0;

/// A sailcloth through its door (`sailClothOf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Cloth {
    pub pattern: &'static str,
    pub second: i64,
    pub arms: bool,
}

/// A sailcloth, or `None`: no cloth, a plain one without the arms, or one the door refuses (`sailClothOf`).
pub fn sail_cloth_of(raw: &Value) -> Option<Cloth> {
    let r = raw.as_object()?;
    let pattern = match given(r, "pattern") {
        None => "plain",
        Some(v) => listed(&SAIL_PATTERNS, Some(&v))?,
    };
    let second = match given(r, "second") {
        None => 0.0,
        Some(v) => v.as_f64().filter(|&x| crate::js::int_in(x, 0.0, SAIL_SECOND_MAX))?,
    };
    let arms = r.get("arms") == Some(&Value::Bool(true));
    if pattern == "plain" && !arms {
        return None;
    }
    Some(Cloth { pattern, second: if pattern == "plain" { 0 } else { second as i64 }, arms })
}

fn cloth_code(c: Option<Cloth>) -> i64 {
    c.map_or(0, |c| place(&SAIL_PATTERNS, Some(c.pattern)) | (c.second << 3) | if c.arms { 128 } else { 0 })
}

fn cloth_of_code(code: i64) -> Option<Cloth> {
    if !(1..256).contains(&code) {
        return None;
    }
    let mut r = Map::new();
    r.insert("pattern".into(), SAIL_PATTERNS[(code & 7) as usize].into());
    r.insert("second".into(), ((code >> 3) & 15).into());
    r.insert("arms".into(), (code & 128 != 0).into());
    sail_cloth_of(&Value::Object(r))
}

/// A livery through its door (`liveryOf`): each part a paint's index, 0 none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Livery {
    pub strake: i64,
    pub accent: i64,
    pub sail: i64,
    pub stain: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloth: Option<Cloth>,
}

/// The parts a hull takes (`liveryPartsOf`).
pub fn livery_parts_of(hull: i64) -> &'static [&'static str] {
    match hull {
        1 | 2 | 4 => &["strake", "accent", "sail"],
        3 => &["stain", "sail"],
        0 => &["stain"],
        _ => &[],
    }
}

/// A livery, or `None`: none chosen, or a part that is no paint (`liveryOf`). With `hull`, the parts it does not take
/// are none, and a cloth only rides a hull whose sail takes one.
pub fn livery_of(raw: &Value, hull: Option<i64>) -> Option<Livery> {
    let r = raw.as_object()?;
    let mut parts = [0i64; 4];
    for (i, p) in ["strake", "accent", "sail", "stain"].iter().enumerate() {
        let Some(v) = given(r, p) else { continue };
        parts[i] = v.as_f64().filter(|&x| crate::js::int_in(x, 0.0, PAINT_MAX))? as i64;
    }
    let cloth = given(r, "cloth").and_then(|c| sail_cloth_of(&c));
    let sails = hull.is_none_or(|h| matches!(h, 1 | 2 | 4));
    if let Some(h) = hull {
        let takes = livery_parts_of(h);
        for (i, p) in ["strake", "accent", "sail", "stain"].iter().enumerate() {
            if !takes.contains(p) {
                parts[i] = 0;
            }
        }
    }
    let cloth = cloth.filter(|_| sails);
    let [strake, accent, sail, stain] = parts;
    (parts.iter().any(|&p| p != 0) || cloth.is_some()).then_some(Livery { strake, accent, sail, stain, cloth })
}

/// A livery as the word's one number, 0 as built (`liveryCode`).
pub fn livery_code(raw: &Value) -> i64 {
    livery_of(raw, None)
        .map_or(0, |v| v.strake | (v.accent << 4) | (v.sail << 8) | ((v.stain << 12) + cloth_code(v.cloth) * 0x10000))
}

/// The word's number as a livery, or `None` (`liveryOfCode`).
pub fn livery_of_code(n: &Value) -> Option<Livery> {
    let n = n.as_f64().filter(|&x| crate::js::int_in(x, 1.0, ((1 << 24) - 1) as f64))? as i64;
    let cloth = cloth_of_code(n >> 16);
    if n >> 16 != 0 && cloth.is_none() {
        return None;
    }
    livery_of_parts(n & 15, (n >> 4) & 15, (n >> 8) & 15, (n >> 12) & 15, cloth)
}

fn livery_of_parts(strake: i64, accent: i64, sail: i64, stain: i64, cloth: Option<Cloth>) -> Option<Livery> {
    let mut r = Map::new();
    for (k, v) in [("strake", strake), ("accent", accent), ("sail", sail), ("stain", stain)] {
        r.insert(k.into(), v.into());
    }
    if let Some(c) = cloth {
        r.insert("cloth".into(), serde_json::to_value(c).unwrap_or(Value::Null));
    }
    livery_of(&Value::Object(r), None)
}

/// `src/systems/naval/deckFittings.js` DECK_FITTINGS' models, in the word's order: twenty crates, then three chests.
pub const DECK_FITTINGS: [i64; 23] = [
    41815, 41816, 41817, 41818, 41819, 41820, 41821, 41822, 41823, 41824, 41825, 41826, 41827, 41828, 41829, 41830,
    41831, 41832, 41833, 41834, 41811, 41812, 41813,
];
/// The most fittings a ship carries, the least room between two (m), the farthest from her middle (m), a turn's steps.
pub const DECK_FITTINGS_MAX: usize = 24;
pub const FITTING_GAP: f64 = 0.6;
pub const FITTING_REACH: f64 = 40.0;
pub const YAW_STEPS: f64 = 16.0;

/// One fitting on her deck: its model, its place to the decimetre, its turn in sixteenths.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Fitting {
    pub m: i64,
    #[serde(serialize_with = "js_num")]
    pub x: f64,
    #[serde(serialize_with = "js_num")]
    pub z: f64,
    #[serde(serialize_with = "js_num")]
    pub yaw: f64,
}

fn js_num<S: serde::Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
    num(*v).serialize(s)
}

fn model_place(m: &Value) -> Option<usize> {
    let m = m.as_f64()?;
    DECK_FITTINGS.iter().position(|&x| x as f64 == m)
}

/// Her fittings through the door (`fittingsOf`).
pub fn fittings_of(raw: &Value) -> Vec<Fitting> {
    let mut out: Vec<Fitting> = vec![];
    let Some(list) = raw.as_array() else { return out };
    let dm = |v: f64| round(v * 10.0) / 10.0;
    for f in list {
        if out.len() >= DECK_FITTINGS_MAX {
            break;
        }
        let Some(o) = f.as_object() else { continue };
        let Some(i) = o.get("m").and_then(model_place) else { continue };
        let (Some(x), Some(z)) = (o.get("x").and_then(Value::as_f64), o.get("z").and_then(Value::as_f64)) else {
            continue;
        };
        let (x, z) = (dm(x), dm(z));
        if dfo_motor::jsmath::hypot2(x, z) > FITTING_REACH {
            continue;
        }
        if out.iter().any(|q| dfo_motor::jsmath::hypot2(q.x - x, q.z - z) < FITTING_GAP) {
            continue;
        }
        let yaw = match o.get("yaw").and_then(Value::as_f64) {
            Some(y) if y.is_finite() && y.trunc() == y => ((y % YAW_STEPS) + YAW_STEPS) % YAW_STEPS,
            _ => 0.0,
        };
        out.push(Fitting { m: DECK_FITTINGS[i], x, z, yaw });
    }
    out
}

/// Her fittings as the word's numbers, four each (`fittingsCode`).
pub fn fittings_code(raw: &Value) -> Vec<Value> {
    let mut out = vec![];
    for f in fittings_of(raw) {
        let i = DECK_FITTINGS.iter().position(|&m| m == f.m).unwrap_or(0);
        out.extend([Value::from(i), num(round(f.x * 10.0)), num(round(f.z * 10.0)), num(f.yaw)]);
    }
    out
}

/// The word's numbers as her fittings, none for numbers that are not four a fitting (`fittingsOfCode`).
pub fn fittings_of_code(code: &Value) -> Vec<Fitting> {
    let Some(c) = code.as_array() else { return vec![] };
    let n: Option<Vec<f64>> = c.iter().map(|v| v.as_f64().filter(|x| x.is_finite() && x.trunc() == *x)).collect();
    let Some(n) = n.filter(|n| n.len() % 4 == 0 && n.len() <= DECK_FITTINGS_MAX * 4) else { return vec![] };
    let raw: Vec<Value> = n
        .chunks(4)
        .map(|w| {
            let m = (w[0] >= 0.0).then(|| DECK_FITTINGS.get(w[0] as usize)).flatten();
            let mut o = Map::new();
            if let Some(&m) = m {
                o.insert("m".into(), m.into());
            }
            o.insert("x".into(), num(w[1] / 10.0));
            o.insert("z".into(), num(w[2] / 10.0));
            o.insert("yaw".into(), num(w[3]));
            Value::Object(o)
        })
        .collect();
    fittings_of(&Value::Array(raw))
}

/// `src/systems/naval/figurehead.js` FIGUREHEAD_MAX: the carvings' last number (0 none).
pub const FIGUREHEAD_MAX: f64 = 8.0;

/// The word's number as a carving: one the door refuses is none (`figureheadOfCode`).
pub fn figurehead_of_code(n: Option<&Value>) -> i64 {
    match n {
        None | Some(Value::Null) => 0,
        Some(v) => v.as_f64().filter(|&x| crate::js::int_in(x, 0.0, FIGUREHEAD_MAX)).map_or(0, |x| x as i64),
    }
}
