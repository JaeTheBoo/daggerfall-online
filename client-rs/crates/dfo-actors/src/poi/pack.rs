//! `src/poi/poiPack.js`, its pure half: a POI pack's bounds, an asset's file name, what a pack may hold (the law over
//! every document and entry, each id once) and the folder its files stand in. Writing and reading the .zip, hashing
//! and decoding meshes stay with the editor.

use super::image::poi_image_meta_of;
use super::js::{self, get};
use super::law::{poi_doc_problems, poi_shelf_problems, PoiProblem, POI_LIMITS};
use serde_json::{json, Value};

pub const POI_PACK_VERSION: f64 = 1.0;
pub const POI_PACK_KIND: &str = "poi-pack";

/// `POI_PACK_LIMITS`: its documents, entries and files, `pack.json`'s bytes and the whole's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PoiPackLimits {
    pub pois: usize,
    pub shelf: usize,
    pub files: usize,
    pub head_bytes: usize,
    pub bytes: usize,
}

pub const POI_PACK_LIMITS: PoiPackLimits = PoiPackLimits {
    pois: 500,
    shelf: 2000,
    files: 20000,
    head_bytes: (500 + 2000) * POI_LIMITS.doc_bytes + 65536,
    bytes: 1024 * 1024 * 1024,
};

/// `packAssetName`: `assets/<sha>.<ext>`, a picture by its header, anything else a mesh.
pub fn pack_asset_name(sha: &str, bytes: &[u8]) -> String {
    let ext = match poi_image_meta_of(bytes) {
        Ok(m) => match m.format.word() {
            "jpeg" => "jpg",
            w => w,
        },
        Err(_) => "mesh",
    };
    format!("assets/{sha}.{ext}")
}

/// A pack refused: its code, and where the code turns on them the index, name, id and the law's problems.
#[derive(Clone, Debug, PartialEq)]
pub struct PackRefusal {
    pub code: &'static str,
    pub index: Option<usize>,
    pub name: Option<String>,
    pub id: Option<Value>,
    /// The law's problems (`problem` is the first); empty for a count or an id refused.
    pub problems: Vec<PoiProblem>,
}

impl PackRefusal {
    /// The refusal as the JS object `{ code, ...args }`.
    pub fn to_json(&self) -> Value {
        let mut m = serde_json::Map::new();
        m.insert("code".into(), self.code.into());
        if let Some(i) = self.index {
            m.insert("index".into(), json!(i));
        }
        if let Some(id) = &self.id {
            m.insert("id".into(), id.clone());
        }
        if let Some(n) = &self.name {
            m.insert("name".into(), n.clone().into());
        }
        if let Some(p) = self.problems.first() {
            m.insert("problem".into(), p.to_json());
            m.insert("problems".into(), self.problems.iter().map(PoiProblem::to_json).collect());
        }
        Value::Object(m)
    }
}

fn bare(code: &'static str) -> PackRefusal {
    PackRefusal { code, index: None, name: None, id: None, problems: Vec::new() }
}

/// `String(d?.name ?? '')`.
fn name_of(d: &Value) -> String {
    match get(Some(d), "name") {
        None | Some(Value::Null) => String::new(),
        v => js::to_string(v),
    }
}

/// `packRefusal`: what a pack holds held to the law before a byte of it is trusted, or `None`.
pub fn pack_refusal(pois: &[Value], shelf: &[Value]) -> Option<PackRefusal> {
    if pois.len() > POI_PACK_LIMITS.pois || shelf.len() > POI_PACK_LIMITS.shelf {
        return Some(bare("pack-too-large"));
    }
    let law = |list: &[Value], code: &'static str, f: fn(&Value) -> Vec<PoiProblem>| {
        list.iter().enumerate().find_map(|(i, d)| {
            let ps = f(d);
            (!ps.is_empty()).then(|| PackRefusal {
                code,
                index: Some(i),
                name: Some(name_of(d)),
                id: None,
                problems: ps,
            })
        })
    };
    if let Some(r) = law(pois, "pack-bad-poi", |d| poi_doc_problems(d, false)) {
        return Some(r);
    }
    if let Some(r) = law(shelf, "pack-bad-entry", poi_shelf_problems) {
        return Some(r);
    }
    // an id once: every document here passed the law, so each id is a string
    let twice = |list: &[Value], code: &'static str| {
        let mut seen: Vec<Option<&Value>> = Vec::new();
        for (i, d) in list.iter().enumerate() {
            let id = get(Some(d), "id");
            if seen.iter().any(|s| js::strict_eq(*s, id)) {
                return Some(PackRefusal {
                    code,
                    index: Some(i),
                    name: Some(js::to_string(get(Some(d), "name"))),
                    id: Some(id.cloned().unwrap_or(Value::Null)),
                    problems: Vec::new(),
                });
            }
            seen.push(id);
        }
        None
    };
    twice(pois, "pack-poi-twice").or_else(|| twice(shelf, "pack-entry-twice"))
}

/// `packRoot`: the folder a pack's files stand in: `""` when `pack.json` is at the top, `X/` when every file is under
/// one folder that holds it, else `None`. A Mac's `__MACOSX/` shadows are no file of the pack.
pub fn pack_root(names: &[&str]) -> Option<String> {
    let real: Vec<&str> = names.iter().copied().filter(|n| !n.starts_with("__MACOSX/")).collect();
    if real.contains(&"pack.json") {
        return Some(String::new());
    }
    let first = real.first().copied().unwrap_or("");
    let top = match first.find('/') {
        Some(i) if i > 0 => &first[..=i],
        _ => return None,
    };
    let head = format!("{top}pack.json");
    (real.iter().all(|n| n.starts_with(top)) && real.contains(&head.as_str())).then(|| top.to_string())
}
