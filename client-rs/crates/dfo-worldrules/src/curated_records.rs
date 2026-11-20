//! Port of src/world/dungeon/curatedRecords.js (with curatedRecordError of src/world/dungeon/curatedBlocks.js): the
//! curated blocks' records, one JSON file a block in src/assets/delve/ (the lab's export). Each is checked as it is
//! listed: a record the law refuses, or a number or an id twice, stops the list by name. Number 0 is the lab's own
//! draft and never ships. The records are the repository's own data (a block's name, its model and flat numbers and
//! its points), never a block of the game's.

use std::sync::OnceLock;

use dfo_events::delve::law::DELVE_KIND_NAMES;
use serde_json::Value;

use crate::delve::RDB_SIDE;

/// CURATED_BLOCKS_MAX: a curated block's number is below this.
pub const CURATED_BLOCKS_MAX: i64 = 1000;
/// CURATED_MARKERS: the editor markers a record names, and their records in the editor's archive.
pub const CURATED_MARKERS: [(&str, u32); 5] =
    [("start", 10), ("enter", 8), ("enemy", 16), ("foe", 15), ("treasure", 19)];
/// CURATED_ANCHOR_R: an anchor's radius, metres.
pub const CURATED_ANCHOR_R: [f64; 2] = [3.0, 4.0];
pub const CURATED_ANCHORS_MAX: usize = 1;
/// CURATED_KEPT_MARKERS: the way in, never dropped.
pub const CURATED_KEPT_MARKERS: [&str; 2] = ["start", "enter"];
/// CURATED_LIGHT_M: a light's reach, metres.
pub const CURATED_LIGHT_M: [f64; 2] = [1.0, 12.0];
const EDITOR_ARCHIVE: i64 = 199;
/// DUNGEON_TYPES (src/formats/mapsFile.js), NoDungeon aside.
const DUNGEON_TYPES: std::ops::RangeInclusive<i64> = 0..=18;

/// The shipped records' files, in number order.
const FILES: [&str; 4] = [
    include_str!("../../../../src/assets/delve/crypt-hall.json"),
    include_str!("../../../../src/assets/delve/mine-gallery.json"),
    include_str!("../../../../src/assets/delve/desecrated-chapel.json"),
    include_str!("../../../../src/assets/delve/throne-hall.json"),
];

fn int(v: Option<&Value>) -> Option<i64> {
    let f = v?.as_f64()?;
    (f.fract() == 0.0 && f.abs() <= 9007199254740991.0).then_some(f as i64)
}

fn in_block(p: Option<&Value>) -> bool {
    let Some(a) = p.and_then(Value::as_array) else { return false };
    let v: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
    v.len() == 3
        && a.len() == 3
        && v[0] >= 0.0
        && v[0] < RDB_SIDE
        && v[2] >= 0.0
        && v[2] < RDB_SIDE
        && v[1].abs() <= RDB_SIDE
}

fn flat(v: Option<&Value>) -> bool {
    v.and_then(Value::as_array)
        .is_some_and(|a| a.len() == 2 && a.iter().all(|x| int(Some(x)).is_some_and(|i| (0..1024).contains(&i))))
}

fn marker_names() -> String {
    CURATED_MARKERS.iter().map(|m| m.0).collect::<Vec<_>>().join(", ")
}

fn is_marker(v: Option<&Value>) -> bool {
    v.and_then(Value::as_str).is_some_and(|s| CURATED_MARKERS.iter().any(|m| m.0 == s))
}

