//! World of Daggerfall's data shapes and their readers (`src/world/worldOfDaggerfall/wodLocationData.js`): the mod's
//! LocationData.cs shapes, LocationHelper's LoadLocationInstance, LoadLocationPrefab and ValidateValue, over a strict
//! reader of the element-and-text XML subset the mod's files use. .NET's TryParse zeroes its `out` on failure, and a
//! C# float is parsed through a double then narrowed; both are kept, as the shipped data relies on them.

/// A location instance (LocationData.cs:50-62).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocationInstance {
    pub location_id: i32,
    pub name: String,
    pub kind: i32,
    pub prefab: String,
    pub world_x: i32,
    pub world_y: i32,
    pub terrain_x: i32,
    pub terrain_y: i32,
}

impl Default for LocationInstance {
    fn default() -> Self {
        LocationInstance {
            location_id: 0,
            name: "DF_Rocks".into(),
            kind: 0,
            prefab: String::new(),
            world_x: 0,
            world_y: 0,
            terrain_x: 0,
            terrain_y: 0,
        }
    }
}

/// A Unity vector (x, y, z) as C# floats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
/// A Unity quaternion (x, y, z, w), left-handed frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

/// One prefab object (LocationData.cs:20-32): a mesh (type 0) or a flat (type 1).
#[derive(Clone, Debug, PartialEq)]
pub struct LocationObject {
    pub kind: i32,
    pub name: String,
    pub object_id: i32,
    pub pos: Vec3,
    pub rot: Quat,
    pub scale: Vec3,
}

impl Default for LocationObject {
    fn default() -> Self {
        LocationObject {
            kind: 0,
            name: String::new(),
            object_id: 0,
            pos: Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            rot: Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            scale: Vec3 { x: 1.0, y: 1.0, z: 1.0 },
        }
    }
}

/// A prefab (LocationData.cs:9-13).
#[derive(Clone, Debug, PartialEq)]
pub struct LocationPrefab {
    pub height: i32,
    pub width: i32,
    pub obj: Vec<LocationObject>,
}

impl Default for LocationPrefab {
    fn default() -> Self {
        LocationPrefab { height: 8, width: 8, obj: Vec::new() }
    }
}

/// NumberStyles' leading and trailing white: U+0009-U+000D and U+0020.
fn ws(c: u8) -> bool {
    matches!(c, b'\t' | b'\n' | 0x0b | 0x0c | b'\r' | b' ')
}
fn trim_ws(s: &str) -> &str {
    let b = s.as_bytes();
    let (mut i, mut j) = (0, b.len());
    while i < j && ws(b[i]) {
        i += 1;
    }
    while j > i && ws(b[j - 1]) {
        j -= 1;
    }
    &s[i..j]
}

