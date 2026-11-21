//! A ship's flag (src/systems/naval/shipFlag.js): its shape, its field (divided or not), its border and its device,
//! through the door every reader takes it by; the guild's arms flown in its shape; its texture key, its seven-number
//! code on the boats' word, and the cloth's size by hull. The heraldry's lists and its door are
//! src/net/heraldryLaw.js's, carried here as the flag reads them.

/// src/net/heraldryLaw.js HERALDRY_COLOURS' keys, in the record's order.
pub const HERALDRY_COLOURS: [&str; 16] = [
    "azure", "crimson", "gold", "argent", "sable", "vert", "purpure", "tenne", "sanguine", "celeste", "murrey",
    "ochre", "teal", "rose", "ash", "umber",
];
/// src/net/heraldryLaw.js HERALDRY_UNHELD: a guild's border only, never its field.
pub const HERALDRY_UNHELD: &str = "ash";
/// src/net/heraldryLaw.js HERALDRY_DEVICES, in the record's order.
pub const HERALDRY_DEVICES: [&str; 40] = [
    "wolf", "bear", "boar", "stag", "lion", "eagle", "raven", "dragon", "serpent", "fish", "tower", "gate", "crown",
    "sword", "axe", "hammer", "bow", "shield", "sun", "moon", "star", "eye", "rose", "tree", "skull", "key", "anchor",
    "ship", "horse", "spider", "hand", "flame", "scales", "book", "chalice", "dagger", "owl", "bat", "swords", "anvil",
];
/// src/net/heraldryLaw.js HERALDRY_DIVISIONS.
pub const HERALDRY_DIVISIONS: [&str; 8] =
    ["plain", "pale", "fess", "bend", "bend-sinister", "quarterly", "chevron", "saltire"];

/// The flag's shapes, in their wire order.
pub const FLAG_SHAPES: [&str; 4] = ["flag", "swallowtail", "pennant", "burgee"];

fn is_colour(k: Option<&str>) -> bool {
    k.is_some_and(|k| HERALDRY_COLOURS.contains(&k))
}

/// A guild's arms (src/net/heraldryLaw.js heraldryOf's projection).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arms {
    pub field: String,
    pub border: String,
    pub device: String,
    pub division: Option<String>,
    pub field2: Option<String>,
    pub charge: Option<String>,
}

/// heraldryOf over arms as given: None for anything that is no heraldry.
pub fn heraldry_of(raw: &Arms) -> Option<Arms> {
    let (field, border, device) = (raw.field.as_str(), raw.border.as_str(), raw.device.as_str());
    if !is_colour(Some(field)) || !is_colour(Some(border)) || !HERALDRY_DEVICES.contains(&device) {
        return None;
    }
    if field == HERALDRY_UNHELD || field == border {
        return None;
    }
    let division = raw.division.as_deref().unwrap_or("plain");
    if !HERALDRY_DIVISIONS.contains(&division) {
        return None;
    }
    let parted = division != "plain";
    let field2 = raw.field2.as_deref();
    if parted {
        if !is_colour(field2) || field2 == Some(HERALDRY_UNHELD) || field2 == Some(field) {
            return None;
        }
    } else if field2.is_some() {
        return None;
    }
    if parted && field2 == Some(border) {
        return None;
    }
    let charge = raw.charge.as_deref();
    if charge.is_some() && (!is_colour(charge) || charge == Some(field)) {
        return None;
    }
    let ink = charge.unwrap_or(border);
    if ink == field || (parted && Some(ink) == field2) {
        return None;
    }
    Some(Arms {
        field: field.into(),
        border: border.into(),
        device: device.into(),
        division: parted.then(|| division.into()),
        field2: if parted { field2.map(Into::into) } else { None },
        charge: charge.filter(|c| *c != border).map(Into::into),
    })
}

/// heraldryInk: the device's colour, its charge else the border's.
pub fn heraldry_ink(h: &Arms) -> String {
    h.charge.clone().unwrap_or_else(|| h.border.clone())
}

/// A flag as a designer or the word gives it (every field optional, as the JS's raw object).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawFlag {
    pub shape: Option<String>,
    pub field: Option<String>,
    pub division: Option<String>,
    pub field2: Option<String>,
    pub border: Option<String>,
    pub device: Option<String>,
    pub charge: Option<String>,
    pub guild: Option<bool>,
}

/// A flag through its door.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flag {
    pub shape: String,
    pub field: String,
    pub division: String,
    pub field2: Option<String>,
    pub border: Option<String>,
    pub device: Option<String>,
    pub charge: Option<String>,
    pub guild: bool,
}