/// curatedRecordError: why the law refuses a record, or None.
pub fn curated_record_error(rec: &Value) -> Option<String> {
    let Some(o) = rec.as_object() else { return Some("no record".into()) };
    let id_ok = o.get("id").and_then(Value::as_str).is_some_and(|s| {
        let b = s.as_bytes();
        (3..=41).contains(&b.len())
            && b[0].is_ascii_lowercase()
            && b[1..].iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
    });
    if !id_ok {
        return Some("id: a-z, 0-9 and -".into());
    }
    if !int(o.get("n")).is_some_and(|n| (0..CURATED_BLOCKS_MAX).contains(&n)) {
        return Some(format!("n: 0 to {}", CURATED_BLOCKS_MAX - 1));
    }
    let base_ok = o.get("base").and_then(Value::as_str).is_some_and(|s| {
        let b = s.as_bytes();
        b.len() == 12 && (b[0] == b'N' || b[0] == b'W') && b[1..8].iter().all(u8::is_ascii_digit) && &s[8..] == ".RDB"
    });
    if !base_ok {
        return Some("base: an interior block of BLOCKS.BSA (N or W, seven digits)".into());
    }
    let types_ok = o
        .get("types")
        .and_then(Value::as_array)
        .is_some_and(|t| !t.is_empty() && t.iter().all(|x| int(Some(x)).is_some_and(|i| DUNGEON_TYPES.contains(&i))));
    if !types_ok {
        return Some("types: the dungeon types it joins".into());
    }
    let list = |k: &str| o.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    for d in list("drop") {
        let r = d.get("r").and_then(Value::as_f64).unwrap_or(f64::NAN);
        if !in_block(d.get("at")) || !(r > 0.0 && r <= RDB_SIDE) {
            return Some("drop: a point in the block and a radius".into());
        }
        let has = |k: &str| d.get(k).is_some();
        if [has("model"), has("flat"), has("marker")].iter().filter(|b| **b).count() != 1 {
            return Some("drop: what it takes - one of model, flat or marker".into());
        }
        if has("model") && !int(d.get("model")).is_some_and(|m| m > 0) {
            return Some("drop: a model id".into());
        }
        if has("flat") {
            let ok = d["flat"]
                .as_array()
                .is_some_and(|a| a.len() == 2 && int(a.first()).is_some() && int(a.get(1)).is_some_and(|r| r >= -1));
            if !ok {
                return Some("drop: a flat [archive, record], record -1 for any".into());
            }
            if int(d["flat"].get(0)) == Some(EDITOR_ARCHIVE) {
                return Some("drop: an editor marker by its name (`marker`), never by its flat".into());
            }
        }
        if has("marker") && !is_marker(d.get("marker")) {
            return Some(format!("drop: a marker of {}", marker_names()));
        }
        if d.get("marker").and_then(Value::as_str).is_some_and(|m| CURATED_KEPT_MARKERS.contains(&m)) {
            return Some("drop: never the way in (a start or an enter marker)".into());
        }
    }
    for a in list("add") {
        if !in_block(a.get("at")) {
            return Some("add: a point in the block".into());
        }
        let has = |k: &str| a.get(k).is_some();
        if [has("model"), has("flat"), has("marker"), has("light")].iter().filter(|b| **b).count() != 1 {
            return Some("add: one of model, flat, marker or light".into());
        }
        if has("light") && !a["light"].as_f64().is_some_and(|l| (CURATED_LIGHT_M[0]..=CURATED_LIGHT_M[1]).contains(&l))
        {
            return Some(format!("add: a light's reach, {} to {} m", CURATED_LIGHT_M[0], CURATED_LIGHT_M[1]));
        }
        if has("model") && !int(a.get("model")).is_some_and(|m| m > 0 && m < 1_000_000) {
            return Some("add: a model id".into());
        }
        if has("flat") && !flat(a.get("flat")) {
            return Some("add: a flat [archive, record]".into());
        }
        if has("marker") && !is_marker(a.get("marker")) {
            return Some(format!("add: a marker of {}", marker_names()));
        }
        let foe = a.get("marker").and_then(Value::as_str) == Some("foe");
        if foe != has("mobile") || (has("mobile") && !int(a.get("mobile")).is_some_and(|m| (0..1024).contains(&m))) {
            return Some("add: a foe marker and its mobile, together".into());
        }
        if has("rot") && !a["rot"].as_array().is_some_and(|r| r.len() == 3 && r.iter().all(Value::is_number)) {
            return Some("add: rot in degrees [x, y, z]".into());
        }
    }
    let anchors = match o.get("anchors") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(a)) if a.len() <= CURATED_ANCHORS_MAX => a.clone(),
        _ => return Some(format!("anchors: {CURATED_ANCHORS_MAX} at most")),
    };
    for a in anchors {
        if !a.get("kind").and_then(Value::as_str).is_some_and(|k| DELVE_KIND_NAMES.contains(&k)) {
            return Some(format!("anchors: a kind of {}", DELVE_KIND_NAMES.join(", ")));
        }
        if !in_block(a.get("at")) || !in_block(a.get("vault")) {
            return Some("anchors: a heart and a vault in the block".into());
        }
        if !a.get("r").and_then(Value::as_f64).is_some_and(|r| CURATED_ANCHOR_R.contains(&r)) {
            return Some(format!("anchors: r {} or {}", CURATED_ANCHOR_R[0], CURATED_ANCHOR_R[1]));
        }
    }
    None
}

