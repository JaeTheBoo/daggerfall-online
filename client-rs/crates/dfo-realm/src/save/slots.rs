//! The save slots (`src/systems/save/saveSlots.js`, DFU's SaveLoadManager slot half): a slot is three keys of the
//! player's storage (the envelope, the SaveInfo card, the screenshot), and a slot is real only with a readable card.
//! Saving to an existing (character, name) overwrites its slot; a new pair takes the first free key.
//!
//! Not ported: the save/load listeners (the host's wiring) and the canvas screenshot capture (drawing).
//!
//! Full paths of the JS this module ports (in part): `src/systems/characterId.js`.

use super::{QUICKSAVE_KEY, SAVE_VERSION};
use crate::js::{is_integer, to_number, truthy};
use serde_json::{json, Map, Value};

/// `src/systems/characterId.js SAVE_DATA_PREFIX`.
pub const SAVE_DATA_PREFIX: &str = "dagger.save.";
/// `src/systems/characterId.js SAVE_INFO_PREFIX`.
pub const SAVE_INFO_PREFIX: &str = "dagger.saveinfo.";
/// `src/systems/characterId.js SAVE_SHOT_PREFIX`.
pub const SAVE_SHOT_PREFIX: &str = "dagger.saveshot.";
/// `src/systems/save/saveSlots.js QUICK_SAVE_NAME`.
pub const QUICK_SAVE_NAME: &str = "QuickSave";
/// `src/systems/save/saveSlots.js SCREENSHOT_W`.
pub const SCREENSHOT_W: u32 = 320;
/// `src/systems/save/saveSlots.js SCREENSHOT_H`.
pub const SCREENSHOT_H: u32 = 200;

/// The player's key-value storage (`appStorage()`: localStorage's surface). `set_item` answers false when the write
/// is refused (a full quota).
pub trait Storage {
    /// Every key, in the storage's own order (`key(i)` for `i < length`).
    fn keys(&self) -> Vec<String>;
    fn get_item(&self, key: &str) -> Option<String>;
    fn set_item(&mut self, key: &str, value: &str) -> bool;
    fn remove_item(&mut self, key: &str);
}

/// A storage in memory, keys in insertion order, with an optional quota on the total characters held.
#[derive(Clone, Debug, Default)]
pub struct MemStorage {
    /// The JS record's `items`.
    pub items: Vec<(String, String)>,
    /// The most characters (keys and values, UTF-16 units) it holds; `None` for no limit.
    pub quota: Option<usize>,
}

impl MemStorage {
    fn used(&self) -> usize {
        self.items.iter().map(|(k, v)| crate::js::utf16_len(k) + crate::js::utf16_len(v)).sum()
    }
}

impl Storage for MemStorage {
    fn keys(&self) -> Vec<String> {
        self.items.iter().map(|(k, _)| k.clone()).collect()
    }
    fn get_item(&self, key: &str) -> Option<String> {
        self.items.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }
    fn set_item(&mut self, key: &str, value: &str) -> bool {
        let old = self.get_item(key).map_or(0, |v| crate::js::utf16_len(key) + crate::js::utf16_len(&v));
        let new = crate::js::utf16_len(key) + crate::js::utf16_len(value);
        if self.quota.is_some_and(|q| self.used() - old + new > q) {
            return false;
        }
        match self.items.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = value.to_string(),
            None => self.items.push((key.to_string(), value.to_string())),
        }
        true
    }
    fn remove_item(&mut self, key: &str) {
        self.items.retain(|(k, _)| k != key);
    }
}

/// `JSON.parse` that answers `None` for bad text.
fn parse(raw: Option<String>) -> Option<Value> {
    raw.and_then(|r| serde_json::from_str::<Value>(&r).ok())
}

/// A SaveInfo card as read (`parseInfo`): any JSON a key held, `null` and bad text read as none.
fn parse_info(raw: Option<String>) -> Option<Value> {
    parse(raw).filter(|v| truthy(Some(v)))
}

