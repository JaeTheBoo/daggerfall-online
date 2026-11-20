//! A mod's world data carried as edits over the player's own classic data: `src/formats/worldData/worldDataJson.js`'s
//! JSON rules (`canonicalJson`, `patchJson`, `jsonAt`) and `worldDataPack.js`'s pack (its record rows, references
//! and file rebuild). A pack's file is rebuilt exactly as the author shipped it.
//!
//! The classic block and location JSON (`blockToDfuJson`, `locationToDfuJson`) is read from the player's BLOCKS.BSA
//! and MAPS.BSA by `dfo-assets`; the pack takes it through `ClassicSource`. Departure: a file based on itself is an
//! error, where the JS recursion overflows its stack.

use crate::poi::js::{self, num_str, stringify};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet, VecDeque};

pub const PACK_FORMAT: &str = "dfe-worlddata-pack/1";
/// How many classic blocks' JSON a pack keeps at once.
const CLASSIC_KEPT: usize = 64;

/// A key sorted as JS sorts strings: by UTF-16 code units.
fn utf16_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.encode_utf16().cmp(b.encode_utf16())
}

/// `canonicalJson`: JSON with every object's keys sorted, the form a file's sha256 is taken over.
pub fn canonical_json(v: &Value) -> String {
    match v {
        Value::Array(a) => format!("[{}]", a.iter().map(canonical_json).collect::<Vec<_>>().join(",")),
        Value::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort_by(|a, b| utf16_cmp(a, b));
            let body: Vec<String> = keys
                .iter()
                .map(|k| format!("{}:{}", stringify(&Value::String((*k).clone())), canonical_json(&m[*k])))
                .collect();
            format!("{{{}}}", body.join(","))
        }
        _ => stringify(v),
    }
}

/// An array index a path element names (`"2"` as well as `2`), if any.
fn index_of(k: &Value) -> Option<usize> {
    match k {
        Value::Number(n) => n.as_f64().filter(|x| x.fract() == 0.0 && *x >= 0.0).map(|x| x as usize),
        Value::String(s)
            if !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit()) && (s == "0" || !s.starts_with('0')) =>
        {
            s.parse().ok()
        }
        _ => None,
    }
}

/// A path element as an object key: `String(k)`.
fn key_of(k: &Value) -> String {
    match k {
        Value::String(s) => s.clone(),
        Value::Number(n) => num_str(n.as_f64().unwrap_or(f64::NAN)),
        other => js::to_string(Some(other)),
    }
}

/// `v[k]`.
fn child<'a>(v: &'a Value, k: &Value) -> Option<&'a Value> {
    match v {
        Value::Array(a) => index_of(k).and_then(|i| a.get(i)),
        Value::Object(m) => m.get(&key_of(k)),
        _ => None,
    }
}

fn child_mut<'a>(v: &'a mut Value, k: &Value) -> Option<&'a mut Value> {
    match v {
        Value::Array(a) => index_of(k).and_then(|i| a.get_mut(i)),
        Value::Object(m) => m.get_mut(&key_of(k)),
        _ => None,
    }
}

/// `jsonAt`: the node at `path`, or `None` where the path does not reach one.
pub fn json_at<'a>(root: &'a Value, path: &[Value]) -> Option<&'a Value> {
    path.iter().try_fold(root, |v, k| child(v, k))
}

/// The JSON round trip's copy: -0 written as 0.
fn copied(v: &Value) -> Value {
    match v {
        Value::Number(n) if n.as_f64() == Some(0.0) => Value::from(0),
        Value::Array(a) => Value::Array(a.iter().map(copied).collect()),
        Value::Object(m) => Value::Object(m.iter().map(|(k, x)| (k.clone(), copied(x))).collect()),
        _ => v.clone(),
    }
}

/// A copy op's source: the node a `{ block, path }` names, or `None`.
pub type Resolve<'a> = &'a dyn Fn(&Value) -> Option<Value>;

