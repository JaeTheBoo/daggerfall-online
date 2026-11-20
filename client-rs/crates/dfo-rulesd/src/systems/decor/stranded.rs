//! `src/systems/decor/homeStranded.js`: goods an older pour left in a home's scene with no piece standing to hold
//! them - kept across a world move, brought into the home's chest when the owner walks in, and the cache's copies
//! dropped when the service takes them. The line said is dfo-tail `decor::furnish::stranded_back_line`.

use std::collections::HashSet;

use serde_json::Value;

use crate::js;

/// The scene cache's half this reads: the scenes by name (in the JS Map's order) and the names kept for good.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StrandCache {
    pub scenes: Vec<(String, Value)>,
    pub permanent: HashSet<String>,
}

impl StrandCache {
    fn get(&self, name: &str) -> Option<&Value> {
        self.scenes.iter().find(|(n, _)| n == name).map(|(_, e)| e)
    }
    fn get_mut(&mut self, name: &str) -> Option<&mut Value> {
        self.scenes.iter_mut().find(|(n, _)| n == name).map(|(_, e)| e)
    }
}

/// A uid as a Set holds it (`it?.uid` truthy), told apart by its kind.
pub fn uid_key(it: &Value) -> Option<String> {
    let u = it.get("uid")?;
    js::truthy(Some(u)).then(|| match u {
        Value::String(s) => format!("s{s}"),
        v => format!("v{}", js::value_to_string(v)),
    })
}

fn scene_name(map_id: f64, key: f64) -> String {
    format!("DaggerfallInterior [MapID={}, BuildingKey={}]", js::number_to_string(map_id), js::number_to_string(key))
}
/// `buildingScenes(mapId, buildingKey)`: the map id signed and not.
fn building_scenes(map_id: f64, key: f64) -> Vec<String> {
    let a = scene_name(f64::from(js::to_uint32(map_id)), key);
    let b = scene_name(f64::from(js::to_int32(map_id)), key);
    if a == b {
        vec![a]
    } else {
        vec![a, b]
    }
}

fn decor_items(entry: &Value) -> Option<&serde_json::Map<String, Value>> {
    entry.get("decorItems").and_then(Value::as_object)
}

/// `strandedIds(entry)`: the pieces whose goods the scene holds with no piece of that id standing.
pub fn stranded_ids(entry: Option<&Value>) -> Vec<String> {
    let standing: Vec<&Value> = entry
        .and_then(|e| e.get("decor"))
        .and_then(Value::as_array)
        .map(|d| d.iter().filter_map(|p| p.get("id")).collect())
        .unwrap_or_default();
    let Some(items) = entry.and_then(decor_items) else { return Vec::new() };
    js::js_key_order(items)
        .into_iter()
        .filter(|id| !standing.iter().any(|s| s.as_str() == Some(id.as_str())))
        .filter(|id| items[id.as_str()].as_array().is_some_and(|l| !l.is_empty()))
        .cloned()
        .collect()
}

fn stranded_scenes(cache: &StrandCache, map_id: f64, key: f64) -> Vec<(String, Vec<String>)> {
    building_scenes(map_id, key)
        .into_iter()
        .filter_map(|name| {
            let ids = stranded_ids(cache.get(&name));
            (!ids.is_empty()).then_some((name, ids))
        })
        .collect()
}

/// `keepStrandedHomes(cache, held)`: each held home's scenes with stranded goods made permanent; the names made so.
pub fn keep_stranded_homes(cache: &mut StrandCache, held: &Value) -> Vec<String> {
    let mut kept = Vec::new();
    for home in held.as_array().map_or(&[][..], Vec::as_slice) {
        let map_id = js::to_number(home.get("mapId"));
        let key = js::to_number(home.get("buildingKey"));
        for (name, _) in stranded_scenes(cache, map_id, key) {
            if cache.permanent.insert(name.clone()) {
                kept.push(name);
            }
        }
    }
    kept
}

fn uids_outside(cache: &StrandCache, skip: &[String]) -> HashSet<String> {
    let mut uids = HashSet::new();
    for (name, entry) in &cache.scenes {
        if skip.contains(name) {
            continue;
        }
        for list in decor_items(entry).into_iter().flat_map(|m| m.values()) {
            uids.extend(list.as_array().into_iter().flatten().filter_map(uid_key));
        }
        if let Some(own) = entry.get("decorOwn").and_then(Value::as_object) {
            uids.extend(own.values().filter_map(uid_key));
        }
    }
    uids
}

/// `emptyEntry(entry)`: no list or record left in it.
fn empty_entry(entry: &Value) -> bool {
    entry.as_object().is_none_or(|o| {
        o.values().all(|v| match v {
            Value::Array(a) => a.is_empty(),
            Value::Object(m) => m.is_empty(),
            _ => true,
        })
    })
}

/// `bringStrandedHome(cache, home, room)`: the stranded goods of the room's private chests (`storage`, less those the
/// service `shared`) put into the chest's live list (`chests`, by piece id; a missing one is made), none a second
/// time by uid. Answers the items moved.
pub fn bring_stranded_home(
    cache: &mut StrandCache,
    map_id: f64,
    building_key: f64,
    storage: &[String],
    shared: &HashSet<String>,
    chests: &mut Vec<(String, Vec<Value>)>,
    carried: &[Value],
) -> Vec<Value> {
    let scenes = stranded_scenes(cache, map_id, building_key);
    if scenes.is_empty() {
        return Vec::new();
    }
    let names: Vec<String> = scenes.iter().map(|(n, _)| n.clone()).collect();
    let mut held = uids_outside(cache, &names);
    held.extend(carried.iter().filter_map(uid_key));
    let mut moved = Vec::new();
    for (name, ids) in scenes {
        let Some(entry) = cache.get_mut(&name) else { continue };
        for id in ids {
            if !storage.contains(&id) || shared.contains(&id) {
                continue;
            }
            let at = match chests.iter().position(|(c, _)| *c == id) {
                Some(i) => i,
                None => {
                    chests.push((id.clone(), Vec::new()));
                    chests.len() - 1
                }
            };
            let list = &mut chests[at].1;
            held.extend(list.iter().filter_map(uid_key));
            let Some(items) = entry.get_mut("decorItems").and_then(Value::as_object_mut) else { continue };
            for it in items.shift_remove(&id).and_then(|v| v.as_array().cloned()).unwrap_or_default() {
                if let Some(k) = uid_key(&it) {
                    if !held.insert(k) {
                        continue;
                    }
                }
                list.push(it.clone());
                moved.push(it);
            }
        }
        if empty_entry(entry) {
            cache.scenes.retain(|(n, _)| *n != name);
        }
    }
    moved
}

/// `dropGhosts(cache, id, uids)`: the cache's copies of a chest's goods dropped - those of `uids` (by [`uid_key`]),
/// or all for None.
pub fn drop_ghosts(cache: &mut StrandCache, id: &str, uids: Option<&HashSet<String>>) {
    for (_, entry) in cache.scenes.iter_mut() {
        let Some(items) = entry.get_mut("decorItems").and_then(Value::as_object_mut) else { continue };
        let Some(list) = items.get(id).and_then(Value::as_array) else { continue };
        let kept: Vec<Value> = match uids {
            Some(u) => list.iter().filter(|it| uid_key(it).is_none_or(|k| !u.contains(&k))).cloned().collect(),
            None => Vec::new(),
        };
        if kept.is_empty() {
            items.shift_remove(id);
        } else {
            items.insert(id.to_string(), Value::Array(kept));
        }
    }
}