/// The slot index a key ends in, by `Number(...)` and int.TryParse's gate.
fn key_index(k: &str, prefix: &str) -> Option<u64> {
    let rest = k.strip_prefix(prefix)?;
    let n = crate::js::string_to_number(rest);
    (is_integer(n) && n >= 0.0).then_some(n as u64)
}

/// `src/systems/save/saveSlots.js enumerateSaves`: every slot's card by key (in the storage's order) and each character's keys.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Enumerated {
    /// The JS record's `info`.
    pub info: Vec<(u64, Value)>,
    /// The JS record's `characterSaves`.
    pub character_saves: Vec<(String, Vec<u64>)>,
}

/// `src/systems/save/saveSlots.js enumerateSaves`: runs the legacy migration first, then reads every card that parses.
pub fn enumerate_saves(storage: &mut dyn Storage, build_tag: &str) -> Enumerated {
    let mut out = Enumerated::default();
    migrate_legacy_quicksave(storage, build_tag);
    for k in storage.keys() {
        let Some(key) = key_index(&k, SAVE_INFO_PREFIX) else { continue };
        let Some(info) = parse_info(storage.get_item(&k)) else { continue };
        // a Map keyed by number: a key seen again (e.g. "1" and "01") keeps its first place, takes the last card
        match out.info.iter_mut().find(|(i, _)| *i == key) {
            Some(e) => e.1 = info.clone(),
            None => out.info.push((key, info.clone())),
        }
        let name = match info.get("characterName") {
            None | Some(Value::Null) => String::new(),
            v => crate::js::to_js_string(v),
        };
        match out.character_saves.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1.push(key),
            None => out.character_saves.push((name, vec![key])),
        }
    }
    out
}

/// `src/systems/save/saveSlots.js migrateLegacyQuicksave`: the retired `dagger.quicksave` becomes a "QuickSave" slot, written and
/// verified before the old key goes. Answers whether it moved.
pub fn migrate_legacy_quicksave(storage: &mut dyn Storage, build_tag: &str) -> bool {
    let Some(raw) = storage.get_item(QUICKSAVE_KEY).filter(|r| !r.is_empty()) else { return false };
    let Some(snap) = parse(Some(raw.clone())).filter(|v| truthy(Some(v))) else {
        storage.remove_item(QUICKSAVE_KEY);
        return false;
    };
    let key = first_free_key(storage);
    let or = |k: &str, d: Value| snap.get(k).filter(|v| !v.is_null()).cloned().unwrap_or(d);
    let info = json!({
        "saveVersion": or("v", json!(0)),
        "saveName": QUICK_SAVE_NAME,
        "characterName": or("name", json!("")),
        "dateAndTime": { "gameTime": or("classicMinutes", json!(0)), "realTime": 0 },
        "dfuVersion": build_tag,
    });
    let data_key = format!("{SAVE_DATA_PREFIX}{key}");
    if !storage.set_item(&data_key, &raw)
        || !storage.set_item(&format!("{SAVE_INFO_PREFIX}{key}"), &crate::js::stringify(&info))
    {
        return false;
    }
    if storage.get_item(&data_key).as_deref() != Some(raw.as_str()) {
        return false;
    }
    storage.remove_item(QUICKSAVE_KEY);
    true
}

/// `src/systems/save/saveSlots.js firstFreeKey`: the first integer from 0 no data or info key holds.
pub fn first_free_key(storage: &dyn Storage) -> u64 {
    let mut taken = std::collections::HashSet::new();
    for k in storage.keys() {
        for p in [SAVE_DATA_PREFIX, SAVE_INFO_PREFIX] {
            if let Some(i) = key_index(&k, p) {
                taken.insert(i);
            }
        }
    }
    (0..).find(|k| !taken.contains(k)).unwrap_or(0)
}

/// `src/systems/save/saveSlots.js saveInfoOf`: the card, or none.
pub fn save_info_of(key: u64, storage: &dyn Storage) -> Option<Value> {
    parse_info(storage.get_item(&format!("{SAVE_INFO_PREFIX}{key}")))
}