/// `patchJson`: `ops` laid on a copy of `base`: `['s', path, v]` set, `['d', path]` delete a key, `['i', path, v]`
/// insert into an array, `['r', path]` remove from one; `['ci'|'cs', path, ref]` insert or set what `resolve(ref)`
/// answers. Errors in the JS's words.
pub fn patch_json(base: &Value, ops: &[Value], resolve: Option<Resolve>) -> Result<Value, String> {
    let mut root = copied(base);
    for op in ops {
        let kind_text = js::to_string(op.get(0));
        let kind0 = kind_text.as_str();
        let resolved;
        let (kind, value) = if kind0 == "ci" || kind0 == "cs" {
            let Some(resolve) = resolve else { return Err("world-data patch: a copy op and no resolver".into()) };
            let src = op.get(2).cloned().unwrap_or(Value::Null);
            resolved =
                resolve(&src).ok_or_else(|| format!("world-data patch: copy source {} not found", stringify(&src)))?;
            (if kind0 == "ci" { "i" } else { "s" }, Some(&resolved))
        } else {
            (kind0, op.get(2))
        };
        let path: &[Value] = op.get(1).and_then(Value::as_array).map_or(&[], Vec::as_slice);
        let at = || stringify(&Value::Array(path.to_vec()));
        let val = || value.map(copied).unwrap_or(Value::Null);
        let Some((key, walk)) = path.split_last() else {
            if kind != "s" {
                return Err(format!("world-data patch: '{kind}' at the root"));
            }
            root = val();
            continue;
        };
        let mut parent = &mut root;
        for k in walk {
            parent = match child_mut(parent, k) {
                Some(p @ (Value::Array(_) | Value::Object(_))) => p,
                _ => return Err(format!("world-data patch: {} does not reach a container", at())),
            };
        }
        // a key on an array is read as a number, as the JS compares it
        let n = js::to_number(Some(key));
        match (kind, parent) {
            ("s", Value::Array(a)) => {
                if !(n >= 0.0 && n < a.len() as f64) {
                    return Err(format!("world-data patch: set past the end at {}", at()));
                }
                // a fractional key sets a property the JSON never writes
                if n.fract() == 0.0 {
                    a[n as usize] = val();
                }
            }
            ("s", Value::Object(m)) => {
                m.insert(key_of(key), val());
            }
            ("d", p) => match p {
                Value::Object(m) if m.contains_key(&key_of(key)) => {
                    // shift, not swap: the JS's delete keeps the other keys in order
                    m.shift_remove(&key_of(key));
                }
                _ => return Err(format!("world-data patch: no key at {}", at())),
            },
            ("i", p) => match p {
                Value::Array(a) if !(n < 0.0 || n > a.len() as f64) => {
                    let i = if n.is_nan() { 0 } else { n as usize };
                    a.insert(i, val());
                }
                _ => return Err(format!("world-data patch: insert outside the array at {}", at())),
            },
            ("r", p) => match p {
                Value::Array(a) if !(n < 0.0 || n >= a.len() as f64) => {
                    a.remove(if n.is_nan() { 0 } else { n as usize });
                }
                _ => return Err(format!("world-data patch: remove outside the array at {}", at())),
            },
            _ => return Err(format!("world-data patch: unknown op '{kind}'")),
        }
    }
    Ok(root)
}

const MODEL_KEYS: [&str; 8] =
    ["ModelIdNum", "ObjectType", "XPos", "YPos", "ZPos", "XRotation", "YRotation", "ZRotation"];
const SCALE_KEYS: [&str; 3] = ["XScale", "YScale", "ZScale"];
const FLAT_KEYS: &[&str] =
    &["Position", "XPos", "YPos", "ZPos", "TextureArchive", "TextureRecord", "FactionID", "Flags"];
const DOOR_KEYS: &[&str] = &["Position", "XPos", "YPos", "ZPos", "YRotation", "OpenRotation", "DoorModelIndex"];
const SECTION3_KEYS: &[&str] = &["XPos", "YPos", "ZPos"];
const BUILDING_KEYS: &[&str] = &["NameSeed", "FactionId", "Sector", "LocationId", "BuildingType", "Quality"];