impl Flag {
    fn raw(&self) -> RawFlag {
        RawFlag {
            shape: Some(self.shape.clone()),
            field: Some(self.field.clone()),
            division: Some(self.division.clone()),
            field2: self.field2.clone(),
            border: self.border.clone(),
            device: self.device.clone(),
            charge: self.charge.clone(),
            guild: Some(self.guild),
        }
    }
}

/// FLAG_DEFAULT: Azure bordered Gold, a Gold anchor.
pub fn flag_default() -> Flag {
    Flag {
        shape: "flag".into(),
        field: "azure".into(),
        division: "plain".into(),
        field2: None,
        border: Some("gold".into()),
        device: Some("anchor".into()),
        charge: Some("gold".into()),
        guild: false,
    }
}

/// shipFlagOf: a flag through its door, or None for anything that is no flag.
pub fn ship_flag_of(r: &RawFlag) -> Option<Flag> {
    let shape = r.shape.as_deref().unwrap_or("flag");
    let field = r.field.as_deref();
    if !FLAG_SHAPES.contains(&shape) || !is_colour(field) {
        return None;
    }
    let field = field?;
    let division = r.division.as_deref().unwrap_or("plain");
    if !HERALDRY_DIVISIONS.contains(&division) {
        return None;
    }
    let parted = division != "plain";
    let field2 = r.field2.as_deref();
    if parted {
        if !is_colour(field2) || field2 == Some(field) {
            return None;
        }
    } else if field2.is_some() {
        return None;
    }
    let border = r.border.as_deref();
    if border.is_some() && (!is_colour(border) || border == Some(field)) {
        return None;
    }
    let device = r.device.as_deref();
    if device.is_some_and(|d| !HERALDRY_DEVICES.contains(&d)) {
        return None;
    }
    let mut charge = if device.is_some() { r.charge.as_deref() } else { None };
    if device.is_none() && r.charge.is_some() {
        return None;
    }
    if device.is_some() && charge.is_none() {
        charge = [border, Some("argent"), Some("sable"), Some("gold")]
            .into_iter()
            .flatten()
            .find(|c| Some(*c) != Some(field) && Some(*c) != field2);
    }
    if charge.is_some() && (!is_colour(charge) || charge == Some(field) || (parted && charge == field2)) {
        return None;
    }
    Some(Flag {
        shape: shape.into(),
        field: field.into(),
        division: division.into(),
        field2: if parted { field2.map(Into::into) } else { None },
        border: border.map(Into::into),
        device: device.map(Into::into),
        charge: charge.map(Into::into),
        guild: r.guild.unwrap_or(false),
    })
}

/// fitFlag: a designer's draft over FLAG_DEFAULT, every clash put right in the order a captain chooses. Always a
/// flag. `raw`'s unset fields take the default's.
pub fn fit_flag(raw: &RawFlag) -> Flag {
    let d = flag_default();
    let pick = |v: &Option<String>, dv: Option<String>| v.clone().or(dv);
    let shape = pick(&raw.shape, Some(d.shape.clone())).filter(|s| FLAG_SHAPES.contains(&s.as_str()));
    let shape = shape.unwrap_or_else(|| "flag".into());
    let field = pick(&raw.field, Some(d.field.clone())).filter(|f| is_colour(Some(f))).unwrap_or(d.field.clone());
    let division = pick(&raw.division, Some(d.division.clone()))
        .filter(|x| HERALDRY_DIVISIONS.contains(&x.as_str()))
        .unwrap_or_else(|| "plain".into());
    let raw_field2 = raw.field2.clone();
    let field2 = if division == "plain" {
        None
    } else if is_colour(raw_field2.as_deref()) && raw_field2.as_deref() != Some(&field) {
        raw_field2
    } else {
        ["argent", "sable", "gold", "azure"].into_iter().find(|c| *c != field).map(Into::into)
    };
    let border = pick(&raw.border, d.border.clone()).filter(|b| is_colour(Some(b)) && *b != field);
    let device = pick(&raw.device, d.device.clone()).filter(|x| HERALDRY_DEVICES.contains(&x.as_str()));
    let ok = |c: Option<&str>| is_colour(c) && c != Some(field.as_str()) && c != field2.as_deref();
    let charge = if device.is_some() {
        let want = pick(&raw.charge, d.charge.clone());
        if ok(want.as_deref()) {
            want
        } else {
            [border.as_deref(), Some("argent"), Some("sable"), Some("gold")]
                .into_iter()
                .find(|c| ok(*c))
                .flatten()
                .map(Into::into)
        }
    } else {
        None
    };
    ship_flag_of(&RawFlag {
        shape: Some(shape),
        field: Some(field),
        division: Some(division),
        field2,
        border,
        device,
        charge,
        guild: Some(raw.guild == Some(true)),
    })
    .expect("fitFlag always makes a flag")
}

