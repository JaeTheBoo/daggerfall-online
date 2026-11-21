//! Who rolls my blows in a boss fight and what each claim carries (`src/scenes/gate/bossBlowTerms.js`), as a plain
//! struct: the JS keeps this as module state. The swing's and the shaft's own terms (gsSwingTerms, hitHand,
//! gsShaftTerms) and a book's spell name (src/net/gsWire.js bookSpellName) are the caller's to hand in.

use serde_json::{json, Value};

use dfo_events::gate::brain::hit_kinds::{MELEE, SHAFT, SPELL};

/// A fight's word of who rolls my blows: the host's own test, with an id so a later take-down can name it.
pub struct ServedWord {
    pub id: u64,
    pub served: Box<dyn Fn() -> bool>,
}

/// The module's state: each fight's served word by its key (in the order first set), the name a claim carries now,
/// the piece each item release came from (by the release's token id), and whether a save-soon door is set.
#[derive(Default)]
pub struct BossBlowTerms {
    served_by: Vec<(String, ServedWord)>,
    named: Option<Value>,
    item_casts: Vec<(u64, Value)>,
    save_soon: bool,
}

impl BossBlowTerms {
    /// `setBossServed(fn, key, was)`: set fight `key`'s word; None takes it away, only when `was` is not given or is
    /// the word standing, so a set taken down after its successor stood leaves the successor's word.
    pub fn set_boss_served(&mut self, word: Option<ServedWord>, key: &str, was: Option<u64>) {
        let at = self.served_by.iter().position(|(k, _)| k == key);
        match (word, at) {
            (Some(w), Some(i)) => self.served_by[i].1 = w,
            (Some(w), None) => self.served_by.push((key.into(), w)),
            (None, Some(i)) if was.is_none_or(|was| self.served_by[i].1.id == was) => {
                self.served_by.remove(i);
            }
            (None, _) => {}
        }
    }
    /// `bossServed`: whether the game server rolls my blows in the fight I stand in now.
    pub fn boss_served(&self) -> bool {
        self.served_by.iter().any(|(_, w)| (w.served)())
    }
    /// `bossSaves(soon)`: whether the page's save-soon door is set (`soon.changed` a function).
    pub fn boss_saves(&mut self, has_changed: bool) {
        self.save_soon = has_changed;
    }
    /// The potion listener: whether drinking `kinds` asks the save soon (a magicka bottle where the server rolls).
    pub fn potion_asks_save(&self, kinds: &[&str]) -> bool {
        kinds.contains(&"magicka") && self.boss_served() && self.save_soon
    }
    /// `bossItemCast(token, items, item, spell)`: release `token` came from the piece `it` (src/net/gsWire.js usedPart's
    /// answer); None keeps nothing.
    pub fn boss_item_cast(&mut self, token: Option<u64>, it: Option<Value>) {
        if let (Some(t), Some(it)) = (token, it.filter(|v| !v.is_null())) {
            match self.item_casts.iter_mut().find(|(k, _)| *k == t) {
                Some(slot) => slot.1 = it,
                None => self.item_casts.push((t, it)),
            }
        }
    }
    fn naming<T>(&mut self, name: Option<Value>, f: impl FnOnce(&mut Self) -> T) -> T {
        let was = std::mem::replace(&mut self.named, name);
        let out = f(self);
        self.named = was;
        out
    }
    /// `namingSpell(sp, book, fn, token)`: runs `f` with the claim named by the piece release `token` came from, else
    /// by the spell's place in my book (`book_name`, src/net/gsWire.js bookSpellName's `[at, key]`).
    pub fn naming_spell<T>(
        &mut self,
        book_name: Option<Value>,
        token: Option<u64>,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let it = token.and_then(|t| self.item_casts.iter().find(|(k, _)| *k == t)).map(|(_, v)| v.clone());
        let name = match (it, book_name.filter(|v| !v.is_null())) {
            (Some(it), _) => Some(json!({ "it": it })),
            (None, Some(k)) => Some(json!({ "sp": k })),
            _ => None,
        };
        self.naming(name, f)
    }
    /// `asRound(fn)`: runs `f` with its claim named a round of lasting harm.
    pub fn as_round<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        self.naming(Some(json!({ "rd": 1 })), f)
    }
    /// `bossSwing(hit, weapon)`: a melee claim gains the swing's terms (`how`, bossHow's) where the server rolls it.
    pub fn boss_swing(&self, mut hit: Value, how: impl FnOnce() -> Value) -> Value {
        if hit.get("r").and_then(Value::as_f64) == Some(f64::from(MELEE)) && self.boss_served() {
            hit["how"] = how();
        }
        hit
    }
    /// `servedMiss(dealt, ...)`: whether a blow that dealt nothing here goes out as nothing, for the server to roll.
    pub fn served_miss(&self, dealt: f64) -> bool {
        self.boss_served() && !(dealt > 0.0)
    }
    /// `blowTerms(r, dmg, how)`: what a claim of `dmg` of kind `r` adds to its frame, or None when it goes out not at
    /// all; `shaft` the shaft's own terms (gsShaftTerms of the struck shaft's technique).
    pub fn blow_terms(&self, r: f64, dmg: f64, how: Option<&Value>, shaft: impl FnOnce() -> Value) -> Option<Value> {
        if !self.boss_served() {
            return (dmg >= 1.0).then(|| json!({}));
        }
        if r == f64::from(SHAFT) {
            return Some(shaft());
        }
        if r != f64::from(SPELL) {
            return Some(match how.filter(|h| r == f64::from(MELEE) && crate::js::truthy(Some(h))) {
                Some(h) => h.clone(),
                None => json!({}),
            });
        }
        self.named.clone()
    }
}