/// `src/systems/save/saveSlots.js saveKeysOfCharacter`.
pub fn save_keys_of_character(name: &str, storage: &mut dyn Storage, build_tag: &str) -> Vec<u64> {
    enumerate_saves(storage, build_tag).character_saves.into_iter().find(|(n, _)| n == name).map_or(vec![], |e| e.1)
}

/// `src/systems/save/saveSlots.js characterNames`.
pub fn character_names(storage: &mut dyn Storage, build_tag: &str) -> Vec<String> {
    enumerate_saves(storage, build_tag).character_saves.into_iter().map(|e| e.0).collect()
}

/// `src/systems/save/saveSlots.js findSave`: by (characterId, saveName) when an id is given, else (characterName, saveName); -1 absent.
pub fn find_save(
    character_name: &Value,
    save_name: &Value,
    storage: &mut dyn Storage,
    character_id: Option<&str>,
    build_tag: &str,
) -> i64 {
    for (key, info) in enumerate_saves(storage, build_tag).info {
        if !strict(info.get("saveName"), Some(save_name)) {
            continue;
        }
        let hit = match character_id.filter(|i| !i.is_empty()) {
            Some(id) => info.get("characterId").and_then(Value::as_str) == Some(id),
            None => strict(info.get("characterName"), Some(character_name)),
        };
        if hit {
            return key as i64;
        }
    }
    -1
}

/// JS `===` over two JSON values (`None` is `undefined`; objects only equal themselves, so never here).
fn strict(a: Option<&Value>, b: Option<&Value>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(Value::Null), Some(Value::Null)) => true,
        (Some(Value::Bool(x)), Some(Value::Bool(y))) => x == y,
        (Some(Value::Number(x)), Some(Value::Number(y))) => x.as_f64() == y.as_f64(),
        (Some(Value::String(x)), Some(Value::String(y))) => x == y,
        _ => false,
    }
}

/// A card's `dateAndTime?.realTime ?? 0` as the comparisons read it (a string compares by its number).
fn real_time(info: &Value) -> f64 {
    match info.pointer("/dateAndTime/realTime") {
        None | Some(Value::Null) => 0.0,
        v => to_number(v),
    }
}

/// `src/systems/save/saveSlots.js findMostRecentSave`: the largest realTime, -1 with no saves.
pub fn find_most_recent_save(storage: &mut dyn Storage, build_tag: &str) -> i64 {
    let mut best = -1.0;
    let mut key = -1;
    for (k, info) in enumerate_saves(storage, build_tag).info {
        let t = real_time(&info);
        if t > best {
            best = t;
            key = k as i64;
        }
    }
    key
}

/// `src/systems/save/saveSlots.js saveSlot`'s answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Saved {
    /// The JS record's `ok`.
    pub ok: bool,
    /// The JS record's `key`.
    pub key: i64,
}

