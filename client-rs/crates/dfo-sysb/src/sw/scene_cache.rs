//! The scene cache and the permanent set (src/systems/sceneCache.js, DFU's SerializableStateManager scene half):
//! what a left scene keeps (loot containers, doors, piles, torches, camps, decor), and the scenes kept for good (a
//! rented room, a house). Entries are the save's JSON; every entry is copied to its canonical shape on the way in.

use serde_json::{json, Map, Value};

/// `interiorSceneName(mapId, buildingKey)`.
pub fn interior_scene_name(map_id: &Value, building_key: &Value) -> String {
    use crate::js::value_to_string as s;
    format!("DaggerfallInterior [MapID={}, BuildingKey={}]", s(map_id), s(building_key))
}

/// `worldSceneName(x, y)`: keyed by world map pixel, so a pixel past the Bay names its own scene.
pub fn world_scene_name(x: &Value, y: &Value) -> String {
    use crate::js::value_to_string as s;
    format!("DaggerfallWorld [mapX={}, mapY={}]", s(x), s(y))
}

/// `layoutSceneName(sceneName, layout)`: a scene's visit under another town layout.
pub fn layout_scene_name(scene: &str, layout: Option<&str>) -> String {
    format!("{scene}|{}", layout.filter(|l| !l.is_empty()).unwrap_or("classic"))
}

/// LOOT_CONTAINER_TYPES.CorpseMarker: a body is never kept past a session's start.
pub const CORPSE_MARKER: f64 = 2.0;

fn list(d: &Value, k: &str) -> Vec<Value> {
    d.get(k).and_then(Value::as_array).cloned().unwrap_or_default()
}
fn obj(d: &Value, k: &str) -> Map<String, Value> {
    d.get(k).and_then(Value::as_object).cloned().unwrap_or_default()
}
/// `{ ...x, [k]: [...(x[k] ?? [])] }`: the field as a list (a string or another iterable spread is the JS's own
/// failure; a missing one is []).
fn with_list(mut x: Value, k: &str) -> Value {
    let l = Value::Array(list(&x, k));
    if let Some(o) = x.as_object_mut() {
        o.insert(k.into(), l);
    }
    x
}
fn nullish(d: &Value, k: &str) -> Value {
    d.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(Value::Null)
}

/// `copySceneEntry(d)`: the entry in its canonical shape.
pub fn copy_scene_entry(d: &Value) -> Value {
    let piles: Vec<Value> =
        list(d, "droppedPiles").into_iter().map(|p| with_list(with_list(p, "pos"), "items")).collect();
    let torches: Vec<Value> = list(d, "droppedTorches").into_iter().map(|t| with_list(t, "position")).collect();
    let camps: Vec<Value> = list(d, "camps").into_iter().map(|c| with_list(c, "pos")).collect();
    let decor: Vec<Value> = list(d, "decor")
        .into_iter()
        .map(|p| {
            let flat = if crate::js::truthy(p.get("flat")) { Value::Array(list(&p, "flat")) } else { Value::Null };
            let light =
                if crate::js::truthy(p.get("light")) { with_list(p["light"].clone(), "color") } else { Value::Null };
            let mut p = with_list(with_list(p, "pos"), "rot");
            if let Some(o) = p.as_object_mut() {
                o.insert("flat".into(), flat);
                o.insert("light".into(), light);
            }
            p
        })
        .collect();
    let decor_items: Map<String, Value> = obj(d, "decorItems")
        .into_iter()
        .map(|(id, l)| (id, Value::Array(l.as_array().cloned().unwrap_or_default())))
        .collect();
    let hidden: Vec<Value> = list(d, "hiddenBase").into_iter().filter(Value::is_string).collect();
    let shelves: Map<String, Value> = obj(d, "guildShelves")
        .into_iter()
        .filter(|(_, s)| s.get("day").and_then(Value::as_f64).is_some() && s.get("items").is_some_and(Value::is_array))
        .map(|(k, s)| (k, json!({ "day": s["day"], "items": s["items"] })))
        .collect();
    let mut out = json!({
        "lootContainers": list(d, "lootContainers"), "actionDoors": list(d, "actionDoors"), "droppedPiles": piles,
        "droppedTorches": torches, "camps": camps, "decor": decor, "decorItems": decor_items, "decorOwn": obj(d, "decorOwn"),
        "hiddenBase": hidden, "guildShelves": shelves, "frame": nullish(d, "frame"), "terrainScale": nullish(d, "terrainScale"),
        "groundFrame": nullish(d, "groundFrame"),
    });
    if let Some(l) = d.get("layout").and_then(Value::as_str).filter(|l| !l.is_empty()) {
        out["layout"] = json!(l);
    }
    out
}