/// `ROW_CODECS`' kinds: models, flats and people, doors, section 3, building data, ground tiles, ground scenery.
pub const ROW_KINDS: [&str; 7] = ["$m", "$f", "$d", "$3", "$b", "$t", "$g"];

fn put(o: &mut Map<String, Value>, k: &str, v: Option<&Value>) {
    // an undefined field is one JSON never writes
    if let Some(v) = v {
        o.insert(k.into(), v.clone());
    }
}

/// `ROW_CODECS[kind](row)`: one record from its row, or `None` for a kind that is not a row codec.
pub fn record_from_row(kind: &str, row: &Value) -> Option<Value> {
    let at = |i: usize| row.as_array().and_then(|r| r.get(i));
    let mut o = Map::new();
    match kind {
        "$m" => {
            o.insert("ModelId".into(), js::to_string(at(0)).into());
            for (k, key) in MODEL_KEYS[..5].iter().enumerate() {
                put(&mut o, key, at(k));
            }
            if js::length(Some(row)).unwrap_or(0.0) > 8.0 {
                let mask = crate::shared::to_i32(js::to_number(at(8)));
                let mut next = 9;
                for (k, key) in SCALE_KEYS.iter().enumerate() {
                    if mask & (1 << k) != 0 {
                        put(&mut o, key, at(next));
                        next += 1;
                    }
                }
            }
            for (k, key) in MODEL_KEYS[5..].iter().enumerate() {
                put(&mut o, key, at(5 + k));
            }
        }
        "$f" | "$d" | "$3" => {
            let keys = match kind {
                "$f" => FLAT_KEYS,
                "$d" => DOOR_KEYS,
                _ => SECTION3_KEYS,
            };
            for (k, key) in keys.iter().enumerate() {
                let v = at(k).filter(|v| !v.is_null()).cloned().unwrap_or(Value::from(0));
                o.insert((*key).into(), v);
            }
        }
        "$b" => {
            for (k, key) in BUILDING_KEYS.iter().enumerate() {
                put(&mut o, key, at(k));
            }
        }
        "$t" => {
            put(&mut o, "TileBitfield", at(0));
            put(&mut o, "TextureRecord", at(1));
            let one = |v: Option<&Value>| js::number(v) == Some(1.0);
            o.insert("IsRotated".into(), one(at(2)).into());
            o.insert("IsFlipped".into(), one(at(3)).into());
        }
        "$g" => {
            o.insert("TextureRecord".into(), row.clone());
        }
        _ => return None,
    }
    Some(Value::Object(o))
}

/// `runLength`: a number array as `[value, count, ...]`.
pub fn run_length(a: &[f64]) -> Vec<f64> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < a.len() {
        let mut j = i + 1;
        while j < a.len() && a[j] == a[i] {
            j += 1;
        }
        out.push(a[i]);
        out.push((j - i) as f64);
        i = j;
    }
    out
}

/// The player's classic data a pack is laid over.
pub trait ClassicSource {
    /// BLOCKS.BSA's name at `index`.
    fn block_name(&self, index: f64) -> Option<String>;
    /// The classic block's DFU JSON (`blockToDfuJson(readClassicBlock(index))`).
    fn block_json(&self, index: f64) -> Option<Value>;
    /// A classic location's name and DFU JSON (`locationToDfuJson`), from MAPS.BSA.
    fn location(&self, region: &Value, index: &Value) -> Option<(String, Value)>;
}

/// A pack opened (`openWorldDataPack`): its files rebuilt on demand.
pub struct WorldDataPack {
    pub vendor: Value,
    pub module: Value,
    files: Map<String, Value>,
    nodes: Vec<Value>,
    class_names: Option<Value>,
    base_targets: HashSet<String>,
    kept: HashMap<String, Value>,
    classic: HashMap<u64, Value>,
    classic_order: VecDeque<u64>,
}