/// int.Parse's grammar: `ws [+-] digits ws`, in Int32's range; None where .NET throws.
fn parse_int32_or_none(s: &str) -> Option<i32> {
    let t = trim_ws(s);
    let (neg, digits) = match t.as_bytes().first() {
        Some(b'+') => (false, &t[1..]),
        Some(b'-') => (true, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty() || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let digits = digits.trim_start_matches('0');
    // the magnitude checked on the digits themselves, so a 30-digit value cannot round into range
    if digits.len() > 10 {
        return None;
    }
    let v: i64 = if digits.is_empty() { 0 } else { digits.parse().ok()? };
    let v = if neg { -v } else { v };
    i32::try_from(v).ok()
}

/// int.TryParse(s, out v): an Int32, or 0 (the `out` is zeroed on failure).
pub fn try_parse_int32(s: &str) -> i32 {
    parse_int32_or_none(s).unwrap_or(0)
}

/// NumberStyles.Float | AllowThousands, en-US: `ws [+-] (d[d,]*(.d*)? | .d+) ([eE][+-]?d+)? ws`.
fn float_shape(t: &str) -> bool {
    let b = t.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    if i < b.len() && b[i].is_ascii_digit() {
        while i < b.len() && (b[i].is_ascii_digit() || b[i] == b',') {
            i += 1;
        }
        if i < b.len() && b[i] == b'.' {
            i += 1;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    } else if i < b.len() && b[i] == b'.' {
        i += 1;
        let from = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == from {
            return false;
        }
    } else {
        return false;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let from = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == from {
            return false;
        }
    }
    i == b.len()
}

/// float.TryParse(s, out v): a C# float (via double, then narrowed), or 0.
pub fn try_parse_single(s: &str) -> f32 {
    let t = trim_ws(s);
    if !float_shape(t) {
        return 0.0;
    }
    let Ok(v) = t.replace(',', "").parse::<f64>() else { return 0.0 };
    if !v.is_finite() {
        return 0.0;
    }
    let f = v as f32;
    // .NET Framework's Single.TryParse fails when the value overflows float
    if f.is_finite() {
        f
    } else {
        0.0
    }
}

/// One element of the subset: its tag, its own raw text, its children (indices into the document order).
#[derive(Clone, Debug, Default)]
pub struct Element {
    pub tag: String,
    pub text: String,
    pub children: Vec<usize>,
}

/// The document's elements in document order (pre-order); the root is element 0.
pub fn parse_xml(xml: &str) -> Result<Vec<Element>, String> {
    let mut elements: Vec<Element> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut root = false;
    let mut i = 0;
    let n = xml.len();
    let fail = |why: String, at: usize| Err(format!("XmlException: {why} at offset {at}"));
    while i < n {
        let lt = xml[i..].find('<').map(|k| k + i);
        let text_end = lt.unwrap_or(n);
        if text_end > i {
            let text = &xml[i..text_end];
            if let Some(&top) = stack.last() {
                elements[top].text.push_str(text);
            } else if text.chars().any(|c| !c.is_whitespace()) {
                return fail("text outside the root element".into(), i);
            }
            i = text_end;
            continue;
        }
        let Some(gt) = xml[i..].find('>').map(|k| k + i) else {
            return fail("unterminated tag".into(), i);
        };
        let body = &xml[i + 1..gt];
        if let Some(close) = body.strip_prefix('/') {
            let tag = close.trim();
            match stack.pop() {
                Some(top) if elements[top].tag == tag => {}
                _ => return fail(format!("mismatched </{tag}>"), i),
            }
        } else {
            let self_closing = body.ends_with('/');
            let tag = if self_closing { &body[..body.len() - 1] } else { body }.trim();
            let ok = tag.bytes().enumerate().all(|(k, c)| {
                c.is_ascii_alphabetic() || c == b'_' || (k > 0 && (c.is_ascii_digit() || c == b'.' || c == b'-'))
            });
            if tag.is_empty() || !ok {
                return fail(format!("unsupported markup <{body}>"), i);
            }
            let at = elements.len();
            elements.push(Element { tag: tag.into(), ..Element::default() });
            if let Some(&top) = stack.last() {
                elements[top].children.push(at);
            } else if root {
                return fail("a second root element".into(), i);
            } else {
                root = true;
            }
            if !self_closing {
                stack.push(at);
            }
        }
        i = gt + 1;
    }
    if let Some(&top) = stack.last() {
        return fail(format!("unclosed <{}>", elements[top].tag), i);
    }
    if !root {
        return fail("no root element".into(), i);
    }
    Ok(elements)
}

/// GetElementsByTagName: every element of that name, in document order.
fn by_tag<'a>(doc: &'a [Element], tag: &str) -> Vec<&'a Element> {
    doc.iter().filter(|e| e.tag == tag).collect()
}

/// `list[i].InnerXml`: an error where .NET's null or the subset's limit throws.
fn inner_xml<'a>(list: &[&'a Element], i: usize) -> Result<&'a str, String> {
    let el = list.get(i).ok_or_else(|| format!("NullReferenceException: GetElementsByTagName(...)[{i}] is null"))?;
    if el.children.is_empty() {
        Ok(&el.text)
    } else {
        Err("InnerXml of a non-leaf element is outside the subset".into())
    }
}

