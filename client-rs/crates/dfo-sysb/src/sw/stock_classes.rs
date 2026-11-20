//! The stock classes as DFO hands them out: src/systems/stockClasses.js (`STOCK_CLASS_REVISIONS`,
//! `reviseStockCareer`, `revisionSkills`, `isWholeRevision`, `reviseClassDescription`).
//!
//! The revisions are data written from the JS by conformance/sysb/sw_stockcls.mjs (data/stock-classes.json): each
//! class's three primary, three major and six minor skills, and the armour it may not wear as the class file's bits.
//! A career and a description's rows are the JS's objects (serde values): every field the revision does not name is
//! kept.

use std::sync::OnceLock;

use dfo_sheet::skills::{SKILL_COUNT, SKILL_NAMES_EN};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::js::{to_uint32, utf16_len, value_to_string};

/// One class's revision.
#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct Revision(
    /// The class's name.
    pub String,
    /// Primary skills.
    pub Vec<f64>,
    /// Major skills.
    pub Vec<f64>,
    /// Minor skills.
    pub Vec<f64>,
    /// The forbidden armour's bits (src/systems/specialAdvantages.js ARMOR_BITS), None where the file's stand.
    pub Option<u32>,
);

#[derive(Debug, Deserialize)]
struct Data {
    shift: u32,
    revisions: Vec<Revision>,
}

fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        serde_json::from_str(include_str!("../../data/stock-classes.json"))
            .unwrap_or(Data { shift: 6, revisions: Vec::new() })
    })
}

/// `STOCK_CLASS_REVISIONS`, by career index (CLASS00..17.CFG).
pub fn stock_class_revisions() -> &'static [Revision] {
    &data().revisions
}

fn revision(index: f64) -> Option<&'static Revision> {
    (index.fract() == 0.0 && index >= 0.0).then(|| stock_class_revisions().get(index as usize)).flatten()
}

/// `revisionSkills`: the skill ids a revision names, in group order.
pub fn revision_skills(r: &Revision) -> Vec<f64> {
    r.1.iter().chain(&r.2).chain(&r.3).copied().collect()
}

/// `isWholeRevision`: three, three and six real, distinct skills.
pub fn is_whole_revision(r: &Revision) -> bool {
    let all = revision_skills(r);
    let real = all.iter().all(|&id| id.fract() == 0.0 && id >= 0.0 && id < SKILL_COUNT as f64);
    let distinct = all.iter().enumerate().all(|(i, a)| !all[..i].contains(a));
    r.1.len() == 3 && r.2.len() == 3 && r.3.len() == 6 && real && distinct
}

/// `reviseStockCareer`: the career with the revision's lists (and armour) in place of the file's; one with no
/// revision, or no career, comes back as it went in.
pub fn revise_stock_career(index: f64, career: &Value) -> Value {
    let (Some(r), Some(c)) = (revision(index), career.as_object()) else { return career.clone() };
    let mut out = c.clone();
    out.insert("primarySkills".into(), json!(r.1));
    out.insert("majorSkills".into(), json!(r.2));
    out.insert("minorSkills".into(), json!(r.3));
    if let Some(bits) = r.4 {
        let shift = data().shift;
        let mask = 0x7u32 << shift;
        let had = to_uint32(crate::js::to_number(c.get("weaponArmorShieldsBitfield")));
        out.insert("weaponArmorShieldsBitfield".into(), json!((had & !mask) | (bits << shift)));
    }
    Value::Object(out)
}

/// `reviseClassDescription`: a TEXT.RSC class description's closing list re-written from the revision (the lead-in
/// to its colon kept, the primaries then the majors in English, the question row kept). Rows with no colon before
/// the last come back as they are.
pub fn revise_class_description(index: f64, rows: &Value) -> Value {
    let (Some(r), Some(list)) = (revision(index), rows.as_array()) else { return rows.clone() };
    if list.is_empty() {
        return rows.clone();
    }
    let end = list.len() - 1;
    let text = |row: &Value| row.get("text").and_then(Value::as_str).map(str::to_string);
    let Some(at) = (0..end).find(|&i| text(&list[i]).is_some_and(|t| t.contains(':'))) else { return rows.clone() };
    let anchor = &list[at];
    let anchor_text = text(anchor).unwrap_or_default();
    let head = &anchor_text[..anchor_text.find(':').map_or(0, |i| i + 1)];
    let name =
        |l: &[f64], i: usize| l.get(i).and_then(|&id| SKILL_NAMES_EN.get(id as usize)).copied().unwrap_or("undefined");
    let primaries = format!("{}, {}, {},", name(&r.1, 0), name(&r.1, 1), name(&r.1, 2));
    let majors = format!("{}, {}, and {}.", name(&r.2, 0), name(&r.2, 1), name(&r.2, 2));
    let widest = list
        .iter()
        .map(|row| match row.get("text") {
            None | Some(Value::Null) => 0,
            Some(v) => utf16_len(&value_to_string(v)),
        })
        .max()
        .unwrap_or(0);
    let with = |t: String| {
        let mut o = anchor.as_object().cloned().unwrap_or_default();
        o.insert("text".into(), json!(t));
        Value::Object(o)
    };
    let joined = format!("{head} {primaries}");
    let mut out: Vec<Value> = list[..at].to_vec();
    if utf16_len(&joined) <= widest {
        out.push(with(joined));
    } else {
        out.push(with(head.to_string()));
        out.push(with(primaries));
    }
    out.push(with(majors));
    out.extend(list[end..].iter().cloned());
    Value::Array(out)
}