/// flownFlag: the flag, or while it is the guild's and the guild has arms, those arms in the flag's shape.
pub fn flown_flag(flag: &RawFlag, arms: Option<&Arms>) -> Option<Flag> {
    let f = ship_flag_of(flag)?;
    let h = if f.guild { arms.and_then(heraldry_of) } else { None };
    let Some(h) = h else { return Some(f) };
    Some(Flag {
        shape: f.shape,
        field: h.field.clone(),
        division: h.division.clone().unwrap_or_else(|| "plain".into()),
        field2: h.field2.clone(),
        border: Some(h.border.clone()),
        device: Some(h.device.clone()),
        charge: Some(heraldry_ink(&h)),
        guild: true,
    })
}

/// flagKey: a flag's one spelling, its texture's key; empty for none.
pub fn flag_key(flag: &RawFlag) -> String {
    let Some(f) = ship_flag_of(flag) else { return String::new() };
    let o = |v: &Option<String>| v.clone().unwrap_or_default();
    [f.shape.clone(), f.field.clone(), f.division.clone(), o(&f.field2), o(&f.border), o(&f.device), o(&f.charge)]
        .join("|")
}

fn at(list: &[&str], v: Option<&str>) -> i32 {
    v.map_or(-1, |v| list.iter().position(|x| *x == v).map_or(-1, |i| i as i32))
}

/// flagCode: a flag as seven whole numbers (its lists' places, -1 for none), or None for no flag (the word's 0).
pub fn flag_code(flag: &RawFlag) -> Option<[i32; 7]> {
    let f = ship_flag_of(flag)?;
    Some([
        at(&FLAG_SHAPES, Some(&f.shape)),
        at(&HERALDRY_COLOURS, Some(&f.field)),
        at(&HERALDRY_DIVISIONS, Some(&f.division)),
        at(&HERALDRY_COLOURS, f.field2.as_deref()),
        at(&HERALDRY_COLOURS, f.border.as_deref()),
        at(&HERALDRY_DEVICES, f.device.as_deref()),
        at(&HERALDRY_COLOURS, f.charge.as_deref()),
    ])
}

/// flagOfCode: a flag read back from its seven numbers, through the door; None for anything that is no flag's code.
pub fn flag_of_code(code: &[i64]) -> Option<Flag> {
    if code.len() != 7 || !code.iter().all(|n| (-1..64).contains(n)) {
        return None;
    }
    // Some(None) is "none" (-1), None is a place past the list
    let pick = |list: &[&str], i: i64| -> Option<Option<String>> {
        if i == -1 {
            Some(None)
        } else {
            list.get(i as usize).map(|s| Some(s.to_string()))
        }
    };
    let shape = pick(&FLAG_SHAPES, code[0])?;
    let field = pick(&HERALDRY_COLOURS, code[1])?;
    let division = pick(&HERALDRY_DIVISIONS, code[2])?;
    let field2 = pick(&HERALDRY_COLOURS, code[3])?;
    let border = pick(&HERALDRY_COLOURS, code[4])?;
    let device = pick(&HERALDRY_DEVICES, code[5])?;
    let charge = pick(&HERALDRY_COLOURS, code[6])?;
    if shape.is_none() || field.is_none() || division.is_none() || device.is_none() != charge.is_none() {
        return None;
    }
    ship_flag_of(&RawFlag { shape, field, division, field2, border, device, charge, guild: None })
}

impl From<&Flag> for RawFlag {
    fn from(f: &Flag) -> RawFlag {
        f.raw()
    }
}

/// FLAG_SIZES by hull: the cloth's `[fly, hoist]` in metres; the Rowboat (hull 0) flies none.
pub const FLAG_SIZES: [Option<[f64; 2]>; 5] =
    [None, Some([1.2, 0.8]), Some([2.4, 1.6]), Some([2.7, 1.8]), Some([3.0, 2.0])];

/// flagSizeOf: a hull's flag cloth, or None where she flies none.
pub fn flag_size_of(hull: usize) -> Option<[f64; 2]> {
    FLAG_SIZES.get(hull).copied().flatten()
}
