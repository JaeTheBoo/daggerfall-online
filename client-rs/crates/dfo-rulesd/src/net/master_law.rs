//! A Master's work (src/net/masterLaw.js): which recipes take one, the lines a Master may choose, why a choice is
//! refused, the service's roll of their values, and a record's lines read back. The roll is the service's; the page
//! shows the options and sends the choice.

use std::collections::HashSet;

use dfo_items::{Item, ItemRules};
use dfo_loot::rarity::affix;
use serde_json::{json, Map, Value};

use super::recipe_law::{rolls_quality, s};

/// The rank a Master's work asks: Master (`MASTER_RANK`).
pub const MASTER_RANK: f64 = dfo_trades::professions::law::PROF_RANK_MAX;
/// The lines a Master's work carries (`MASTER_LINES`).
pub const MASTER_LINES: usize = 3;
/// The most lines that do something (`MASTER_PROCS_MAX`).
pub const MASTER_PROCS_MAX: usize = 1;
/// The kinds whose piece wears a tier (`MASTER_KINDS`).
pub const MASTER_KINDS: [&str; 9] =
    ["weapon", "staff", "bow", "plate", "shield", "chain", "leather", "garment", "jewel"];
/// A Master's work's catalysts (`MASTER_CATALYSTS`): key, units, pursuit.
pub const MASTER_CATALYSTS: [(&str, f64, &str); 3] =
    [("wood:heartwood", 2.0, "gathering"), ("gem:pearl", 3.0, "sea"), ("essence:arcane", 10.0, "enchanting")];

/// `masterDayOf(nowS)`: the UTC day.
pub fn master_day_of(now_s: f64) -> f64 {
    (now_s / 86400.0).floor()
}

/// `masterGroupOf(r)`: the group a recipe's piece is minted in.
pub fn master_group_of(r: Option<&Value>) -> Value {
    match r.and_then(|r| s(r, "kind")) {
        Some("weapon" | "staff" | "bow") => "Weapons".into(),
        Some("jewel") => "Jewellery".into(),
        Some("garment") => r.and_then(|r| r.get("group")).cloned().unwrap_or(Value::Null),
        _ => "Armor".into(),
    }
}

fn shape_of(r: &Value) -> Item {
    let mut m = Map::new();
    m.insert("group".into(), master_group_of(Some(r)));
    m.insert("templateIndex".into(), r.get("templateIndex").cloned().unwrap_or(Value::Null));
    Item(m)
}

/// `masterRecipe(r)`: a kind that wears a tier, of a template a slot takes.
pub fn master_recipe(rules: &ItemRules, r: Option<&Value>) -> bool {
    let Some(r) = r else { return false };
    s(r, "kind").is_some_and(|k| MASTER_KINDS.contains(&k)) && rolls_quality(r) && rules.wearable(&shape_of(r), false)
}

/// `masterTrackOf(r)`: the track a recipe's Master's work asks Master of.
pub fn master_track_of(r: Option<&Value>) -> Option<String> {
    let p = r.and_then(|r| s(r, "profession"))?;
    Some(dfo_trades::professions::law::track_of(p).to_string())
}

/// One line a Master may choose (`MasterOption`): its kind, its param, its wire key and whether it does something.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterOption {
    pub id: String,
    pub param: Option<Value>,
    pub key: String,
    pub proc_: bool,
}

/// `masterOptions(r)`: every number the group carries, then every line that does something, each param named.
pub fn master_options(rules: &ItemRules, r: Option<&Value>) -> Vec<MasterOption> {
    if !master_recipe(rules, r) {
        return Vec::new();
    }
    let item = shape_of(r.unwrap_or(&Value::Null));
    let group = item.0.get("group").and_then(Value::as_str).unwrap_or("");
    let kinds: Vec<&str> =
        affix::AFFIX_IDS.iter().copied().filter(|id| affix::groups(id).iter().any(|g| g == group)).collect();
    let mut out = Vec::new();
    for proc_ in [false, true] {
        for id in kinds.iter().filter(|id| affix::is_proc(id) == proc_) {
            match rules.kind_params(Some(&Value::from(*id)), &item) {
                None => out.push(MasterOption { id: (*id).into(), param: None, key: (*id).into(), proc_ }),
                Some(ps) => {
                    for p in ps {
                        let key = format!("{id}:{}", dfo_rulesc::js::value_to_string(&p));
                        out.push(MasterOption { id: (*id).into(), param: Some(p), key, proc_ });
                    }
                }
            }
        }
    }
    out
}

/// `masterLineOf(r, key)`: a chosen key read back, or None for one the piece may not carry.
pub fn master_line_of(rules: &ItemRules, r: Option<&Value>, key: &Value) -> Option<MasterOption> {
    let k = key.as_str()?;
    master_options(rules, r).into_iter().find(|o| o.key == k)
}

/// `masterChoiceRefusal(r, keys)`: 'recipe', 'count', 'line', 'twice', 'procs', or None.
pub fn master_choice_refusal(rules: &ItemRules, r: Option<&Value>, keys: &Value) -> Option<&'static str> {
    if !master_recipe(rules, r) {
        return Some("recipe");
    }
    let Some(keys) = keys.as_array().filter(|k| k.len() == MASTER_LINES) else { return Some("count") };
    let opts = master_options(rules, r);
    let lines: Vec<Option<&MasterOption>> =
        keys.iter().map(|k| k.as_str().and_then(|k| opts.iter().find(|o| o.key == k))).collect();
    if lines.iter().any(Option::is_none) {
        return Some("line");
    }
    let distinct: HashSet<&str> = keys.iter().filter_map(Value::as_str).collect();
    if distinct.len() != keys.len() {
        return Some("twice");
    }
    if lines.iter().filter(|l| l.is_some_and(|l| l.proc_)).count() > MASTER_PROCS_MAX {
        return Some("procs");
    }
    None
}