fn parse_text(v: &Value) -> Result<Value, String> {
    match v {
        Value::String(s) => serde_json::from_str(s).map_err(|e| format!("world-data pack: {e}")),
        other => Ok(other.clone()),
    }
}

impl WorldDataPack {
    /// `openWorldDataPack`: refuses a pack of another format.
    pub fn open(pack: &Value) -> Result<WorldDataPack, String> {
        let vendor = pack.get("vendor").cloned().unwrap_or(Value::Null);
        if pack.get("format").and_then(Value::as_str) != Some(PACK_FORMAT) {
            let v = match &vendor {
                Value::Null => "?".to_string(),
                v => js::to_string(Some(v)),
            };
            return Err(format!("world-data pack: {v} is not {PACK_FORMAT}"));
        }
        let files = pack.get("files").and_then(Value::as_object).cloned().unwrap_or_default();
        let mut base_targets = HashSet::new();
        match pack.get("bases").and_then(Value::as_array) {
            Some(bases) => base_targets.extend(bases.iter().map(|b| js::to_string(Some(b)))),
            None => {
                for e in files.values() {
                    let base = parse_text(e).ok().and_then(|e| e.get(1).cloned());
                    if let Some(Value::Array(b)) = base {
                        if b.first().and_then(Value::as_str) == Some("f") {
                            base_targets.insert(js::to_string(b.get(1)));
                        }
                    }
                }
            }
        }
        Ok(WorldDataPack {
            vendor,
            module: pack.get("mod").cloned().unwrap_or(Value::Null),
            files,
            nodes: pack.get("nodes").and_then(Value::as_array).cloned().unwrap_or_default(),
            class_names: pack.get("classicNames").cloned().filter(|v| !v.is_null()),
            base_targets,
            kept: HashMap::new(),
            classic: HashMap::new(),
            classic_order: VecDeque::new(),
        })
    }

    fn vendor_text(&self) -> String {
        js::to_string(Some(&self.vendor))
    }

    /// Every file the pack rebuilds, in its order.
    pub fn names(&self) -> Vec<String> {
        js::keys(&self.files).into_iter().map(str::to_string).collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.files.contains_key(name)
    }

    fn entry(&self, name: &str) -> Result<Value, String> {
        parse_text(&self.files[name])
    }

    /// The canonical sha256 the author's file has.
    pub fn sha256_of(&self, name: &str) -> Option<Value> {
        self.has(name).then(|| self.entry(name).ok().and_then(|e| e.get(0).cloned()).unwrap_or(Value::Null))
    }

    /// A file's base: `['b', block, index]`, `['l', region, index, name]` or `['f', file]`.
    pub fn base_of(&self, name: &str) -> Option<Value> {
        self.has(name).then(|| self.entry(name).ok().and_then(|e| e.get(1).cloned()).unwrap_or(Value::Null))
    }

    /// Whether a file is kept rebuilt (another file's base).
    pub fn is_kept(&self, name: &str) -> bool {
        self.kept.contains_key(name)
    }

    /// Let go of what was rebuilt and read.
    pub fn release(&mut self) {
        self.kept.clear();
        self.classic.clear();
        self.classic_order.clear();
    }

    fn classic_block(&mut self, src: &dyn ClassicSource, index: &Value, want: Option<&Value>) -> Result<Value, String> {
        let want = want.filter(|w| js::truthy(Some(w))).map(|w| js::to_string(Some(w)));
        let i = js::to_number(Some(index));
        let it = js::to_string(Some(index));
        let key = i.to_bits();
        if let Some(j) = self.classic.get(&key) {
            if let Some(w) = want {
                let has = j.get("Name");
                if js::string(has) != Some(w.as_str()) {
                    let has = has.map_or("undefined".to_string(), |h| js::to_string(Some(h)));
                    return Err(format!(
                        "world-data pack: {} wants {w} at block {}, BLOCKS.BSA has {has}",
                        self.vendor_text(),
                        it
                    ));
                }
            }
            return Ok(j.clone());
        }
        let got = src.block_name(i);
        if let Some(w) = &want {
            if got.as_deref() != Some(w.as_str()) {
                let has = got.unwrap_or_else(|| "null".into());
                return Err(format!(
                    "world-data pack: {} wants {w} at block {}, BLOCKS.BSA has {has}",
                    self.vendor_text(),
                    it
                ));
            }
        }
        let j = src.block_json(i).ok_or_else(|| format!("world-data pack: block {it} did not read"))?;
        if self.classic.len() >= CLASSIC_KEPT {
            if let Some(old) = self.classic_order.pop_front() {
                self.classic.remove(&old);
            }
        }
        self.classic.insert(key, j.clone());
        self.classic_order.push_back(key);
        Ok(j)
    }