/// The cache (`createSceneCache()`): scenes by name in insertion order, and the permanent set.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneCache {
    scenes: Vec<(String, Value)>,
    permanent: Vec<String>,
}

impl SceneCache {
    fn at(&self, name: &str) -> Option<usize> {
        self.scenes.iter().position(|(n, _)| n == name)
    }
    fn set(&mut self, name: &str, v: Value) {
        match self.at(name) {
            Some(i) => self.scenes[i].1 = v,
            None => self.scenes.push((name.to_string(), v)),
        }
    }
    fn add_permanent(&mut self, name: &str) {
        if !self.permanent.iter().any(|n| n == name) {
            self.permanent.push(name.to_string());
        }
    }
    /// The scene entry kept under `name`.
    pub fn get(&self, name: &str) -> Option<&Value> {
        self.at(name).map(|i| &self.scenes[i].1)
    }
    /// The scenes' names, in order.
    pub fn names(&self) -> Vec<&str> {
        self.scenes.iter().map(|(n, _)| n.as_str()).collect()
    }
    /// `addPermanentScene`.
    pub fn add_permanent_scene(&mut self, name: &str) {
        self.add_permanent(name);
    }
    /// `containsPermanentScene`.
    pub fn contains_permanent_scene(&self, name: &str) -> bool {
        self.permanent.iter().any(|n| n == name)
    }
    /// `removePermanentScene`: and its other layouts' visits.
    pub fn remove_permanent_scene(&mut self, name: &str) {
        let pre = format!("{name}|");
        self.permanent.retain(|n| n != name && !n.starts_with(&pre));
    }
    /// The permanent set, in order.
    pub fn permanent(&self) -> &[String] {
        &self.permanent
    }
    /// `cacheScene(cache, sceneName, entry)`.
    pub fn cache_scene(&mut self, name: &str, entry: &Value) {
        self.set(name, copy_scene_entry(entry));
    }
    /// `restoreCachedScene`: the entry, taken out.
    pub fn restore_cached_scene(&mut self, name: &str) -> Option<Value> {
        self.at(name).map(|i| self.scenes.remove(i).1)
    }
    /// `foldLayoutCopies(cache, sceneName)`: a scene's other layouts' visits folded into its own. Answers how many.
    pub fn fold_layout_copies(&mut self, name: &str) -> usize {
        let pre = format!("{name}|");
        let copies: Vec<String> =
            self.scenes.iter().filter(|(n, _)| n.starts_with(&pre)).map(|(n, _)| n.clone()).collect();
        self.permanent.retain(|k| !k.starts_with(&pre));
        if copies.is_empty() {
            return 0;
        }
        let mut base = copy_scene_entry(self.get(name).unwrap_or(&json!({})));
        for n in &copies {
            let c = copy_scene_entry(self.get(n).unwrap_or(&Value::Null));
            if let Some(i) = self.at(n) {
                self.scenes.remove(i);
            }
            fold_into(&mut base, &c);
        }
        self.set(name, base);
        copies.len()
    }
    /// `takeSceneDecor`: the scene's decor, taken out.
    pub fn take_scene_decor(&mut self, name: &str) -> Vec<Value> {
        let Some(i) = self.at(name) else { return Vec::new() };
        let d = &mut self.scenes[i].1;
        match d.get_mut("decor") {
            Some(Value::Array(l)) if !l.is_empty() => std::mem::take(l),
            _ => Vec::new(),
        }
    }
    /// `clearSceneHidden`: how many hidden pieces it held.
    pub fn clear_scene_hidden(&mut self, name: &str) -> usize {
        let Some(i) = self.at(name) else { return 0 };
        let d = &mut self.scenes[i].1;
        let n = d.get("hiddenBase").and_then(Value::as_array).map_or(0, Vec::len);
        d["hiddenBase"] = json!([]);
        n
    }
    /// `takeSceneOwn`: the decor's own pieces, taken out.
    pub fn take_scene_own(&mut self, name: &str) -> Vec<Value> {
        let Some(i) = self.at(name) else { return Vec::new() };
        let d = &mut self.scenes[i].1;
        let items =
            d.get("decorOwn").and_then(Value::as_object).map(|o| o.values().cloned().collect()).unwrap_or_default();
        d["decorOwn"] = json!({});
        items
    }
    /// `clearSceneCache(cache, { start })`: a session's start forgets all; else only the permanent scenes stay,
    /// their bodies dropped.
    pub fn clear_scene_cache(&mut self, start: bool) {
        if start {
            self.scenes.clear();
            self.permanent.clear();
            return;
        }
        let mut kept = Vec::new();
        for name in &self.permanent {
            let Some(d) = self.get(name) else { continue };
            let mut d = d.clone();
            drop_bodies(&mut d);
            kept.push((name.clone(), d));
        }
        self.scenes = kept;
    }
    /// `graftPermanentScene(cache, snap, sceneName)`: a snapshot's entries of this scene (and its layouts' visits)
    /// grafted in as permanent, bodies dropped. Answers how many.
    pub fn graft_permanent_scene(&mut self, snap: &Value, name: &str) -> usize {
        let pre = format!("{name}|");
        let mut n = 0;
        for e in snap.get("scenes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let s = e.get("sceneName").filter(|v| !v.is_null()).map_or_else(String::new, crate::js::value_to_string);
            if s != name && !s.starts_with(&pre) {
                continue;
            }
            let mut d = copy_scene_entry(e);
            drop_bodies(&mut d);
            self.set(&s, d);
            self.add_permanent(&s);
            n += 1;
        }
        self.add_permanent(name);
        n
    }
    /// `snapshotSceneCache(cache)`: `{ permanentScenes, scenes: [{ sceneName, ...entry }] }`.
    pub fn snapshot(&self) -> Value {
        let scenes: Vec<Value> = self
            .scenes
            .iter()
            .map(|(n, d)| {
                let mut o = Map::new();
                o.insert("sceneName".into(), json!(n));
                if let Value::Object(e) = copy_scene_entry(d) {
                    o.extend(e);
                }
                Value::Object(o)
            })
            .collect();
        json!({ "permanentScenes": self.permanent, "scenes": scenes })
    }
    /// `restoreSceneCache(cache, snap)`.
    pub fn restore(snap: &Value) -> SceneCache {
        let mut c = SceneCache::default();
        for e in snap.get("scenes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            let name = e.get("sceneName").map_or_else(|| "undefined".into(), crate::js::value_to_string);
            c.set(&name, copy_scene_entry(e));
        }
        for p in snap.get("permanentScenes").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default() {
            c.add_permanent(&crate::js::value_to_string(p));
        }
        c
    }
}

