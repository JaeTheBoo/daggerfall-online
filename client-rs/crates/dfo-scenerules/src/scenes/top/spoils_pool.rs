//! A boss's per-player spoils (`src/scenes/spoilsPool.js`): the words, a picture's size on the floor, the level the spoils roll
//! at, the device's record store and the crash's door that hands an unsaved record's pieces over at boot. The pool
//! itself (the spew, the floor, the press and the mailbox) is not here: see the crate's report.

use std::collections::HashMap;

use serde_json::{json, Value};

use crate::js::{is_safe_integer, t, value_to_string};

pub const SPOILS_ICON_M_PER_PX: f64 = 0.022;
pub const SPOILS_ICON_MAX_M: f64 = 1.1;
pub const SPOILS_ICON_ARCHIVE: f64 = 38121.0;
pub const SPOIL_KEY: &str = "spoil:";
pub const SPOIL_GOLD_KEY: &str = "spoilGold:";
pub const SPOIL_BOX_HALF_M: f64 = 0.45;
pub const SPOIL_BOX_MIN_H: f64 = 0.5;
pub const SPOILS_RISE_MS: f64 = 400.0;
pub const SPOILS_STORE_KEY: &str = "wb5.spoils";
pub const SPOILS_DAY_KEY: &str = "wb5.spoilsDay";
/// The record's version: an `id`, cleared by a save of its character.
pub const SPOILS_RECORD_V: f64 = 2.0;
pub const SPOILS_RECORDS_MAX: usize = 8;
pub const SPOILS_SPENT_MAX: usize = 32;
pub const SPOILS_SPENT_RESEND_MS: f64 = 5000.0;
pub const LOST_RETRY_MS: f64 = 30_000.0;
pub const LOST_RETRY_MAX_MS: f64 = 30.0 * 60_000.0;
pub const LOST_FIRST_MS: f64 = 20_000.0;

/// `SPOILS_TEXT.gold(n)`.
pub fn spoils_gold_text(n: &Value) -> String {
    format!("You take {} gold pieces.", value_to_string(n))
}
/// `SPOILS_TEXT.item(name, tier)`: a tier past common is named by its label (the tier itself where none).
pub fn spoils_item_text(name: &str, tier: Option<&str>) -> String {
    match tier.filter(|t| !t.is_empty() && *t != "common") {
        Some(t) => {
            let label = dfo_loot::rarity::rarity(t).map_or(t, |r| r.label);
            format!("You take {name} ({label}).")
        }
        None => format!("You take {name}."),
    }
}
pub const SPOILS_GATHERED_TEXT: &str = "The spoils of the Burning Court are in your pack.";
/// `SPOILS_TEXT.goldName(n)`: the pile's name on the plaque.
pub fn spoils_gold_name(n: &Value) -> String {
    format!("{} Gold Pieces", value_to_string(n))
}
pub const SPOILS_GRANTED_TEXT: &str = "Your share of the Burning Court's spoils is in your pack.";
pub const SPOILS_RITE_TEXT: &str = "An ember from the broken rite is in your pack.";
/// `LOST_TEXT.mailed`.
pub fn lost_mailed_text() -> String {
    t(
        "spoils.lost.mailed",
        "What you left on the floor will wait for you in your mailbox, beside the hourglass in the pause menu.",
        &Value::Null,
    )
}
/// `LOST_TEXT.back`.
pub fn lost_back_text() -> String {
    t(
        "spoils.lost.back",
        "What you left on the floor could not be sent to your mailbox, so it is in your pack.",
        &Value::Null,
    )
}

/// `iconSize(width, height)`: a picture's size on the floor, metres, its own aspect, the most on its longer side.
pub fn icon_size(width: f64, height: f64) -> (f64, f64) {
    let k =
        crate::js::min(SPOILS_ICON_M_PER_PX, SPOILS_ICON_MAX_M / crate::js::max(crate::js::max(1.0, width), height));
    (crate::js::max(1.0, width) * k, crate::js::max(1.0, height) * k)
}