    fn node_at(&mut self, src: &dyn ClassicSource, id: Option<&Value>) -> Result<Value, String> {
        let n = js::to_number(id);
        let i = (n >= 0.0 && n < self.nodes.len() as f64 && n.fract() == 0.0).then_some(n as usize);
        let Some(i) = i else {
            return Err(format!(
                "world-data pack: {}: no node {}",
                self.vendor_text(),
                id.map_or("undefined".into(), |v| js::to_string(Some(v)))
            ));
        };
        let node = parse_text(&self.nodes[i])?;
        self.expand(src, &node)
    }

    /// A value with every reference expanded.
    fn expand(&mut self, src: &dyn ClassicSource, v: &Value) -> Result<Value, String> {
        match v {
            Value::Array(a) => Ok(Value::Array(a.iter().map(|x| self.expand(src, x)).collect::<Result<_, _>>()?)),
            Value::Object(m) => {
                let Some(k) = js::keys(m).into_iter().find(|k| k.starts_with('$') && *k != "$o").map(str::to_string)
                else {
                    let mut out = Map::new();
                    for k in js::keys(m) {
                        out.insert(k.to_string(), self.expand(src, &m[k])?);
                    }
                    return Ok(Value::Object(out));
                };
                let r = &m[&k];
                let node = match k.as_str() {
                    "$n" => self.node_at(src, Some(r))?,
                    "$c" => {
                        let (index, path) = (r.get(0).cloned().unwrap_or(Value::Null), r.get(1));
                        let want = self.class_names.as_ref().and_then(|c| child(c, &index)).cloned();
                        let block = self.classic_block(src, &index, want.as_ref())?;
                        let path: &[Value] = path.and_then(Value::as_array).map_or(&[], Vec::as_slice);
                        json_at(&block, path).cloned().ok_or_else(|| {
                            format!("world-data pack: {}: classic node {} not found", self.vendor_text(), stringify(r))
                        })?
                    }
                    "$r" => {
                        let runs: &[Value] = r.as_array().map_or(&[], Vec::as_slice);
                        let mut out = Vec::new();
                        for pair in runs.chunks(2) {
                            let count = js::to_number(pair.get(1));
                            let mut c = 0.0;
                            while c < count {
                                out.push(pair[0].clone());
                                c += 1.0;
                            }
                        }
                        Value::Array(out)
                    }
                    kind if ROW_KINDS.contains(&kind) => {
                        let rows: &[Value] = r.as_array().map_or(&[], Vec::as_slice);
                        let mut out = Vec::with_capacity(rows.len());
                        for row in rows {
                            out.push(match row {
                                Value::Array(_) | Value::Number(_) => record_from_row(kind, row).unwrap_or(Value::Null),
                                other => self.expand(src, other)?,
                            });
                        }
                        Value::Array(out)
                    }
                    _ => return Err(format!("world-data pack: {}: unknown reference {k}", self.vendor_text())),
                };
                match m.get("$o").filter(|o| js::truthy(Some(o))) {
                    Some(ops) => {
                        let ops = self.expand_ops(src, ops)?;
                        patch_json(&node, &ops, None)
                    }
                    None => Ok(node),
                }
            }
            _ => Ok(v.clone()),
        }
    }