fn drop_bodies(d: &mut Value) {
    if let Some(Value::Array(l)) = d.get_mut("lootContainers") {
        l.retain(|c| c.get("containerType").and_then(Value::as_f64) != Some(CORPSE_MARKER));
    }
}

/// One copy folded into the base: decor of its own (and what it holds), its own pieces, piles, torches, camps,
/// hidden keys.
fn fold_into(base: &mut Value, c: &Value) {
    // a Set of the ids as they are (1 and "1" differ), and the added ones by their string, as the JS keys them
    let id = |p: &Value| p.get("id").cloned().unwrap_or(Value::Null);
    let mut ids: Vec<Value> = base["decor"].as_array().map(|l| l.iter().map(id).collect()).unwrap_or_default();
    let mut added: Vec<String> = Vec::new();
    for pc in c["decor"].as_array().cloned().unwrap_or_default() {
        let k = id(&pc);
        if !ids.contains(&k) {
            added.push(crate::js::value_to_string(&k));
            ids.push(k);
            if let Some(l) = base["decor"].as_array_mut() {
                l.push(pc);
            }
        }
    }
    for (id, l) in c["decorItems"].as_object().cloned().unwrap_or_default() {
        if added.contains(&id) {
            base["decorItems"][&id] = l;
        }
    }
    for (id, it) in c["decorOwn"].as_object().cloned().unwrap_or_default() {
        if base["decorOwn"].get(&id).is_none() {
            base["decorOwn"][&id] = it;
        }
    }
    for k in ["droppedPiles", "droppedTorches", "camps"] {
        let more = c[k].as_array().cloned().unwrap_or_default();
        if let Some(l) = base[k].as_array_mut() {
            l.extend(more);
        }
    }
    for h in c["hiddenBase"].as_array().cloned().unwrap_or_default() {
        if let Some(l) = base["hiddenBase"].as_array_mut() {
            if !l.contains(&h) {
                l.push(h);
            }
        }
    }
}