/// `spoilsLevel(playerLevel, claimLevel)`: the player's level, never past the level the fight admitted the claim at.
pub fn spoils_level(player_level: f64, claim_level: Option<f64>) -> f64 {
    let own = f64::from(crate::js::to_int32(player_level)).max(1.0);
    let cap = claim_level.filter(|l| is_safe_integer(*l) && *l >= 1.0).unwrap_or(f64::INFINITY);
    own.min(cap).max(1.0)
}

/// `spentKey(day, acct)`: a spent receipt's key.
pub fn spent_key(day: &Value, acct: Option<&str>) -> String {
    format!("{}:{}", crate::js::template_string(Some(day)), acct.unwrap_or(""))
}

/// `mailOf(r)`: a record's pieces owed to the mailbox - an item's, at a whole index.
pub fn mail_of(r: Option<&Value>) -> Vec<Value> {
    let Some(Value::Array(m)) = r.and_then(|r| r.get("mail")) else { return Vec::new() };
    m.iter()
        .filter(|m| {
            crate::js::truthy(Some(m))
                && m.get("i").and_then(Value::as_f64).is_some_and(is_safe_integer)
                && m.get("piece").and_then(|p| p.get("kind")).and_then(Value::as_str) == Some("item")
        })
        .cloned()
        .collect()
}

/// `savedSince(saves, who, at)`: a save of `who` written after `at` (wall-clock ms).
pub fn saved_since(saves: &[Value], who: Option<&Value>, at: f64) -> bool {
    let Some(who) = who.filter(|w| !w.is_null()) else { return false };
    saves.iter().any(|i| {
        crate::js::strict_eq(i.get("characterId"), Some(who)) && {
            let rt = i.get("dateAndTime").and_then(|d| d.get("realTime")).filter(|v| !v.is_null());
            crate::js::gt(Some(rt.unwrap_or(&json!(0))), Some(&crate::js::number(at)))
        }
    })
}

/// A storage call that threw (a full quota, a private window, a blocked store).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StorageRefused;

/// A device storage (`getItem`/`setItem`/`removeItem`); an error is a storage that throws.
pub trait DeviceStorage {
    fn get_item(&self, k: &str) -> Result<Option<String>, StorageRefused>;
    fn set_item(&mut self, k: &str, v: &str) -> Result<(), StorageRefused>;
    fn remove_item(&mut self, k: &str) -> Result<(), StorageRefused>;
}

/// `spoilsStore(storage)`: the pool's JSON record store; a write the storage refuses is kept in this session's memory.
pub struct SpoilsStore<S> {
    storage: Option<S>,
    mem: HashMap<String, Value>,
}

impl<S: DeviceStorage> SpoilsStore<S> {
    pub fn new(storage: Option<S>) -> Self {
        Self { storage, mem: HashMap::new() }
    }

    /// The storage under the store.
    pub fn storage(&self) -> Option<&S> {
        self.storage.as_ref()
    }

    /// `get(k)`: the memory's value, else the device's parsed (null for none or junk).
    pub fn get(&self, k: &str) -> Value {
        if let Some(v) = self.mem.get(k) {
            return v.clone();
        }
        match self.storage.as_ref().map(|s| s.get_item(k)) {
            Some(Ok(Some(v))) if !v.is_empty() => serde_json::from_str(&v).unwrap_or(Value::Null),
            _ => Value::Null,
        }
    }

    /// `set(k, v)`: on the device, else in memory.
    pub fn set(&mut self, k: &str, v: &Value) {
        let text = crate::js::stringify(v);
        let landed = self.storage.as_mut().is_some_and(|s| s.set_item(k, &text).is_ok());
        if landed {
            self.mem.remove(k);
        } else {
            self.mem.insert(k.to_string(), v.clone());
        }
    }

    /// `hold(k, v)`: in this session's memory alone.
    pub fn hold(&mut self, k: &str, v: &Value) {
        self.mem.insert(k.to_string(), v.clone());
    }

    /// `persisted(k)`: whether the last write of `k` landed on the device.
    pub fn persisted(&self, k: &str) -> bool {
        !self.mem.contains_key(k)
    }

    /// `remove(k)`.
    pub fn remove(&mut self, k: &str) {
        self.mem.remove(k);
        if let Some(s) = self.storage.as_mut() {
            let _ = s.remove_item(k);
        }
    }
}