/// LoadLocationInstance over a file's text: None for a file without `<locations>`; an error where the C# throws.
pub fn load_location_instance(xml: &str) -> Result<Option<Vec<LocationInstance>>, String> {
    let doc = parse_xml(xml)?;
    if !doc.iter().any(|e| e.tag == "locations") {
        return Ok(None); // "Wrong file format"
    }
    let inst = by_tag(&doc, "locationInstance");
    let t = |tag| by_tag(&doc, tag);
    let (name, id, kind, prefab) = (t("name"), t("locationID"), t("type"), t("prefab"));
    let (wx, wy, tx, ty) = (t("worldX"), t("worldY"), t("terrainX"), t("terrainY"));
    let mut out = Vec::new();
    for i in 0..inst.len() {
        // an instance with no prefab is skipped, but its index still advances every other list
        if inner_xml(&prefab, i)?.is_empty() {
            continue;
        }
        out.push(LocationInstance {
            name: inner_xml(&name, i)?.into(),
            location_id: try_parse_int32(inner_xml(&id, i)?),
            kind: try_parse_int32(inner_xml(&kind, i)?),
            prefab: inner_xml(&prefab, i)?.into(),
            world_x: try_parse_int32(inner_xml(&wx, i)?),
            world_y: try_parse_int32(inner_xml(&wy, i)?),
            terrain_x: try_parse_int32(inner_xml(&tx, i)?),
            terrain_y: try_parse_int32(inner_xml(&ty, i)?),
        });
    }
    Ok(Some(out))
}

/// LoadLocationPrefab over a file's text: None for a file without `<locationPrefab>`; an error where the C# throws.
pub fn load_location_prefab(xml: &str) -> Result<Option<LocationPrefab>, String> {
    let doc = parse_xml(xml)?;
    if !doc.iter().any(|e| e.tag == "locationPrefab") {
        return Ok(None); // "Wrong file format"
    }
    let t = |tag| by_tag(&doc, tag);
    let mut p = LocationPrefab {
        height: try_parse_int32(inner_xml(&t("height"), 0)?),
        width: try_parse_int32(inner_xml(&t("width"), 0)?),
        obj: Vec::new(),
    };
    let count = t("object").len();
    let tags = [
        "type", "objectID", "name", "posX", "posY", "posZ", "scaleX", "scaleY", "scaleZ", "rotW", "rotX", "rotY",
        "rotZ",
    ];
    let l: Vec<Vec<&Element>> = tags.iter().map(|&g| t(g)).collect();
    let f = |k: usize, i: usize| inner_xml(&l[k], i).map(try_parse_single);
    for i in 0..count {
        p.obj.push(LocationObject {
            kind: try_parse_int32(inner_xml(&l[0], i)?),
            object_id: try_parse_int32(inner_xml(&l[1], i)?),
            name: inner_xml(&l[2], i)?.into(),
            pos: Vec3 { x: f(3, i)?, y: f(4, i)?, z: f(5, i)? },
            scale: Vec3 { x: f(6, i)?, y: f(7, i)?, z: f(8, i)? },
            rot: Quat { w: f(9, i)?, x: f(10, i)?, y: f(11, i)?, z: f(12, i)? },
        });
    }
    Ok(Some(p))
}

/// ValidateValue: a mesh (type 0) needs an Int32 name; a flat (type 1) exactly "ARCHIVE.RECORD", both Int32.
pub fn validate_value(kind: i32, name: &str) -> bool {
    match kind {
        0 => parse_int32_or_none(name).is_some(),
        1 => {
            let arg: Vec<&str> = name.split('.').collect();
            arg.len() == 2 && parse_int32_or_none(arg[0]).is_some() && parse_int32_or_none(arg[1]).is_some()
        }
        _ => false,
    }
}

/// Directory.GetFiles' order on NTFS: an ordinal compare of the uppercased names (the mod's names are ASCII).
pub fn ntfs_compare(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_ascii_uppercase().cmp(&b.to_ascii_uppercase())
}
