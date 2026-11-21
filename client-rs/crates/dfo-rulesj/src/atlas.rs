//! The atlas (src/world/atlas/atlas.js): the world's places entity-major. A bundle is one place whole (its registry
//! record, its exterior grid, its dungeon plan, its buildings and doors); the blocks are a vocabulary the bundles name,
//! interned once, each name resolved as the layout resolves it so a reference that would not stand is found when the
//! atlas is filled. Places and locations come in as the JS's plain records (JSON values), read as the JS reads them.

use std::collections::{BTreeSet, HashMap};

use indexmap::IndexMap;
use serde_json::{json, Map, Value};

use dfo_js::{num_str, to_int32, to_uint32};

/// ATLAS_VERSION: the surface's version.
pub const ATLAS_VERSION: u32 = 1;
/// PART_KINDS: the closed set of part kinds.
pub const PART_KINDS: [&str; 8] = ["place", "exterior", "dungeon", "building", "door", "rmb", "rdb", "region"];

/// blockKindOf: a block name's kind by its extension ("rmb", "rdb"), None for any other.
pub fn block_kind_of(name: &str) -> Option<&'static str> {
    let low = name.to_ascii_lowercase();
    if low.ends_with(".rmb") {
        Some("rmb")
    } else if low.ends_with(".rdb") {
        Some("rdb")
    } else {
        None
    }
}

/// JS truthiness of a record's field.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// JS ToNumber of a field, `?? 0` for a missing or null one.
// shortcut: strings go through Rust's float parse (no hex or "Infinity" forms); the records carry numbers.
fn num(v: Option<&Value>) -> f64 {
    match v {
        None | Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        Some(_) => f64::NAN,
    }
}

/// `String(v ?? '')`.
fn text(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => String::new(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        Some(Value::Bool(b)) => b.to_string(),
        Some(v) => v.to_string(),
    }
}

fn arr(v: Option<&Value>) -> &[Value] {
    v.and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

/// A vocabulary word: a block a bundle names.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockWord {
    pub name: String,
    pub kind: &'static str,
    pub uses: u32,
}

/// A name that did not resolve, or resolved under another (`as`).
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    pub place: f64,
    pub part: &'static str,
    pub name: String,
    pub why: &'static str,
    pub as_name: Option<String>,
}

/// An exterior: its grid's size and its blocks (vocabulary ids, row-major; -1 unresolved).
#[derive(Clone, Debug, PartialEq)]
pub struct Exterior {
    pub w: i32,
    pub h: i32,
    pub blocks: Vec<i32>,
}

/// A dungeon plan: its blocks and their places, and the starting block's index (-1 none).
#[derive(Clone, Debug, PartialEq)]
pub struct Dungeon {
    pub blocks: Vec<i32>,
    pub x: Vec<i16>,
    pub z: Vec<i16>,
    pub start: i64,
}

/// A place whole.
#[derive(Clone, Debug, PartialEq)]
pub struct Bundle {
    pub id: f64,
    pub place: Value,
    pub exterior: Option<Exterior>,
    pub dungeon: Option<Dungeon>,
    pub building_type: Vec<u8>,
    pub faction: Vec<u16>,
    pub quality: Vec<u8>,
    /// each exterior door's building index
    pub doors: Vec<u16>,
}

/// createAtlas: an atlas over `resolve_block` (a name as the layout serves it: itself, another, or None / "" when
/// nothing stands under it).
pub struct Atlas<R: Fn(&str) -> Option<String>> {
    resolve_block: R,
    words: Vec<BlockWord>,
    word_id: HashMap<String, usize>,
    users_of_word: Vec<BTreeSet<i64>>,
    bundles: IndexMap<u64, Bundle>,
    by_region: Vec<(f64, Vec<u64>)>,
    problems: Vec<Problem>,
    resolved: HashMap<String, String>,
}

impl<R: Fn(&str) -> Option<String>> Atlas<R> {
    pub fn new(resolve_block: R) -> Self {
        Atlas {
            resolve_block,
            words: Vec::new(),
            word_id: HashMap::new(),
            users_of_word: Vec::new(),
            bundles: IndexMap::new(),
            by_region: Vec::new(),
            problems: Vec::new(),
            resolved: HashMap::new(),
        }
    }

    fn resolve(&mut self, name: &str) -> String {
        if let Some(r) = self.resolved.get(name) {
            return r.clone();
        }
        let r = (self.resolve_block)(name).unwrap_or_default();
        self.resolved.insert(name.to_string(), r.clone());
        r
    }