/// The record store `recoverSpoils` reads and writes.
pub trait RecordStore {
    fn get(&mut self, k: &str) -> Value;
    fn set(&mut self, k: &str, v: &Value);
    fn remove(&mut self, k: &str);
}

impl<S: DeviceStorage> RecordStore for SpoilsStore<S> {
    fn get(&mut self, k: &str) -> Value {
        SpoilsStore::get(self, k)
    }
    fn set(&mut self, k: &str, v: &Value) {
        SpoilsStore::set(self, k, v);
    }
    fn remove(&mut self, k: &str) {
        SpoilsStore::remove(self, k);
    }
}

/// `keptPiece(p)`: gold a whole positive sum (copied), an item one `valid_item` admits (loot.js `validLootItem`,
/// then src/systems/gate/gateSpoils.js `nameEmbers` - the host's), else None.
pub fn kept_piece(p: &Value, valid_item: &mut dyn FnMut(&Value) -> Option<Value>) -> Option<Value> {
    match p.get("kind").and_then(Value::as_str) {
        Some("gold") => {
            p.get("gold").and_then(Value::as_f64).filter(|g| is_safe_integer(*g) && *g > 0.0).map(|_| p.clone())
        }
        Some("item") => {
            let item = valid_item(p.get("item").unwrap_or(&Value::Null))?;
            let mut q = p.clone();
            q["item"] = item;
            Some(q)
        }
        _ => None,
    }
}

/// `recoverSpoils`' options.
pub struct Recover<'a> {
    pub who: Option<Value>,
    pub saves: &'a [Value],
    pub key: &'a str,
    pub in_save: Option<&'a [Value]>,
}

/// `recoverSpoils(store, take, opts)`: THE CRASH'S DOOR. Each record of this character no save holds hands its
/// pieces to `take` and stays until a save does; another character's waits. `on_handed` is told each record of this
/// build handed over (or already in the loaded save). Answers how many pieces it handed over.
/// CLIENT-DECIDES: the device's record grants its pieces to the pack at boot; the server must hold the share.
pub fn recover_spoils(
    store: &mut dyn RecordStore,
    take: &mut dyn FnMut(Value),
    opts: &Recover<'_>,
    on_handed: &mut dyn FnMut(&Value),
    valid_item: &mut dyn FnMut(&Value) -> Option<Value>,
) -> usize {
    let v = store.get(opts.key);
    if !crate::js::truthy(Some(&v)) {
        return 0;
    }
    let all: Vec<Value> = match &v {
        Value::Array(a) => a.clone(),
        Value::Object(_) => vec![v.clone()],
        _ => Vec::new(),
    };
    let who = opts.who.clone().unwrap_or(Value::Null);
    let mut left = Vec::new();
    let mut n = 0;
    for rec in &all {
        let pieces = rec.get("pieces").and_then(Value::as_array);
        let at = rec.get("at").and_then(Value::as_f64).filter(|a| a.is_finite());
        let (Value::Object(_), Some(pieces), Some(at)) = (rec, pieces, at) else { continue };
        let rec_who = rec.get("who").filter(|w| !w.is_null());
        if let Some(w) = rec_who {
            if !crate::js::strict_eq(Some(w), Some(&who)) {
                left.push(rec.clone());
                continue;
            }
        }
        let this_build = rec.get("v").and_then(Value::as_f64) == Some(SPOILS_RECORD_V);
        if !this_build && saved_since(opts.saves, Some(rec_who.unwrap_or(&who)), at) {
            continue;
        }
        if this_build && opts.in_save.is_some_and(|s| s.iter().any(|x| crate::js::strict_eq(Some(x), rec.get("id")))) {
            left.push(rec.clone());
            on_handed(rec);
            continue;
        }
        for p in pieces {
            if let Some(q) = kept_piece(p, valid_item) {
                take(q);
                n += 1;
            }
        }
        left.push(rec.clone());
        if this_build {
            on_handed(rec);
        }
    }
    if left.len() != all.len() || !v.is_array() {
        if left.is_empty() {
            store.remove(opts.key);
        } else {
            store.set(opts.key, &Value::Array(left));
        }
    }
    n
}