/// `src/systems/save/saveSlots.js saveSlot`: overwrite the character's save of that name, else the first free key; the card is written
/// last. A refused write rolls every key back (shrinking ones first) and answers `ok: false`.
pub fn save_slot(
    storage: &mut dyn Storage,
    character_name: &Value,
    save_name: &Value,
    snap: &Value,
    screenshot: Option<&str>,
    now: f64,
    build_tag: &str,
) -> Saved {
    if !truthy(Some(snap)) {
        return Saved { ok: false, key: -1 };
    }
    let character_id = snap.get("characterId").and_then(Value::as_str).filter(|s| !s.is_empty());
    let mut key = find_save(character_name, save_name, storage, character_id, build_tag);
    if key == -1 {
        key = first_free_key(storage) as i64;
    }
    let mut info = Map::new();
    info.insert("saveVersion".into(), snap.get("v").filter(|v| !v.is_null()).cloned().unwrap_or(json!(SAVE_VERSION)));
    info.insert("saveName".into(), save_name.clone());
    info.insert("characterName".into(), character_name.clone());
    info.insert("characterId".into(), character_id.map_or(Value::Null, |s| json!(s)));
    let minutes = match snap.get("classicMinutes") {
        None | Some(Value::Null) => 0.0,
        v => to_number(v),
    };
    info.insert(
        "dateAndTime".into(),
        json!({ "gameTime": crate::js::num(minutes.floor()), "realTime": crate::js::num(now) }),
    );
    info.insert("dfuVersion".into(), json!(build_tag));
    let payload = crate::js::stringify(snap);
    let metadata = crate::js::stringify(&Value::Object(info));
    let names = [SAVE_DATA_PREFIX, SAVE_SHOT_PREFIX, SAVE_INFO_PREFIX].map(|p| format!("{p}{key}"));
    let previous: Vec<(String, Option<String>)> = names.iter().map(|n| (n.clone(), storage.get_item(n))).collect();
    let wrote = storage.set_item(&names[0], &payload)
        && match screenshot.filter(|s| !s.is_empty()) {
            Some(s) => storage.set_item(&names[1], s),
            None => {
                storage.remove_item(&names[1]);
                true
            }
        }
        && storage.set_item(&names[2], &metadata);
    if wrote {
        return Saved { ok: true, key };
    }
    for expanding in [false, true] {
        for (name, value) in &previous {
            let current = storage.get_item(name);
            let len = |v: &Option<String>| v.as_deref().map_or(0, crate::js::utf16_len);
            if current == *value || (len(value) > len(&current)) != expanding {
                continue;
            }
            match value {
                None => storage.remove_item(name),
                Some(v) => {
                    storage.set_item(name, v);
                }
            }
        }
    }
    Saved { ok: false, key }
}

/// `src/systems/save/saveSlots.js loadSlot`: a slot's envelope, or none.
pub fn load_slot(key: u64, storage: &dyn Storage) -> Option<Value> {
    parse(storage.get_item(&format!("{SAVE_DATA_PREFIX}{key}"))).filter(|v| !v.is_null())
}

/// `src/systems/save/saveSlots.js restorableSlot`: the envelope when this build can restore it (`v === SAVE_VERSION`).
pub fn restorable_slot(key: u64, storage: &dyn Storage) -> Option<Value> {
    load_slot(key, storage)
        .filter(|s| truthy(Some(s)) && s.get("v").and_then(Value::as_f64) == Some(SAVE_VERSION as f64))
}

/// A restorable slot (`{ key, info, snap }`).
#[derive(Clone, Debug, PartialEq)]
pub struct Restorable {
    /// The JS record's `key`.
    pub key: u64,
    /// The JS record's `info`.
    pub info: Value,
    /// The JS record's `snap`.
    pub snap: Value,
}

/// The cards most recent first; a stable sort, so equal stamps keep the storage's order.
fn slots_by_recency(storage: &mut dyn Storage, build_tag: &str) -> Vec<(u64, Value)> {
    let mut all = enumerate_saves(storage, build_tag).info;
    // JS's comparator `b - a` with NaN answers 0 ("equal"), not a total order, which `sort_by` may panic on; a stable
    // insertion sort takes any comparator
    for i in 1..all.len() {
        let mut j = i;
        while j > 0 && real_time(&all[j].1) > real_time(&all[j - 1].1) {
            all.swap(j, j - 1);
            j -= 1;
        }
    }
    all
}

/// `src/systems/save/saveSlots.js restorableSaves`: every slot this build can restore, most recent first.
pub fn restorable_saves(storage: &mut dyn Storage, build_tag: &str) -> Vec<Restorable> {
    slots_by_recency(storage, build_tag)
        .into_iter()
        .filter_map(|(key, info)| restorable_slot(key, storage).map(|snap| Restorable { key, info, snap }))
        .collect()
}

/// `src/systems/save/saveSlots.js firstRestorable`: the most recent restorable slot `accept` takes.
pub fn first_restorable(
    storage: &mut dyn Storage,
    build_tag: &str,
    accept: &dyn Fn(&Restorable) -> bool,
) -> Option<Restorable> {
    for (key, info) in slots_by_recency(storage, build_tag) {
        if let Some(snap) = restorable_slot(key, storage) {
            let r = Restorable { key, info, snap };
            if accept(&r) {
                return Some(r);
            }
        }
    }
    None
}

