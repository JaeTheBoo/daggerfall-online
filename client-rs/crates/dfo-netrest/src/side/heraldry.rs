//! `src/net/heraldryIndex.js`: each guild the client has been told of, by its tag, with its heraldry - and the
//! heraldry law it reads (`src/net/heraldryLaw.js` `heraldryOf`; dfo-society holds the same law, which this crate
//! does not depend on).

use serde_json::{Map, Value};

use crate::peer::util::get;

/// src/net/heraldryLaw.js `HERALDRY_COLOURS`' keys.
pub const HERALDRY_COLOURS: [&str; 16] = [
    "azure", "crimson", "gold", "argent", "sable", "vert", "purpure", "tenne", "sanguine", "celeste", "murrey",
    "ochre", "teal", "rose", "ash", "umber",
];
/// src/net/heraldryLaw.js `HERALDRY_UNHELD`: the colour of no guild.
pub const HERALDRY_UNHELD: &str = "ash";
/// src/net/heraldryLaw.js `HERALDRY_DEVICES`.
pub const HERALDRY_DEVICES: [&str; 40] = [
    "wolf", "bear", "boar", "stag", "lion", "eagle", "raven", "dragon", "serpent", "fish", "tower", "gate", "crown",
    "sword", "axe", "hammer", "bow", "shield", "sun", "moon", "star", "eye", "rose", "tree", "skull", "key", "anchor",
    "ship", "horse", "spider", "hand", "flame", "scales", "book", "chalice", "dagger", "owl", "bat", "swords", "anvil",
];
/// src/net/heraldryLaw.js `HERALDRY_DIVISIONS`.
pub const HERALDRY_DIVISIONS: [&str; 8] =
    ["plain", "pale", "fess", "bend", "bend-sinister", "quarterly", "chevron", "saltire"];

fn colour(v: Option<&Value>) -> Option<&str> {
    v.and_then(Value::as_str).filter(|k| HERALDRY_COLOURS.contains(k))
}

/// src/net/heraldryLaw.js `heraldryOf`: a heraldry made whole and legal, or None.
pub fn heraldry_of(raw: Option<&Value>) -> Option<Value> {
    let o = raw?.as_object()?;
    let field = colour(o.get("field"))?;
    let border = colour(o.get("border"))?;
    let device = o.get("device").and_then(Value::as_str).filter(|d| HERALDRY_DEVICES.contains(d))?;
    if field == HERALDRY_UNHELD || field == border {
        return None;
    }
    // a destructuring default: only an absent key reads 'plain'
    let division = match o.get("division") {
        None => "plain",
        Some(v) => v.as_str().filter(|d| HERALDRY_DIVISIONS.contains(d))?,
    };
    let field2 = o.get("field2").filter(|v| !v.is_null());
    let charge = o.get("charge").filter(|v| !v.is_null());
    let parted = division != "plain";
    let field2 = if parted {
        let f2 = colour(field2).filter(|f| *f != HERALDRY_UNHELD && *f != field)?;
        if f2 == border {
            return None;
        }
        Some(f2)
    } else if field2.is_some() {
        return None;
    } else {
        None
    };
    let charge = match charge {
        Some(c) => Some(colour(Some(c)).filter(|c| *c != field)?),
        None => None,
    };
    let ink = charge.unwrap_or(border);
    if ink == field || (parted && Some(ink) == field2) {
        return None;
    }
    let mut out = Map::new();
    out.insert("field".into(), field.into());
    out.insert("border".into(), border.into());
    out.insert("device".into(), device.into());
    if let Some(f2) = field2 {
        out.insert("division".into(), division.into());
        out.insert("field2".into(), f2.into());
    }
    if let Some(c) = charge.filter(|c| *c != border) {
        out.insert("charge".into(), c.into());
    }
    Some(Value::Object(out))
}

/// One guild of the index: its name as the source said it, and its heraldry.
#[derive(Clone, Debug, PartialEq)]
pub struct Herald {
    /// The guild's name, or None.
    pub name: Option<String>,
    /// Its heraldry (heraldryOf's).
    pub heraldry: Value,
}

/// src/net/heraldryIndex.js `heraldryIndex`: each guild by its tag, the first word on a tag kept - a guild, the seats' list,
/// a seat (its holder's guild, its battle's guild and against), a seat's standings. In the order first told.
pub fn heraldry_index(sources: &[Value]) -> Vec<(String, Herald)> {
    let mut out: Vec<(String, Herald)> = Vec::new();
    let mut put = |g: Option<&Value>| {
        let Some(h) = heraldry_of(get(g, "heraldry")) else { return };
        let Some(tag) = get(g, "tag").and_then(Value::as_str).filter(|t| !t.is_empty()) else { return };
        if out.iter().any(|(t, _)| t == tag) {
            return;
        }
        let name = get(g, "name").and_then(Value::as_str).map(str::to_string);
        out.push((tag.to_string(), Herald { name, heraldry: h }));
    };
    for src in sources {
        if !(src.is_object() || src.is_array()) {
            continue;
        }
        let seat = |s: Option<&Value>, put: &mut dyn FnMut(Option<&Value>)| {
            put(get(get(s, "holder"), "guild"));
            put(get(get(s, "battle"), "guild"));
            put(get(get(s, "battle"), "against"));
        };
        put(Some(src));
        seat(Some(src), &mut put);
        for s in get(Some(src), "seats").and_then(Value::as_array).into_iter().flatten() {
            seat(Some(s), &mut put);
        }
        for r in get(Some(src), "standings").and_then(Value::as_array).into_iter().flatten() {
            put(get(Some(r), "guild"));
        }
    }
    out
}

/// src/net/heraldryIndex.js `armsNamed`: the heraldry the index holds for `tag` - with `name` given, only where the guild
/// holding the tag bears that name too.
pub fn arms_named<'a>(index: &'a [(String, Herald)], tag: &str, name: Option<Option<&str>>) -> Option<&'a Value> {
    let (_, e) = index.iter().find(|(t, _)| t == tag)?;
    match name {
        None => Some(&e.heraldry),
        Some(n) => (e.name.as_deref() == n).then_some(&e.heraldry),
    }
}
