//! `src/systems/online/onlineSync.js`: the room's rules copied into the offline stores, and undone. There is no host to
//! ask: the rules are the lane's, the same in every room, so the plan is the lane's tables beside the offline values.
//! The rows' words (`label`) are the menu's and stay with the UI.

use super::lane::{self, Prefs};
use crate::settings::mods::{self, ModStore, Page};
use crate::settings::Settings;
use serde_json::{json, Map, Value};

/// `ONLINE_SYNC_STORE_KEY`: where the undo record is kept.
pub const ONLINE_SYNC_STORE_KEY: &str = "dagger.onlineSync.v1";
/// `ONLINE_LAYOUT_SETTINGS`: online every dungeon is the room's size, so Smaller Dungeons is set off.
pub const ONLINE_LAYOUT_SETTINGS: [(&str, &str, &str); 1] = [("Experimental", "SmallerDungeons", "False")];

/// Which store a rule lives in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Store {
    Prefs,
    Settings,
    Mods,
}

impl Store {
    /// The JS's word.
    pub fn word(self) -> &'static str {
        match self {
            Store::Prefs => "prefs",
            Store::Settings => "settings",
            Store::Mods => "mods",
        }
    }
}

/// One rule the room plays by, beside what the offline game says for it now (`SyncRow`, its label aside).
#[derive(Clone, Debug, PartialEq)]
pub struct SyncRow {
    /// The JS record's `id`.
    pub id: String,
    /// The JS record's `store`.
    pub store: Store,
    /// The JS record's `section`.
    pub section: Option<String>,
    /// The JS record's `vendor`.
    pub vendor: Option<String>,
    /// The JS record's `key`.
    pub key: String,
    /// The JS record's `online`.
    pub online: Value,
    /// The JS record's `offline`.
    pub offline: Value,
    /// The JS record's `same`.
    pub same: bool,
}

/// DFU's strings compare as bool.Parse reads them: case and whitespace aside.
fn same_setting(a: &str, b: &str) -> bool {
    crate::js::trim(a).to_lowercase() == crate::js::trim(b).to_lowercase()
}

/// `onlineSyncPlan`: every rule the room plays by, beside the offline value. `None` on an online page, where every
/// read answers the room's value. `get_pref` is `src/systems/uiPrefs.js getPref` offline.
pub fn online_sync_plan(
    online_page: bool,
    prefs: &Prefs,
    get_pref: &dyn Fn(&str) -> Value,
    settings: &Settings,
    store: &ModStore,
) -> Option<Vec<SyncRow>> {
    if online_page {
        return None;
    }
    let mut rows = Vec::new();
    for (key, online) in &prefs.forced {
        let offline = get_pref(key);
        let online = Value::Bool(*online);
        rows.push(SyncRow {
            id: format!("prefs:{key}"),
            store: Store::Prefs,
            section: None,
            vendor: None,
            key: key.clone(),
            same: crate::js::strict_eq(&offline, &online),
            online,
            offline,
        });
    }
    for (section, key, online) in lane::ONLINE_FORCED_SETTINGS.iter().chain(&ONLINE_LAYOUT_SETTINGS) {
        let offline = settings.get_string(section, key);
        rows.push(SyncRow {
            id: format!("settings:{section}/{key}"),
            store: Store::Settings,
            section: Some(section.to_string()),
            vendor: None,
            key: key.to_string(),
            same: same_setting(&offline, online),
            online: json!(online),
            offline: json!(offline),
        });
    }
    let mut mod_row = |vendor: &str, key: &str, online: Value| {
        let offline = store.get(vendor, key, Page::default()).unwrap_or(Value::Null);
        rows.push(SyncRow {
            id: format!("mods:{vendor}/{key}"),
            store: Store::Mods,
            section: None,
            vendor: Some(vendor.to_string()),
            key: key.to_string(),
            same: crate::js::strict_eq(&offline, &online),
            online,
            offline,
        });
    };
    let room = lane::online_room_mod_keys().as_object().cloned().unwrap_or_default();
    for (vendor, keys) in &room {
        for (key, online) in keys.as_object().into_iter().flatten() {
            mod_row(vendor, key, online.clone());
        }
    }
    for (vendor, _) in lane::ONLINE_WHOLE_MODS {
        let declared = mods::mod_settings().get(vendor).and_then(|d| d["keys"].as_object());
        for (key, def) in declared.into_iter().flatten() {
            let room_owns = room.get(vendor).and_then(Value::as_object).is_some_and(|m| m.contains_key(key));
            if room_owns || !lane::online_whole_mod_key(vendor, key, false, false, true) {
                continue;
            }
            mod_row(vendor, key, def.get("default").cloned().unwrap_or(Value::Null));
        }
    }
    Some(rows)
}

/// `rowId`: a rule's identity in an undo record.
fn row_id(r: &Value) -> String {
    let part = |k: &str| match r.get(k) {
        None | Some(Value::Null) => String::new(),
        v => crate::js::to_js_string(v),
    };
    format!("{}:{}:{}:{}", crate::js::to_js_string(r.get("store")), part("section"), part("vendor"), part("key"))
}

/// `lastOnlineSync`: the last sync's undo record off its stored text, or none.
pub fn last_online_sync(text: Option<&str>) -> Option<Value> {
    let rec: Value = serde_json::from_str(text.unwrap_or("null")).ok()?;
    rec.get("rows").is_some_and(Value::is_array).then_some(rec)
}

/// `applyOnlineSync`'s record: the rows that differ (the caller writes each its `online` value into its store, then
/// saves the settings once if any was a setting), added to the last record's - a rule both wrote is one row with the
/// later `was`. `None` when nothing differed, and the last record stands.
pub fn online_sync_record(plan: &[SyncRow], last: Option<&Value>, now: f64) -> Option<Value> {
    let changed: Vec<&SyncRow> = plan.iter().filter(|r| !r.same).collect();
    if changed.is_empty() {
        return None;
    }
    let rows: Vec<Value> = changed
        .iter()
        .map(|r| {
            let mut m = Map::new();
            m.insert("store".into(), json!(r.store.word()));
            if let Some(s) = &r.section {
                m.insert("section".into(), json!(s));
            }
            if let Some(v) = &r.vendor {
                m.insert("vendor".into(), json!(v));
            }
            m.insert("key".into(), json!(r.key));
            m.insert("was".into(), r.offline.clone());
            Value::Object(m)
        })
        .collect();
    let ids: Vec<String> = rows.iter().map(row_id).collect();
    let kept = last.and_then(|l| l["rows"].as_array()).into_iter().flatten().filter(|r| !ids.contains(&row_id(r)));
    let all: Vec<Value> = kept.cloned().chain(rows).collect();
    Some(json!({ "at": crate::js::num(now), "rows": all }))
}

/// `undoOnlineSync`'s rows: those of the record the undo writes back (`was` into its store); a row with no known
/// store or no key is passed over. The caller counts the writes its store takes and removes the record.
pub fn undo_rows(rec: &Value) -> Vec<&Value> {
    rec["rows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|r| {
            matches!(r.get("store").and_then(Value::as_str), Some("prefs" | "settings" | "mods"))
                && r.get("key").is_some_and(Value::is_string)
        })
        .collect()
}
