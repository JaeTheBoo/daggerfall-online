//! The Hollows' slots kept on the device, ported from `src/systems/superDungeon/sdSlots.js`: the Hours I went through
//! and the Hours I died in, by the signed-in account, read as they are asked, and a slot let go again when a friend
//! raises the body inside the realm's window.

use std::collections::{HashMap, HashSet};

use super::law::SD_REZ_MS;

/// The page gives up on a raise this long before the realm's window shuts.
pub const SD_REZ_PAGE_SLACK_MS: f64 = 10_000.0;
/// src/world/superDungeon/sdDungeon.js `SD_ENTERED_MAX`: the last this-many slots kept.
pub const SD_ENTERED_MAX: usize = 8;

/// The device's store (src/systems/appStorage.js's): a refusal is None or a write that does nothing.
pub trait SlotStore {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: &str);
}

/// A set of Hollows' slots kept under `key`, per account.
#[derive(Debug, Default)]
pub struct SdSlotsKept {
    key: String,
    read: HashMap<String, (Option<String>, Vec<f64>)>,
    own: HashMap<String, HashSet<u64>>,
    last: Option<(f64, f64)>,
}

/// A stored list as JSON.parse and `Number.isSafeInteger` read it.
fn parse_list(raw: Option<&str>) -> Vec<f64> {
    let v: serde_json::Value = match serde_json::from_str(raw.unwrap_or("[]")) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    v.as_array()
        .map(|a| a.iter().filter_map(serde_json::Value::as_f64).filter(|&x| crate::js::is_safe_integer(x)).collect())
        .unwrap_or_default()
}
fn list_json(list: &[f64]) -> String {
    let parts: Vec<String> = list.iter().map(|&x| crate::js::num_str(x)).collect();
    format!("[{}]", parts.join(","))
}
fn push_unique(set: &mut Vec<f64>, x: f64) {
    if !set.contains(&x) {
        set.push(x);
    }
}

impl SdSlotsKept {
    /// The set under `key`.
    pub fn new(key: &str) -> Self {
        Self { key: key.to_string(), ..Self::default() }
    }
    fn key_now(&self, me: Option<&str>) -> String {
        match me.filter(|m| !m.is_empty()) {
            Some(id) => format!("{}:{id}", self.key),
            None => self.key.clone(),
        }
    }
    /// The stored set, in its first-seen order, parsed again only when the store changed.
    fn stored(&mut self, k: &str, store: &dyn SlotStore) -> Vec<f64> {
        let raw = store.get(k);
        if self.read.get(k).is_none_or(|r| r.0 != raw) {
            let mut set = Vec::new();
            for x in parse_list(raw.as_deref()) {
                push_unique(&mut set, x);
            }
            self.read.insert(k.to_string(), (raw, set));
        }
        self.read[k].1.clone()
    }
    /// Is slot `s` kept for account `me`?
    pub fn has(&mut self, s: f64, me: Option<&str>, store: &dyn SlotStore) -> bool {
        let k = self.key_now(me);
        self.stored(&k, store).contains(&s) || self.own.get(&k).is_some_and(|o| o.contains(&s.to_bits()))
    }
    /// Keeps slot `s` for account `me` at `now`.
    pub fn add(&mut self, s: f64, me: Option<&str>, store: &mut dyn SlotStore, now: f64) {
        let k = self.key_now(me);
        if self.last.is_none_or(|l| l.0 != s) {
            self.last = Some((s, now));
        }
        self.own.entry(k.clone()).or_default().insert(s.to_bits());
        let mut list = self.stored(&k, store);
        if list.contains(&s) {
            return;
        }
        list.push(s);
        let from = list.len().saturating_sub(SD_ENTERED_MAX);
        store.set(&k, &list_json(&list[from..]));
    }
    /// May slot `s` rise again at `now` (none, or not the last added, always may)?
    pub fn may_rise(&self, s: Option<f64>, now: f64) -> bool {
        match (s, self.last) {
            (Some(s), Some((ls, at))) if ls == s => now - at <= SD_REZ_MS - SD_REZ_PAGE_SLACK_MS,
            _ => true,
        }
    }
    /// Lets slot `s` go again at `now`, inside the realm's window.
    pub fn rise(&mut self, s: Option<f64>, me: Option<&str>, store: &mut dyn SlotStore, now: f64) {
        let Some(s) = s else { return };
        match self.last {
            Some((ls, at)) if ls == s && now - at <= SD_REZ_MS - SD_REZ_PAGE_SLACK_MS => {}
            _ => return,
        }
        self.last = None;
        let k = self.key_now(me);
        if let Some(o) = self.own.get_mut(&k) {
            o.remove(&s.to_bits());
        }
        let list = self.stored(&k, store);
        if !list.contains(&s) {
            return;
        }
        let kept: Vec<f64> = list.into_iter().filter(|&x| x != s).collect();
        store.set(&k, &list_json(&kept));
    }
}