    fn intern(&mut self, name: String, place: f64, part: &'static str) -> i32 {
        let canon = if name.is_empty() { String::new() } else { self.resolve(&name) };
        if canon.is_empty() {
            self.problems.push(Problem { place, part, name, why: "unresolved", as_name: None });
            return -1;
        }
        if canon != name {
            self.problems.push(Problem { place, part, name, why: "aliased", as_name: Some(canon.clone()) });
        }
        let id = match self.word_id.get(&canon) {
            Some(&id) => id,
            None => {
                let kind = block_kind_of(&canon).unwrap_or(if part == "dungeon" { "rdb" } else { "rmb" });
                self.words.push(BlockWord { name: canon.clone(), kind, uses: 0 });
                self.users_of_word.push(BTreeSet::new());
                self.word_id.insert(canon, self.words.len() - 1);
                self.words.len() - 1
            }
        };
        self.words[id].uses += 1;
        // the JS keeps a Set of map ids; they are whole numbers
        self.users_of_word[id].insert(place as i64);
        id as i32
    }

    /// add: one place into the atlas from its registry record and its location; a place already in it is kept.
    pub fn add(&mut self, place: &Value, loc: &Value) -> &Bundle {
        let id = num(place.get("mapId"));
        let key = id.to_bits();
        if self.bundles.contains_key(&key) {
            return &self.bundles[&key];
        }
        let ext = loc.get("exterior");
        let ed = ext.and_then(|e| e.get("exteriorData"));
        let mut exterior = None;
        if !arr(ed.and_then(|e| e.get("blockNames"))).is_empty() {
            let names: Vec<String> = arr(ed.and_then(|e| e.get("blockNames"))).iter().map(|n| text(Some(n))).collect();
            let blocks = names.into_iter().map(|n| self.intern(n, id, "exterior")).collect();
            let ed = ed.unwrap();
            exterior = Some(Exterior { w: to_int32(num(ed.get("width"))), h: to_int32(num(ed.get("height"))), blocks });
        }
        let mut dungeon = None;
        let db =
            if truthy(loc.get("hasDungeon")) { arr(loc.get("dungeon").and_then(|d| d.get("blocks"))) } else { &[] };
        if !db.is_empty() {
            let blocks = db.iter().map(|b| self.intern(text(b.get("blockName")), id, "dungeon")).collect();
            dungeon = Some(Dungeon {
                blocks,
                x: db.iter().map(|b| to_int32(num(b.get("x"))) as i16).collect(),
                z: db.iter().map(|b| to_int32(num(b.get("z"))) as i16).collect(),
                start: db.iter().position(|b| truthy(b.get("isStartingBlock"))).map_or(-1, |i| i as i64),
            });
        }
        let bl = arr(ext.and_then(|e| e.get("buildings")));
        let field = |k: &'static str| bl.iter().map(move |b| to_uint32(num(b.get(k))));
        let doors = arr(ext.and_then(|e| e.get("recordElement")).and_then(|r| r.get("doors")))
            .iter()
            .map(|d| to_uint32(num(d.get("buildingDataIndex"))) as u16)
            .collect();
        let bundle = Bundle {
            id,
            place: place.clone(),
            exterior,
            dungeon,
            building_type: field("buildingType").map(|v| v as u8).collect(),
            faction: field("factionId").map(|v| v as u16).collect(),
            quality: field("quality").map(|v| v as u8).collect(),
            doors,
        };
        let region = num(place.get("region"));
        match self.by_region.iter_mut().find(|(r, _)| *r == region) {
            Some((_, ids)) => ids.push(key),
            None => self.by_region.push((region, vec![key])),
        }
        self.bundles.insert(key, bundle);
        &self.bundles[&key]
    }

    fn name_of(&self, w: i32) -> String {
        if w >= 0 {
            self.words[w as usize].name.clone()
        } else {
            String::new()
        }
    }