/// checkedRecords: each record checked; the first refused one, or a number or an id twice, is named.
pub fn checked_records(list: Vec<Value>) -> Result<Vec<Value>, String> {
    let (mut ids, mut ns) = (Vec::new(), Vec::new());
    for rec in &list {
        let id = rec.get("id").cloned().unwrap_or(Value::Null);
        let n = rec.get("n").cloned().unwrap_or(Value::Null);
        let why = curated_record_error(rec).or_else(|| {
            if n.as_f64() == Some(0.0) {
                Some("n: 0 is the lab's draft".into())
            } else if ids.contains(&id) {
                Some("id: twice".into())
            } else if ns.contains(&n) {
                Some("n: twice".into())
            } else {
                None
            }
        });
        if let Some(why) = why {
            return Err(format!("curated block {}: {why}", id.as_str().unwrap_or("?")));
        }
        ids.push(id);
        ns.push(n);
    }
    Ok(list)
}

/// CURATED_RECORDS: the blocks that ship, in number order.
pub fn curated_records() -> &'static [Value] {
    static R: OnceLock<Vec<Value>> = OnceLock::new();
    R.get_or_init(|| {
        let list = FILES.iter().map(|f| serde_json::from_str(f).expect("a delve record is JSON")).collect();
        checked_records(list).expect("the shipped delve records pass their law")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shipped_records_load() {
        let r = curated_records();
        // node: CURATED_RECORDS.map(r => [r.id, r.n, r.base, r.add.length])
        let got: Vec<_> = r
            .iter()
            .map(|r| {
                (
                    r["id"].as_str().unwrap(),
                    r["n"].as_i64().unwrap(),
                    r["base"].as_str().unwrap(),
                    r["add"].as_array().unwrap().len(),
                )
            })
            .collect();
        assert_eq!(got[0], ("crypt-hall", 1, "N0000023.RDB", 19));
        assert_eq!(got[2].0, "desecrated-chapel");
        assert_eq!(got.len(), 4);
    }

    #[test]
    fn refusals_name_the_js_reason() {
        let ok = curated_records()[0].clone();
        let with = |k: &str, v: Value| {
            let mut r = ok.clone();
            r[k] = v;
            curated_record_error(&r)
        };
        // node: curatedRecordError of the same edits
        assert_eq!(with("id", json!("Ab")), Some("id: a-z, 0-9 and -".into()));
        assert_eq!(with("n", json!(1000)), Some("n: 0 to 999".into()));
        assert_eq!(
            with("base", json!("X0000023.RDB")),
            Some("base: an interior block of BLOCKS.BSA (N or W, seven digits)".into())
        );
        assert_eq!(with("types", json!([255])), Some("types: the dungeon types it joins".into()));
        assert_eq!(
            with("drop", json!([{ "marker": "start", "at": [1, 1, 1], "r": 1 }])),
            Some("drop: never the way in (a start or an enter marker)".into())
        );
        assert_eq!(
            with("add", json!([{ "marker": "foe", "at": [1, 1, 1] }])),
            Some("add: a foe marker and its mobile, together".into())
        );
        assert_eq!(
            with("anchors", json!([{ "kind": "nope", "at": [1, 1, 1], "vault": [1, 1, 1], "r": 3 }])),
            Some("anchors: a kind of hold, litany, wellsprings, vigil, brazier, weighing, seals".into())
        );
        assert_eq!(
            with("add", json!([{ "light": 20, "at": [1, 1, 1] }])),
            Some("add: a light's reach, 1 to 12 m".into())
        );
        let mut twice = curated_records().to_vec();
        twice.push(ok);
        assert_eq!(checked_records(twice), Err("curated block crypt-hall: id: twice".into()));
    }
}