    /// The ops with their values expanded, and every `sr` unrolled into element sets.
    fn expand_ops(&mut self, src: &dyn ClassicSource, ops: &Value) -> Result<Vec<Value>, String> {
        let mut out = Vec::new();
        for op in ops.as_array().map_or(&[][..], Vec::as_slice) {
            match op.get(0).and_then(Value::as_str) {
                Some("sr") => {
                    let path = op.get(1).and_then(Value::as_array).cloned().unwrap_or_default();
                    let runs: &[Value] = op.get(2).and_then(Value::as_array).map_or(&[], Vec::as_slice);
                    for pair in runs.chunks(2) {
                        let start = js::to_number(pair.first());
                        for (n, v) in
                            pair.get(1).and_then(Value::as_array).map_or(&[][..], Vec::as_slice).iter().enumerate()
                        {
                            let mut p = path.clone();
                            p.push(js::num(start + n as f64));
                            out.push(Value::Array(vec!["s".into(), Value::Array(p), v.clone()]));
                        }
                    }
                }
                Some(k @ ("s" | "i")) => {
                    let v = self.expand(src, op.get(2).unwrap_or(&Value::Null))?;
                    out.push(Value::Array(vec![k.into(), op.get(1).cloned().unwrap_or(Value::Null), v]));
                }
                _ => out.push(op.clone()),
            }
        }
        Ok(out)
    }

    fn base_json(
        &mut self,
        src: &dyn ClassicSource,
        name: &str,
        base: &Value,
        stack: &mut Vec<String>,
    ) -> Result<Value, String> {
        let vendor = self.vendor_text();
        let Value::Array(b) = base else { return Err(format!("world-data pack: {vendor}: {name} has no base")) };
        match b.first().and_then(Value::as_str) {
            Some("b") => self.classic_block(src, b.get(2).unwrap_or(&Value::Null), b.get(1)),
            Some("l") => {
                let (region, index) = (b.get(1).unwrap_or(&Value::Null), b.get(2).unwrap_or(&Value::Null));
                let at = format!("{}/{}", js::to_string(Some(region)), js::to_string(Some(index)));
                let (loc_name, json) = src
                    .location(region, index)
                    .ok_or_else(|| format!("world-data pack: {vendor}: {name}: location {at} did not read"))?;
                if let Some(want) = b.get(3) {
                    if js::string(Some(want)) != Some(loc_name.as_str()) {
                        let want = js::to_string(Some(want));
                        return Err(format!(
                            "world-data pack: {vendor}: {name} wants {want} at {at}, MAPS.BSA has {loc_name}"
                        ));
                    }
                }
                Ok(json)
            }
            Some("f") => self.rebuild_in(src, &js::to_string(b.get(1)), stack),
            _ => Err(format!("world-data pack: {vendor}: {name}: unknown base {}", stringify(base))),
        }
    }

    /// `rebuild`: the mod's file as the author shipped it.
    pub fn rebuild(&mut self, src: &dyn ClassicSource, name: &str) -> Result<Value, String> {
        self.rebuild_in(src, name, &mut Vec::new())
    }

    fn rebuild_in(&mut self, src: &dyn ClassicSource, name: &str, stack: &mut Vec<String>) -> Result<Value, String> {
        if let Some(k) = self.kept.get(name) {
            return Ok(k.clone());
        }
        if !self.has(name) {
            return Err(format!("world-data pack: {} has no {name}", self.vendor_text()));
        }
        if stack.iter().any(|n| n == name) {
            return Err(format!("world-data pack: {}: {name} is based on itself", self.vendor_text()));
        }
        stack.push(name.to_string());
        let e = self.entry(name)?;
        let base = e.get(1).cloned().unwrap_or(Value::Null);
        let start = self.base_json(src, name, &base, stack)?;
        let ops = self.expand_ops(src, e.get(2).unwrap_or(&Value::Null))?;
        let json = patch_json(&start, &ops, None)?;
        stack.pop();
        if self.base_targets.contains(name) {
            self.kept.insert(name.to_string(), json.clone());
        }
        Ok(json)
    }
}