/// `masterBand(id)`: a line's Legendary band.
pub fn master_band(id: &str) -> Option<[f64; 2]> {
    affix::band(id, "legendary")
}

/// `rollMasterLines(r, keys, seed)`: each chosen line's value in its Legendary band, off the service's seed, as
/// `{ id, param?, value }`; None for a refused choice or a seed that is no safe integer.
pub fn roll_master_lines(rules: &ItemRules, r: Option<&Value>, keys: &Value, seed: &Value) -> Option<Vec<Value>> {
    if master_choice_refusal(rules, r, keys).is_some() {
        return None;
    }
    let seed = seed.as_f64().filter(|x| x.trunc() == *x && x.abs() <= 9007199254740991.0)?;
    let mut rolls = dfo_rulesc::systems::travel::seeded_rng(dfo_rulesc::js::to_uint32(seed));
    let mut out = Vec::new();
    for k in keys.as_array()? {
        let o = master_line_of(rules, r, k)?;
        let [lo, hi] = master_band(&o.id)?;
        let value = lo + (rolls() * (hi + 1.0 - lo)).floor();
        out.push(match o.param {
            None => json!({ "id": o.id, "value": value }),
            Some(p) => json!({ "id": o.id, "param": p, "value": value }),
        });
    }
    Some(out)
}

/// `masterKeyOf(a)`: a line's wire key.
pub fn master_key_of(a: &Value) -> String {
    let id = dfo_rulesc::js::template_string(a.get("id"));
    match a.get("param") {
        None => id,
        Some(p) => format!("{id}:{}", dfo_rulesc::js::template_string(Some(p))),
    }
}

/// `masterRecordLines(lines)`: each `[kind, value]` or `[kind, value, param]`.
pub fn master_record_lines(lines: &[Value]) -> Vec<Value> {
    lines
        .iter()
        .map(|a| {
            let (id, v) = (a.get("id").cloned().unwrap_or(Value::Null), a.get("value").cloned().unwrap_or(Value::Null));
            match a.get("param") {
                None => json!([id, v]),
                Some(p) => json!([id, v, p]),
            }
        })
        .collect()
}

fn line_word(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty() && b.len() <= 24 && b[0].is_ascii_lowercase() && b[1..].iter().all(u8::is_ascii_alphabetic)
}

fn safe_int(v: &Value) -> bool {
    v.as_f64().is_some_and(|x| x.trunc() == x && x.abs() <= 9007199254740991.0)
}

/// `masterRecordLinesValid(l)`: three lines in shape, no line twice.
pub fn master_record_lines_valid(l: &Value) -> bool {
    let Some(l) = l.as_array().filter(|l| l.len() == MASTER_LINES) else { return false };
    let mut seen = HashSet::new();
    for x in l {
        let Some(x) = x.as_array().filter(|x| (2..=3).contains(&x.len())) else { return false };
        let Some(id) = x[0].as_str().filter(|s| line_word(s)) else { return false };
        if !safe_int(&x[1]) {
            return false;
        }
        if x.len() == 3 {
            let ok = match &x[2] {
                Value::String(p) => line_word(p),
                p => safe_int(p) && p.as_f64().is_some_and(|p| p >= 0.0),
            };
            if !ok {
                return false;
            }
            seen.insert(format!("{id}:{}", dfo_rulesc::js::value_to_string(&x[2])));
        } else {
            seen.insert(id.to_string());
        }
    }
    seen.len() == l.len()
}

/// `masterLinesOfRecord(l)`: a record's lines as the piece carries them, or None.
pub fn master_lines_of_record(l: &Value) -> Option<Vec<Value>> {
    if !master_record_lines_valid(l) {
        return None;
    }
    Some(
        l.as_array()?
            .iter()
            .filter_map(Value::as_array)
            .map(|x| match x.get(2) {
                Some(p) => json!({ "id": x[0], "param": p, "value": x[1] }),
                None => json!({ "id": x[0], "value": x[1] }),
            })
            .collect(),
    )
}

/// `isMasterWork(item)`: a Legendary of no record, made.
pub fn is_master_work(item: &Value) -> bool {
    item.get("rarity").and_then(Value::as_str) == Some("legendary")
        && !dfo_rulesc::js::truthy(item.get("legendary"))
        && item.get("provenance").is_some_and(Value::is_string)
}

/// `masterSignature(lines)`: a Master's work's lines as one string.
pub fn master_signature(lines: &Value) -> String {
    let Some(lines) = lines.as_array() else { return String::new() };
    let field = |a: &Value, k: &str| {
        let v = a.get(k).filter(|v| !v.is_null() || k != "param");
        dfo_rulesc::js::template_string(v)
    };
    lines
        .iter()
        .map(|a| {
            let param = match a.get("param") {
                None | Some(Value::Null) => String::new(),
                p => dfo_rulesc::js::template_string(p),
            };
            format!("{}:{param}:{}", field(a, "id"), field(a, "value"))
        })
        .collect::<Vec<_>>()
        .join("|")
}