/// `src/systems/save/saveSlots.js mostRecentRestorable`: `(key, snap)`.
pub fn most_recent_restorable(storage: &mut dyn Storage, build_tag: &str) -> Option<(u64, Value)> {
    first_restorable(storage, build_tag, &|_| true).map(|r| (r.key, r.snap))
}

/// `src/systems/save/saveSlots.js screenshotOf`.
pub fn screenshot_of(key: u64, storage: &dyn Storage) -> Option<String> {
    storage.get_item(&format!("{SAVE_SHOT_PREFIX}{key}"))
}

/// `src/systems/save/saveSlots.js deleteSave`: the three keys of a real slot.
pub fn delete_save(key: u64, storage: &mut dyn Storage) -> bool {
    if save_info_of(key, storage).is_none() {
        return false;
    }
    for p in [SAVE_DATA_PREFIX, SAVE_INFO_PREFIX, SAVE_SHOT_PREFIX] {
        storage.remove_item(&format!("{p}{key}"));
    }
    true
}

/// `src/systems/save/saveSlots.js renameSave`: writes the card only when the name changed.
pub fn rename_save(key: u64, new_name: &Value, storage: &mut dyn Storage) -> bool {
    let Some(mut info) = save_info_of(key, storage) else { return false };
    if strict(Some(new_name), info.get("saveName")) {
        return false;
    }
    match info.as_object_mut() {
        Some(o) => {
            o.insert("saveName".into(), new_name.clone());
        }
        None => return false,
    }
    storage.set_item(&format!("{SAVE_INFO_PREFIX}{key}"), &crate::js::stringify(&info))
}

/// `src/systems/save/saveSlots.js hasQuickSave`.
pub fn has_quick_save(name: &Value, storage: &mut dyn Storage, character_id: Option<&str>, build_tag: &str) -> bool {
    find_save(name, &json!(QUICK_SAVE_NAME), storage, character_id, build_tag) != -1
}

/// `src/systems/save/saveSlots.js quickLoadSlot`: the character's own QuickSave's envelope.
pub fn quick_load_slot(
    name: &Value,
    storage: &mut dyn Storage,
    character_id: Option<&str>,
    build_tag: &str,
) -> Option<Value> {
    let key = find_save(name, &json!(QUICK_SAVE_NAME), storage, character_id, build_tag);
    (key >= 0).then(|| load_slot(key as u64, storage)).flatten()
}

/// `src/systems/save/saveSlots.js exitAutosaveNames`: the QuickSave and every slot this character already has (by its id when it has
/// one), or none while the player is dead or the death screen is up.
pub fn exit_autosave_names(entity: &Value, death_up: bool, storage: &mut dyn Storage, build_tag: &str) -> Vec<Value> {
    let health = entity.get("health").map_or(f64::NAN, |h| to_number(Some(h)));
    if death_up || health.is_nan() || health <= 0.0 {
        return vec![];
    }
    let id = entity.get("characterId").and_then(Value::as_str).filter(|s| !s.is_empty());
    let name = match entity.get("name") {
        None | Some(Value::Null) => String::new(),
        v => crate::js::to_js_string(v),
    };
    let keys = match entity.get("name") {
        // a name that is no string keys no character (a Map's get by a number never finds a string key)
        Some(Value::String(_)) => save_keys_of_character(&name, storage, build_tag),
        _ => {
            enumerate_saves(storage, build_tag);
            vec![]
        }
    };
    let mut out: Vec<Value> = vec![json!(QUICK_SAVE_NAME)];
    for k in keys {
        let Some(info) = save_info_of(k, storage) else { continue };
        if !truthy(info.get("saveName"))
            || id.is_some_and(|i| info.get("characterId").and_then(Value::as_str) != Some(i))
        {
            continue;
        }
        let n = info["saveName"].clone();
        if !out.iter().any(|o| strict(Some(o), Some(&n))) {
            out.push(n);
        }
    }
    out
}