    /// parts: every part of one kind as plain records, or the JS's RangeError message for a kind not in PART_KINDS.
    pub fn parts(&self, kind: &str) -> Result<Vec<Value>, String> {
        if !PART_KINDS.contains(&kind) {
            return Err(format!("no part kind '{kind}' (atlas.js PART_KINDS)"));
        }
        let mut out = Vec::new();
        if kind == "rmb" || kind == "rdb" {
            for (w, word) in self.words.iter().enumerate() {
                if word.kind == kind {
                    out.push(json!({ "kind": kind, "name": word.name, "uses": word.uses,
                        "places": self.users_of_word[w].len() }));
                }
            }
            return Ok(out);
        }
        if kind == "region" {
            let mut rs: Vec<&(f64, Vec<u64>)> = self.by_region.iter().collect();
            rs.sort_by(|a, b| a.0.total_cmp(&b.0));
            return Ok(rs
                .into_iter()
                .map(|(r, ids)| json!({ "kind": kind, "region": r, "places": ids.len() }))
                .collect());
        }
        for b in self.bundles.values() {
            match kind {
                "place" => {
                    let mut o = Map::new();
                    o.insert("kind".into(), kind.into());
                    o.insert("id".into(), json!(b.id));
                    if let Some(p) = b.place.as_object() {
                        for (k, v) in p {
                            o.insert(k.clone(), v.clone());
                        }
                    }
                    out.push(Value::Object(o));
                }
                "exterior" => {
                    if let Some(e) = &b.exterior {
                        let blocks: Vec<String> = e.blocks.iter().map(|w| self.name_of(*w)).collect();
                        out.push(json!({ "kind": kind, "place": b.id, "w": e.w, "h": e.h, "blocks": blocks }));
                    }
                }
                "dungeon" => {
                    if let Some(d) = &b.dungeon {
                        let blocks: Vec<Value> = d
                            .blocks
                            .iter()
                            .enumerate()
                            .map(|(i, w)| json!({ "name": self.name_of(*w), "x": d.x[i], "z": d.z[i] }))
                            .collect();
                        out.push(json!({ "kind": kind, "place": b.id, "start": d.start, "blocks": blocks }));
                    }
                }
                "building" => {
                    for i in 0..b.building_type.len() {
                        out.push(json!({ "kind": kind, "place": b.id, "index": i, "type": b.building_type[i],
                            "faction": b.faction[i], "quality": b.quality[i] }));
                    }
                }
                _ => {
                    for (i, d) in b.doors.iter().enumerate() {
                        out.push(json!({ "kind": kind, "place": b.id, "index": i, "building": d }));
                    }
                }
            }
        }
        Ok(out)
    }

    /// place: a bundle by its map id (`id >>> 0`).
    pub fn place(&self, id: f64) -> Option<&Bundle> {
        self.bundles.get(&f64::from(to_uint32(id)).to_bits())
    }

    /// bundles: every bundle in the order added.
    pub fn bundles(&self) -> impl Iterator<Item = &Bundle> {
        self.bundles.values()
    }

    /// inRegion: the bundles of a region, in the order added.
    pub fn in_region(&self, r: f64) -> Vec<&Bundle> {
        self.by_region
            .iter()
            .find(|(k, _)| *k == r)
            .map_or_else(Vec::new, |(_, ids)| ids.iter().map(|k| &self.bundles[k]).collect())
    }

    /// usersOf: the map ids of the places that name a block (its name, or the name it resolves to), ascending.
    pub fn users_of(&mut self, name: &str) -> Vec<i64> {
        let w = match self.word_id.get(name) {
            Some(&w) => Some(w),
            None => {
                let r = self.resolve(name);
                self.word_id.get(&r).copied()
            }
        };
        w.map_or_else(Vec::new, |w| self.users_of_word[w].iter().copied().collect())
    }

    /// words: the vocabulary.
    pub fn words(&self) -> &[BlockWord] {
        &self.words
    }

    /// unused: of `names`, the ones of `kind` no bundle names.
    pub fn unused<'a>(&self, names: &[&'a str], kind: &str) -> Vec<&'a str> {
        names.iter().copied().filter(|n| block_kind_of(n) == Some(kind) && !self.word_id.contains_key(*n)).collect()
    }

    /// problems: what did not resolve, and what resolved under another name.
    pub fn problems(&self) -> &[Problem] {
        &self.problems
    }

    /// counts: the atlas's sizes.
    pub fn counts(&self) -> Value {
        let (mut buildings, mut doors, mut dungeons, mut exterior_slots, mut dungeon_slots) = (0, 0, 0, 0, 0);
        for b in self.bundles.values() {
            buildings += b.building_type.len();
            doors += b.doors.len();
            if let Some(e) = &b.exterior {
                exterior_slots += e.blocks.len();
            }
            if let Some(d) = &b.dungeon {
                dungeons += 1;
                dungeon_slots += d.blocks.len();
            }
        }
        let rmb = self.words.iter().filter(|w| w.kind == "rmb").count();
        json!({ "places": self.bundles.len(), "buildings": buildings, "doors": doors, "dungeons": dungeons,
            "exteriorSlots": exterior_slots, "rmb": rmb, "dungeonSlots": dungeon_slots, "rdb": self.words.len() - rmb,
            "regions": self.by_region.len() })
    }
}

/// fillAtlas: each place with the location `locate` answers (a falsy one is counted by its map id, not bundled).
pub fn fill_atlas<R: Fn(&str) -> Option<String>>(
    atlas: &mut Atlas<R>,
    places: &[Value],
    mut locate: impl FnMut(&Value) -> Value,
) -> (usize, Vec<f64>) {
    let (mut added, mut unlocated) = (0, Vec::new());
    for p in places {
        let loc = locate(p);
        if !truthy(Some(&loc)) {
            unlocated.push(num(p.get("mapId")));
            continue;
        }
        atlas.add(p, &loc);
        added += 1;
    }
    (added, unlocated)
}
